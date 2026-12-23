// SPDX-License-Identifier: GPL-2.0-only
//! Name a Loft through profiles from the curves of its sections (#4425).
use super::{
    section_body::{bind_named_faces_and_edges_section_body, incident_names},
    *,
};
use crate::{
    feature::sketch_loft::SketchLoftOutput, identity::SemanticReferenceName,
    kernel::loft::ProfileLoftCandidate,
};

impl BlendNamedTopology {
    pub(in crate::kernel::prism::named) fn from_profile_loft(
        history: &DocumentEditHistory,
        document: DocumentGuid,
        feature: FeatureId,
        candidate: ProfileLoftCandidate,
    ) -> Result<Self, String> {
        let name = |kind, role: &str, ids: &[u64]| {
            SemanticReferenceName::new(document, feature.0, kind, "loft", role, ids)?.encode()
        };
        let [(first, start), (last, end)] = candidate.caps;
        let caps = [
            (name(1, "start", &[first])?, start),
            (name(1, "end", &[last])?, end),
        ];
        let wall = with_parts(candidate.wall).into_iter();
        let wall = wall.map(|(role, sources, face)| Ok((name(1, role, &sources)?, face)));
        let mut faces = wall.collect::<Result<Vec<_>, String>>()?;
        let is_solid = candidate.output == SketchLoftOutput::Solid;
        faces.extend(caps);
        result_names::require_unique(&faces)?;
        // The caps give a name to the open edges of a surface, as they do in the solid.
        let edges = incident_names(
            document,
            feature,
            &candidate.solid,
            ShapeEnum::Edge,
            2,
            &faces,
        )?;
        if !is_solid {
            faces.truncate(faces.len() - 2);
        }
        bind_named_faces_and_edges_section_body(
            history,
            document,
            feature,
            name(4, "body", &[first, last])?,
            candidate.shape,
            candidate.resolution,
            Some(candidate.achieved),
            faces,
            edges,
        )
    }
}

/// A corner of one section can divide the curve of another section, and then the same curves make
/// two faces. Their number along the boundary of the first section keeps them apart.
fn with_parts(wall: Vec<(Vec<u64>, Shape)>) -> Vec<(&'static str, Vec<u64>, Shape)> {
    let mut seen: BTreeMap<Vec<u64>, u64> = BTreeMap::new();
    let mut parts = Vec::with_capacity(wall.len());
    for (mut sources, face) in wall {
        let part = seen.entry(sources.clone()).or_default();
        *part += 1;
        if *part == 1 {
            parts.push(("side", sources, face));
            continue;
        }
        sources.push(*part);
        parts.push(("side-part", sources, face));
    }
    parts
}
