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

type NamedShapes = Vec<(Vec<u8>, Shape)>;

/// The names of one loft feature.
struct LoftNames {
    document: DocumentGuid,
    feature: FeatureId,
}

impl LoftNames {
    fn name(&self, kind: u32, role: &str, ids: &[u64]) -> Result<Vec<u8>, String> {
        SemanticReferenceName::new(self.document, self.feature.0, kind, "loft", role, ids)?.encode()
    }

    /// Name the faces of the wall, and then the two caps.
    fn faces(
        &self,
        wall: Vec<(Vec<u64>, Shape)>,
        [(first, start), (last, end)]: [(u64, Shape); 2],
    ) -> Result<NamedShapes, String> {
        let wall = with_parts(wall).into_iter();
        let wall = wall.map(|(role, sources, face)| Ok((self.name(1, role, &sources)?, face)));
        let mut faces = wall.collect::<Result<NamedShapes, String>>()?;
        faces.push((self.name(1, "start", &[first])?, start));
        faces.push((self.name(1, "end", &[last])?, end));
        result_names::require_unique(&faces)?;
        Ok(faces)
    }

    fn edges(&self, solid: &Shape, faces: &[(Vec<u8>, Shape)]) -> Result<NamedShapes, String> {
        let kind = ShapeEnum::Edge;
        incident_names(self.document, self.feature, solid, kind, 2, faces)
    }
}

impl BlendNamedTopology {
    pub(in crate::kernel::prism::named) fn from_profile_loft(
        history: &DocumentEditHistory,
        document: DocumentGuid,
        feature: FeatureId,
        candidate: ProfileLoftCandidate,
    ) -> Result<Self, String> {
        let names = LoftNames { document, feature };
        let sections = [candidate.caps[0].0, candidate.caps[1].0];
        let mut faces = names.faces(candidate.wall, candidate.caps)?;
        // The caps give a name to the open edges of a surface, as they do in the solid.
        let edges = names.edges(&candidate.solid, &faces)?;
        if candidate.output != SketchLoftOutput::Solid {
            faces.truncate(faces.len() - 2);
        }
        bind_named_faces_and_edges_section_body(
            history,
            document,
            feature,
            names.name(4, "body", &sections)?,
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
