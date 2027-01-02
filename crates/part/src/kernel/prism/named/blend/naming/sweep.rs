// SPDX-License-Identifier: GPL-2.0-only
use super::{
    section_body::{SectionBodyTarget, bind_named_faces_section_body},
    *,
};
use crate::identity::SemanticReferenceName;
use crate::kernel::sweep::{SweepCandidate, SweepFaceRole};

mod surface;

impl BlendNamedTopology {
    pub(crate) fn sweep_boolean_tool(
        &self,
        history: &DocumentEditHistory,
        document: DocumentGuid,
    ) -> Result<super::super::extrusion_boolean::BooleanTool, String> {
        let source = self.source_topology(history, document)?;
        Ok(super::super::extrusion_boolean::BooleanTool {
            shape: source.body,
            sources: source.entities,
            resolution: self.resolution,
        })
    }

    pub(in crate::kernel::prism::named) fn from_sweep(
        history: &DocumentEditHistory,
        document: DocumentGuid,
        feature: FeatureId,
        sources: [u64; 2],
        cand: SweepCandidate,
    ) -> Result<Self, String> {
        let achieved = Some(cand.achieved_tolerance());
        let body = SemanticReferenceName::new(document, feature.0, 4, "sweep", "body", &sources)?
            .encode()?;
        let faces = name_sweep_faces(document, feature, sources, cand.faces)?;
        let ctx = (history, document, feature);
        let target = SectionBodyTarget::new(ctx, body, cand.shape, cand.resolution, achieved);
        bind_named_faces_section_body(target, faces)
    }
}

fn name_sweep_faces(
    document: DocumentGuid,
    feature: FeatureId,
    sources: [u64; 2],
    source_faces: Vec<(SweepFaceRole, Shape)>,
) -> Result<Vec<(Vec<u8>, Shape)>, String> {
    source_faces
        .into_iter()
        .map(|(role, shape)| Ok((sweep_face_name(document, feature, sources, role)?, shape)))
        .collect()
}

fn sweep_face_name(
    doc: DocumentGuid,
    feat: FeatureId,
    sources: [u64; 2],
    role: SweepFaceRole,
) -> Result<Vec<u8>, String> {
    let (tag, ids): (&str, Vec<u64>) = match role {
        SweepFaceRole::Start => ("start", sources.to_vec()),
        SweepFaceRole::End => ("end", sources.to_vec()),
        SweepFaceRole::Side { profile, path } => {
            ("side", vec![sources[0], sources[1], profile.0, path.0])
        }
    };
    SemanticReferenceName::new(doc, feat.0, 1, "sweep", tag, &ids)?.encode()
}
