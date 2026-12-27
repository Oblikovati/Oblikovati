// SPDX-License-Identifier: GPL-2.0-only
//! Repeat a fillet or a chamfer on the edges at the moved places of its faces (#4425).
use super::*;
use crate::{
    feature::{
        FeatureId, chamfer_options::ResolvedChamfer, extrusion_pattern::ExtrusionPatternOccurrence,
        fillet_options::ResolvedFillet,
    },
    identity::ReferenceEnvelope,
    vec3::dist,
};

/// The middle of an edge, and its reference key.
type EdgeMiddle = ([f64; 3], Vec<u8>);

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
        let mut all = Vec::new();
        for (i, occ) in occurrences.iter().enumerate() {
            let mut found = self.occurrence_blend_edges(body, source, *occ, i + 2)?;
            found.retain(|k| !all.contains(k));
            all.extend(found);
        }
        Ok(all)
    }

    fn occurrence_blend_edges(
        &self,
        body: &NamedSolid,
        source: BlendSource,
        occ: ExtrusionPatternOccurrence,
        number: usize,
    ) -> Result<Vec<Vec<u8>>, String> {
        let found = find_moved_blend_edges(body, self.history, self.document, source, &|pt| {
            occ.motion.moved(pt)
        })?;
        if found.len() < source.edges {
            let (got, want) = (found.len(), source.edges);
            return Err(format!(
                "pattern occurrence {number}: found {got} edges for the blend; expected {want}"
            ));
        }
        Ok(found)
    }
}

/// Find the edge without a blend at the moved place of each blend face of the source feature.
pub(super) fn find_moved_blend_edges(
    body: &NamedSolid,
    history: &DocumentEditHistory,
    document: DocumentGuid,
    source: BlendSource,
    place: &dyn Fn([f64; 3]) -> [f64; 3],
) -> Result<Vec<Vec<u8>>, String> {
    let middles = middles_of_other_edges(body, history, document, source.feature)?;
    let faces = body.face_reference_keys(history, document)?;
    let mut matched = Vec::new();
    for face in faces.iter().filter(|k| is_named_by(source.feature, k)) {
        if let Ok(center) = body.face_bounds_center(history, document, face)
            && let Some(key) = moved_edge_for_center(center, place(center), &middles, source.size)
            && !matched.contains(key)
        {
            matched.push(key.clone());
        }
    }
    Ok(matched)
}

fn moved_edge_for_center<'a>(
    center: [f64; 3],
    target: [f64; 3],
    middles: &'a [EdgeMiddle],
    size: f64,
) -> Option<&'a Vec<u8>> {
    (dist(center, target) > size * 1.5)
        .then(|| nearest_edge(middles, target, size))
        .flatten()
}

fn is_named_by(feature: FeatureId, key: &[u8]) -> bool {
    ReferenceEnvelope::decode(key).is_ok_and(|name| name.context == feature.0)
}

/// The middle between the ends of each edge that `feature` did not make.
fn middles_of_other_edges(
    body: &NamedSolid,
    history: &DocumentEditHistory,
    document: DocumentGuid,
    feature: FeatureId,
) -> Result<Vec<EdgeMiddle>, String> {
    let edges = body.edge_reference_keys(history, document)?.into_iter();
    let others = edges.filter(|key| !is_named_by(feature, key));
    let middles = others.filter_map(|key| {
        let (a, b, _) = body.edge_span(history, document, &key).ok()?;
        Some(([0, 1, 2].map(|axis| (a[axis] + b[axis]) * 0.5), key))
    });
    Ok(middles.collect())
}

fn nearest_edge(middles: &[EdgeMiddle], target: [f64; 3], size: f64) -> Option<&Vec<u8>> {
    let reach = (size * 1.4).max(0.05);
    let near = middles
        .iter()
        .map(|(middle, key)| (dist(*middle, target), key));
    near.filter(|(distance, _)| *distance <= reach)
        .min_by(|a, b| a.0.total_cmp(&b.0))
        .map(|(_, key)| key)
}
