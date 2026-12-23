// SPDX-License-Identifier: GPL-2.0-only
//! Repeat a fillet or a chamfer on the edges at the moved places of its faces (#4425).
use super::{circular_pattern_evaluation::rotate_point, *};
use crate::{
    feature::{
        FeatureId, chamfer_options::ResolvedChamfer, extrusion_pattern::ExtrusionPatternOccurrence,
        fillet_options::ResolvedFillet, move_body::ResolvedBodyMotion,
    },
    identity::ReferenceEnvelope,
    vec3::{dist, dot},
};

/// The source feature of a pattern, with the size and the edge count of its blend.
#[derive(Clone, Copy)]
pub(super) struct BlendSource {
    pub feature: FeatureId,
    pub size: f64,
    pub edges: usize,
}

impl CertifiedNamedSolidEvaluator<'_> {
    pub(super) fn evaluate_fillet_pattern(
        &mut self,
        feature: FeatureId,
        body: &NamedSolid,
        source: BlendSource,
        fillet: ResolvedFillet,
        occurrences: &[ExtrusionPatternOccurrence],
    ) -> Result<NamedSolid, PartFeatureFailure<EvaluationFailure>> {
        let edges = self
            .pattern_blend_edges(body, source, occurrences)
            .map_err(|cause| eval_helpers::prism_refusal(feature, cause))?;
        self.evaluate_named_fillet_v2(feature, body, &edges, fillet)
    }

    pub(super) fn evaluate_chamfer_pattern(
        &mut self,
        feature: FeatureId,
        body: &NamedSolid,
        source: BlendSource,
        chamfer: ResolvedChamfer,
        occurrences: &[ExtrusionPatternOccurrence],
    ) -> Result<NamedSolid, PartFeatureFailure<EvaluationFailure>> {
        let edges = self
            .pattern_blend_edges(body, source, occurrences)
            .map_err(|cause| eval_helpers::prism_refusal(feature, cause))?;
        self.evaluate_named_chamfer_v2(feature, body, &edges, chamfer)
    }

    /// Find the edges of all occurrences; an occurrence without its edges stops the pattern.
    fn pattern_blend_edges(
        &self,
        body: &NamedSolid,
        source: BlendSource,
        occurrences: &[ExtrusionPatternOccurrence],
    ) -> Result<Vec<Vec<u8>>, String> {
        let mut all: Vec<Vec<u8>> = Vec::new();
        for (index, occurrence) in occurrences.iter().enumerate() {
            let place = |point| moved_point(point, &occurrence.motion);
            let found = find_moved_blend_edges(body, self.history, self.document, source, &place)?;
            if found.len() < source.edges {
                return Err(format!(
                    "pattern occurrence {}: found {} edges for the blend; expected {}",
                    index + 2,
                    found.len(),
                    source.edges
                ));
            }
            all.extend(
                found
                    .into_iter()
                    .filter(|key| !all.contains(key))
                    .collect::<Vec<_>>(),
            );
        }
        Ok(all)
    }
}

fn moved_point(point: [f64; 3], motion: &ResolvedBodyMotion) -> [f64; 3] {
    match *motion {
        ResolvedBodyMotion::Translation(step) => [0, 1, 2].map(|axis| point[axis] + step[axis]),
        ResolvedBodyMotion::Rotation {
            origin,
            direction,
            radians,
        } => rotate_point(point, origin, direction, radians),
        ResolvedBodyMotion::Reflection { origin, normal } => reflected_point(point, origin, normal),
    }
}

/// Reflect a point in the plane through `origin`; the normal can have any length.
pub(super) fn reflected_point(point: [f64; 3], origin: [f64; 3], normal: [f64; 3]) -> [f64; 3] {
    let offset = [0, 1, 2].map(|axis| point[axis] - origin[axis]);
    let scale = 2.0 * dot(offset, normal) / dot(normal, normal);
    [0, 1, 2].map(|axis| point[axis] - scale * normal[axis])
}

/// Find the edge without a blend at the moved place of each blend face of the source feature.
pub(super) fn find_moved_blend_edges(
    body: &NamedSolid,
    history: &DocumentEditHistory,
    document: DocumentGuid,
    source: BlendSource,
    place: &dyn Fn([f64; 3]) -> [f64; 3],
) -> Result<Vec<Vec<u8>>, String> {
    let is_own = |key: &Vec<u8>| {
        ReferenceEnvelope::decode(key).is_ok_and(|name| name.context == source.feature.0)
    };
    let edges = body.edge_reference_keys(history, document)?;
    let middles: Vec<_> = (edges.into_iter().filter(|key| !is_own(key)))
        .filter_map(|key| {
            let (a, b, _) = body.edge_span(history, document, &key).ok()?;
            Some(([0, 1, 2].map(|axis| (a[axis] + b[axis]) * 0.5), key))
        })
        .collect();
    let faces = body.face_reference_keys(history, document)?;
    let mut matched: Vec<Vec<u8>> = Vec::new();
    for face in faces.iter().filter(|key| is_own(key)) {
        let Ok(center) = body.face_bounds_center(history, document, face) else {
            continue;
        };
        let target = place(center);
        // A face that stays at its place has its blend already.
        if dist(center, target) <= source.size * 1.5 {
            continue;
        }
        let nearest = nearest_edge(&middles, target, source.size);
        matched.extend(nearest.filter(|key| !matched.contains(key)).cloned());
    }
    Ok(matched)
}

fn nearest_edge(middles: &[([f64; 3], Vec<u8>)], target: [f64; 3], size: f64) -> Option<&Vec<u8>> {
    let reach = (size * 1.4).max(0.05);
    let near = middles
        .iter()
        .map(|(middle, key)| (dist(*middle, target), key));
    near.filter(|(distance, _)| *distance <= reach)
        .min_by(|a, b| a.0.total_cmp(&b.0))
        .map(|(_, key)| key)
}
