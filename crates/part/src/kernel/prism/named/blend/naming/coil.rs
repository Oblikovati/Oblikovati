// SPDX-License-Identifier: GPL-2.0-only
use super::{section_body::bind_named_faces_section_body, *};
use crate::kernel::coil::{CoilCandidate, CoilFaceRole};
use crate::identity::SemanticReferenceName;

impl BlendNamedTopology {
    pub(in crate::kernel::prism::named) fn from_coil(
        history: &DocumentEditHistory,
        document: DocumentGuid,
        feature: FeatureId,
        sketch_id: u64,
        candidate: CoilCandidate,
    ) -> Result<Self, String> {
        let achieved_tolerance = Some(candidate.achieved_tolerance());
        let body =
            SemanticReferenceName::new(document, feature.0, 4, "coil", "body", &[sketch_id])?
                .encode()?;
        let faces = name_coil_faces(document, feature, sketch_id, candidate.faces)?;
        bind_named_faces_section_body(
            history,
            document,
            feature,
            body,
            candidate.shape,
            candidate.resolution,
            achieved_tolerance,
            faces,
        )
    }
}

fn name_coil_faces(
    document: DocumentGuid,
    feature: FeatureId,
    sketch_id: u64,
    source_faces: Vec<(CoilFaceRole, Shape)>,
) -> Result<Vec<(Vec<u8>, Shape)>, String> {
    let mut faces = Vec::with_capacity(source_faces.len());
    for (role, shape) in source_faces {
        let name = match role {
            CoilFaceRole::Start => {
                SemanticReferenceName::new(document, feature.0, 1, "coil", "start", &[sketch_id])
            }
            CoilFaceRole::End => {
                SemanticReferenceName::new(document, feature.0, 1, "coil", "end", &[sketch_id])
            }
            CoilFaceRole::Side(curve) => SemanticReferenceName::new(
                document,
                feature.0,
                1,
                "coil",
                "side",
                &[sketch_id, curve],
            ),
        }?;
        faces.push((name.encode()?, shape));
    }
    Ok(faces)
}
