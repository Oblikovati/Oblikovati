// SPDX-License-Identifier: GPL-2.0-only
use super::{
    section_body::{SectionBodyTarget, bind_named_faces_section_body},
    *,
};
use crate::identity::SemanticReferenceName;
use crate::kernel::coil::{CoilCandidate, CoilFaceRole};

impl BlendNamedTopology {
    pub(in crate::kernel::prism::named) fn from_coil(
        history: &DocumentEditHistory,
        document: DocumentGuid,
        feature: FeatureId,
        sketch_id: u64,
        cand: CoilCandidate,
    ) -> Result<Self, String> {
        let achieved = Some(cand.achieved_tolerance());
        let body =
            SemanticReferenceName::new(document, feature.0, 4, "coil", "body", &[sketch_id])?
                .encode()?;
        let faces = name_coil_faces(document, feature, sketch_id, cand.faces)?;
        let target = SectionBodyTarget {
            history,
            document,
            feature,
            body,
            shape: cand.shape,
            resolution: cand.resolution,
            achieved,
        };
        bind_named_faces_section_body(target, faces)
    }
}

fn name_coil_faces(
    document: DocumentGuid,
    feature: FeatureId,
    sketch_id: u64,
    source_faces: Vec<(CoilFaceRole, Shape)>,
) -> Result<Vec<(Vec<u8>, Shape)>, String> {
    source_faces
        .into_iter()
        .map(|(role, shape)| Ok((coil_face_name(document, feature, sketch_id, role)?, shape)))
        .collect()
}

fn coil_face_name(
    document: DocumentGuid,
    feature: FeatureId,
    sketch_id: u64,
    role: CoilFaceRole,
) -> Result<Vec<u8>, String> {
    let name = match role {
        CoilFaceRole::Start => {
            SemanticReferenceName::new(document, feature.0, 1, "coil", "start", &[sketch_id])
        }
        CoilFaceRole::End => {
            SemanticReferenceName::new(document, feature.0, 1, "coil", "end", &[sketch_id])
        }
        CoilFaceRole::Side(curve) => {
            SemanticReferenceName::new(document, feature.0, 1, "coil", "side", &[sketch_id, curve])
        }
    }?;
    name.encode()
}
