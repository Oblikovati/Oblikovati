// SPDX-License-Identifier: GPL-2.0-only
//! Acceptance tests for `PartDocument` encapsulation, atomic invariants, and `PartFeatureGraph`.

use crate::support::rect_sketch;
use oblikovati_foundation::{Document, DocumentId, DocumentKind, EditHistory};
use oblikovati_part::{
    BooleanOp, ExtrudeRecipe, FilletRecipe, OriginItem, PartDocument, PartFeatureGraph,
    PartFeatureKind, PartFeatureRecipe, ScalarExpr, WorkPlaneRecipe,
};
use oblikovati_sketch::SketchPlane;

#[test]
fn part_document_enforces_atomic_parameter_model_state_and_dirty_invariants() {
    let mut doc = PartDocument::new(DocumentId::new(1).unwrap(), "Bracket");
    assert_eq!(doc.kind(), DocumentKind::Part);
    let depth = doc.add_user_parameter("depth", "2 cm").unwrap();
    let sk = doc
        .add_sketch(
            "Sketch1",
            SketchPlane::xy(),
            rect_sketch(0.0, 0.0, 4.0, 3.0),
        )
        .unwrap();

    let ext = doc
        .add_feature(
            "Extrusion1",
            PartFeatureRecipe::Extrude(ExtrudeRecipe {
                sketch_id: sk,
                distance: ScalarExpr::Parameter(depth),
                symmetric: false,
                taper_angle_rad: None,
                operation: BooleanOp::NewBody,
                target_body: None,
            }),
        )
        .unwrap();
    let fillet = doc
        .add_feature(
            "Fillet1",
            PartFeatureRecipe::Fillet(FilletRecipe {
                target_body: ext,
                edge_keys: Vec::new(),
                radius: ScalarExpr::Constant(0.2),
            }),
        )
        .unwrap();

    // Clearing dirty tracking simulates post-evaluation adoption.
    doc.clear_dirty_tracking();
    assert_eq!(doc.earliest_dirty_feature(), None);
    let gen_before = doc.generation();

    // Parameter mutation atomically updates ModelStateMembers and marks earliest dirty feature.
    doc.set_parameter_expression(depth, "3 cm").unwrap();
    assert!(doc.generation() > gen_before);
    assert_eq!(doc.earliest_dirty_feature(), Some(0));
    assert!(
        !doc.model_states().parameter_table().bases().is_empty(),
        "active model state parameter table must synchronize atomically"
    );

    // Downstream dependency guards refuse deleting Extrusion1 or Sketch1 while Fillet1 depends on it.
    assert!(doc.delete_feature(ext).is_err());
    assert!(doc.delete_sketch(sk).is_err());

    // Suppression synchronizes both PartFeatureGraph and ModelStateMembers atomically.
    doc.set_feature_suppressed(fillet, true).unwrap();
    assert!(doc.features().get(fillet).unwrap().suppressed());
    assert!(doc.model_states().suppressed(fillet.raw(), false));

    // Model state creation and switching restores per-member suppression overrides atomically.
    let alt = doc.add_model_state("Unsuppressed").unwrap();
    doc.activate_model_state(alt).unwrap();
    doc.set_feature_suppressed(fillet, false).unwrap();
    assert!(!doc.features().get(fillet).unwrap().suppressed());

    let primary = doc.model_states().list()[0].id;
    doc.activate_model_state(primary).unwrap();
    assert!(doc.features().get(fillet).unwrap().suppressed());

    // Deleting Fillet1 removes it from PartFeatureGraph AND forgets it in ModelStateMembers.
    let removed = doc.delete_feature(fillet).unwrap();
    assert_eq!(removed.kind(), PartFeatureKind::Fillet);
    assert!(doc.features().get(fillet).is_none());
    assert!(
        !doc.model_states()
            .referenced_features()
            .any(|id| id == fillet.raw())
    );

    // Now Extrusion1 and Sketch1 can be deleted cleanly.
    doc.delete_feature(ext).unwrap();
    doc.delete_sketch(sk).unwrap();
    assert!(doc.features().is_empty());
}

#[test]
fn part_document_supports_edit_history_undo_redo_reorder_eop_and_metadata() {
    let initial = PartDocument::new(DocumentId::new(2).unwrap(), "Block");
    let mut history = EditHistory::new(initial, 16);

    let doc = history.begin_transaction().unwrap();
    let sk = doc
        .add_sketch("Base", SketchPlane::xy(), rect_sketch(0.0, 0.0, 2.0, 2.0))
        .unwrap();
    let p1 = doc
        .add_feature(
            "Plane1",
            PartFeatureRecipe::WorkPlane(WorkPlaneRecipe::Fixed {
                origin: [0.0, 0.0, 1.0],
                x_axis: [1.0, 0.0, 0.0],
                y_axis: [0.0, 1.0, 0.0],
            }),
        )
        .unwrap();
    let ext = doc
        .add_feature(
            "Ext1",
            PartFeatureRecipe::Extrude(ExtrudeRecipe {
                sketch_id: sk,
                distance: ScalarExpr::Constant(1.0),
                symmetric: false,
                taper_angle_rad: None,
                operation: BooleanOp::NewBody,
                target_body: None,
            }),
        )
        .unwrap();
    // Reordering independent features succeeds; setting EOP clamps effective features.
    doc.reorder_feature(ext, 0).unwrap();
    assert_eq!(doc.features().features()[0].id(), ext);
    doc.set_end_of_part(Some(1)).unwrap();
    assert_eq!(doc.features().effective_len(), 1);
    doc.set_body_name("Solid1", "MainHousing");
    assert!(doc.set_origin_visibility(OriginItem::XyPlane, true));
    assert!(!doc.set_origin_visibility(OriginItem::XyPlane, true));
    doc.update_design_views(|dv| {
        let _ = dv.list().len();
        Ok(())
    })
    .unwrap();
    doc.update_assets(|assets| {
        let _ = assets.materials();
        Ok(())
    })
    .unwrap();
    // Program recipe round-trip preserves exact graph structure.
    let prog = doc.features().to_program_recipe();
    let restored = PartFeatureGraph::from_program_recipe(&prog).unwrap();
    assert_eq!(&restored, doc.features());
    assert_eq!(restored.get(p1).unwrap().kind(), PartFeatureKind::WorkPlane);
    history.commit().unwrap();

    assert_eq!(history.current().features().len(), 2);
    assert!(
        history
            .current()
            .origin_visibility()
            .is_visible(OriginItem::XyPlane)
    );
    assert_eq!(
        history
            .current()
            .body_names()
            .get("Solid1")
            .map(String::as_str),
        Some("MainHousing")
    );

    history.undo().unwrap();
    assert!(history.current().features().is_empty());
    history.redo().unwrap();
    assert_eq!(history.current().features().len(), 2);
}
