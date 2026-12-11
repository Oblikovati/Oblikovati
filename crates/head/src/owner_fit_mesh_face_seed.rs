// SPDX-License-Identifier: GPL-2.0-only
//! Edit seeds and input conversions for Part Surface Fit Mesh Face (#3918).
use crate::runtime::gui_dto_bridge::{FromGui, ToGui};
use oblikovati_automation::FitMeshFaceInputs;
use oblikovati_gui::{GuiFitMeshFaceEditSeed, GuiFitMeshFaceRequest};
use oblikovati_model::{
    feature::{FeatureId, imported_model::ImportedFileKind, part::PartFeatureDefinition},
    history::DocumentSnapshot,
};
use std::collections::BTreeMap;

pub(super) fn edit_seeds(
    snapshot: &DocumentSnapshot,
) -> BTreeMap<FeatureId, GuiFitMeshFaceEditSeed> {
    snapshot
        .work_geometry
        .features()
        .iter()
        .filter_map(|feature| {
            let PartFeatureDefinition::FitMeshFace(definition) = feature.definition() else {
                return None;
            };
            Some((
                feature.id(),
                GuiFitMeshFaceEditSeed {
                    target_body: definition.target_body().to_vec(),
                    facets: definition.facets().to_vec(),
                    face_type: definition.face_type().to_gui(),
                    brush_size: definition.brush_size(),
                    tolerance_cm: definition.tolerance_cm(),
                },
            ))
        })
        .collect()
}

pub(super) fn has_active_mesh_body(snapshot: &DocumentSnapshot) -> bool {
    let end = snapshot.work_geometry.effective_end();
    snapshot.work_geometry.features()[..end]
        .iter()
        .any(|feature| {
            let suppressed = snapshot
                .feature_suppressed(feature.id())
                .unwrap_or(feature.suppressed());
            !suppressed
                && matches!(
                    feature.definition(),
                    PartFeatureDefinition::ImportedModel(def)
                        if def.file_kind() == ImportedFileKind::Stl
                )
        })
}

pub(super) fn request_to_inputs(request: &GuiFitMeshFaceRequest) -> FitMeshFaceInputs {
    FitMeshFaceInputs {
        target_body: request.target_body.clone(),
        facets: request.facets.clone(),
        face_type: request.face_type.from_gui(),
        brush_size: request.brush_size,
        tolerance_cm: request.tolerance_cm,
    }
}
