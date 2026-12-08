// SPDX-License-Identifier: GPL-2.0-only
use super::*;
use oblikovati_model::{
    feature::{FeatureId, sketch_prism::SketchPrismDefinition, work_geometry::DatumLength},
    history::{DocumentEditHistory, DocumentSnapshot},
    identity::RecipeIdAllocator,
};

fn stored_owner() -> DocumentEditHistory {
    let mut document = selected_sketch_document();
    document
        .parameters
        .insert_expression(3, "depth", oblikovati_api::types::USER_PARAM, "2 cm")
        .unwrap();
    let ids = RecipeIdAllocator::restore(None, document.parameters.ids()).unwrap();
    let mut owner = DocumentEditHistory::new(document, ids).unwrap();
    let token = owner.begin("Extrude inputs").unwrap();
    let definition = stored_definition();
    owner
        .create_sketch_prism(&token, "Extrude", definition)
        .unwrap();
    owner.commit(&token, false).unwrap();
    owner
}

fn stored_document_guid() -> oblikovati_model::identity::DocumentGuid {
    "11111111-2222-3333-4444-555555555555".parse().unwrap()
}

fn retain_stored_sketch_prism(
    snapshot: &DocumentSnapshot,
    feature: FeatureId,
) -> Result<oblikovati_martensite::PrismProbeSnapshot, String> {
    oblikovati_martensite::retain_stored_sketch_prism(snapshot, stored_document_guid(), feature)
}

fn stored_definition() -> SketchPrismDefinition {
    SketchPrismDefinition::new(
        SKETCH,
        selected_sketch_boundary(),
        [
            DatumLength::Constant(0.),
            DatumLength::Constant(0.),
            DatumLength::Parameter(3),
        ],
    )
    .unwrap()
}

#[path = "stored/replay.rs"]
mod replay;
#[path = "stored/session.rs"]
mod session;
