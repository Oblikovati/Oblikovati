// SPDX-License-Identifier: GPL-2.0-only
//! Cucumber step bindings for Scenarios 9–10 of `advanced-surfacing/integration.feature`.

use super::AdvancedSurfacingWorld;
use super::harness::{add_feature, assert_healthy, wire_call};
use cucumber::{given, then, when};
use oblikovati_api::wire::*;
use oblikovati_model::surfacing::NurbsCurve3D;
use serde_json::json;

// --- Scenario 9: Undo, suspend, redo, and delete ---

#[given("an Advanced Surfaces feature in the history")]
fn given_surfacing_feature_in_history(world: &mut AdvancedSurfacingWorld) {
    let doc_id = world.doc_id();
    {
        let host = world.host();
        add_feature(
            &host,
            "skin",
            json!({
                "sections": [
                    NurbsCurve3D::line([0.0, 0.0, 0.0], [5.0, 0.0, 0.0]),
                    NurbsCurve3D::line([0.0, 4.0, 0.0], [5.0, 4.0, 0.0]),
                ]
            }),
        );
        add_feature(
            &host,
            "surfacePrimitive",
            json!({
                "primitive": "plane",
                "origin": [5.0, 0.0, 0.0],
                "uAxis": [1.0, 0.0, 0.0],
                "vAxis": [0.0, 1.0, 0.0],
                "width": 5.0,
                "height": 4.0,
            }),
        );
        add_feature(
            &host,
            featureargs::KIND_STITCH,
            json!({
                "surfaceRefs": ["Skin1", "SurfacePrimitive1"],
                "tolerance": "0.01 mm",
                "maintainAsSurface": true
            }),
        );
        assert_healthy(&host);
    }
    let skin_id = world
        .files
        .workspace()
        .session(doc_id)
        .unwrap()
        .snapshot()
        .work_geometry
        .features()
        .iter()
        .find(|f| f.name() == "Skin1")
        .unwrap()
        .id();
    world.lifecycle_skin_id = Some(skin_id);
}

#[when("I suspend it, undo, redo and delete it")]
fn when_suspend_undo_redo_delete(world: &mut AdvancedSurfacingWorld) {
    let doc_id = world.doc_id();
    let skin_id = world.lifecycle_skin_id.expect("lifecycle skin id");

    // 1. Suspend (suppress) Skin1.
    world
        .files
        .commands(doc_id)
        .unwrap()
        .run("Suspend Skin1", |snap, _| {
            snap.set_feature_suppressed(skin_id, true)
                .map_err(|e| e.to_string())
        })
        .expect("suspend Skin1");
    assert!(
        world
            .files
            .workspace()
            .session(doc_id)
            .unwrap()
            .snapshot()
            .feature_suppressed(skin_id)
            .unwrap()
    );

    // 2. Undo suspend -> Skin1 unsuppressed.
    world
        .files
        .commands(doc_id)
        .unwrap()
        .undo()
        .expect("undo suspend");
    assert!(
        !world
            .files
            .workspace()
            .session(doc_id)
            .unwrap()
            .snapshot()
            .feature_suppressed(skin_id)
            .unwrap()
    );

    // 3. Redo suspend -> Skin1 suppressed again.
    world
        .files
        .commands(doc_id)
        .unwrap()
        .redo()
        .expect("redo suspend");
    assert!(
        world
            .files
            .workspace()
            .session(doc_id)
            .unwrap()
            .snapshot()
            .feature_suppressed(skin_id)
            .unwrap()
    );

    // 4. Deleting Skin1 while Stitch depends on it reports a clear dependency error.
    let err = world
        .files
        .commands(doc_id)
        .unwrap()
        .run("Delete Skin1 (in use)", |snap, _| {
            snap.delete_datum(skin_id)
                .map(|_| ())
                .map_err(|e| e.to_string())
        })
        .expect_err("deleting feature with active dependent must report error");
    world.lifecycle_delete_error = Some(err.to_string());

    // 5. After removing dependent Stitch, deleting Skin1 succeeds cleanly.
    let stitch_id = world
        .files
        .workspace()
        .session(doc_id)
        .unwrap()
        .snapshot()
        .work_geometry
        .features()
        .iter()
        .find(|f| f.name().starts_with("Stitch"))
        .unwrap()
        .id();
    world
        .files
        .commands(doc_id)
        .unwrap()
        .run("Delete Stitch then Skin1", |snap, _| {
            snap.delete_datum(stitch_id).map_err(|e| e.to_string())?;
            snap.delete_datum(skin_id).map_err(|e| e.to_string())?;
            Ok::<(), String>(())
        })
        .expect("delete Stitch then Skin1");
    world.lifecycle_deleted_cleanly = !world.browser_feature_names().iter().any(|n| n == "Skin1");
}

#[then("dependent features update or report a clear error as for any existing feature")]
fn then_dependent_features_update_or_error(world: &mut AdvancedSurfacingWorld) {
    let err = world
        .lifecycle_delete_error
        .as_deref()
        .expect("expected dependency error on delete");
    assert!(
        !err.is_empty(),
        "expected non-empty dependency error message"
    );
    assert!(
        world.lifecycle_deleted_cleanly,
        "expected Skin1 removed cleanly once dependent was removed"
    );
    let host = world.host();
    assert_healthy(&host);
}

// --- Scenario 10: Save and reopen ---

#[given("a part with Advanced Surfaces features and a stitch of mixed surfaces")]
fn given_part_with_surfacing_and_mixed_stitch(world: &mut AdvancedSurfacingWorld) {
    let host = world.host();
    add_feature(
        &host,
        "skin",
        json!({
            "sections": [
                NurbsCurve3D::line([0.0, 0.0, 0.0], [5.0, 0.0, 0.0]),
                NurbsCurve3D::line([0.0, 4.0, 0.0], [5.0, 4.0, 0.0]),
            ]
        }),
    );
    add_feature(
        &host,
        "surfacePrimitive",
        json!({
            "primitive": "plane",
            "origin": [5.0, 0.0, 0.0],
            "uAxis": [1.0, 0.0, 0.0],
            "vAxis": [0.0, 1.0, 0.0],
            "width": 5.0,
            "height": 4.0,
        }),
    );
    add_feature(
        &host,
        featureargs::KIND_STITCH,
        json!({
            "surfaceRefs": ["Skin1", "SurfacePrimitive1"],
            "tolerance": "0.01 mm",
            "maintainAsSurface": true
        }),
    );
    assert_healthy(&host);
}

#[when("I save and reopen it")]
fn when_save_and_reopen(world: &mut AdvancedSurfacingWorld) {
    let doc_id = world.doc_id();
    let path = "/virtual/m49-integration-save-reopen.opd";
    let reopened_id = {
        let host = world.host();
        let _: serde_json::Value = wire_call(
            &host,
            METHOD_DOCUMENTS_SAVE_AS,
            &SaveDocumentAsArgs {
                document: doc_id,
                new_full_document_name: path.into(),
            },
        )
        .expect("saveAs");
        let _: serde_json::Value = wire_call(
            &host,
            METHOD_DOCUMENTS_CLOSE,
            &CloseDocumentArgs {
                id: doc_id,
                force: true,
            },
        )
        .expect("close");
        let reopened: DocumentInfo = wire_call(
            &host,
            METHOD_DOCUMENTS_OPEN,
            &OpenDocumentArgs {
                full_document_name: path.into(),
                visible: true,
                ..Default::default()
            },
        )
        .expect("reopen");
        reopened.id
    };
    world.doc_id = Some(reopened_id);
    world.saved_path = Some(path.into());
}

#[then("every feature and reference is intact and editable")]
fn then_features_intact_and_editable(world: &mut AdvancedSurfacingWorld) {
    assert_eq!(
        world.browser_feature_names(),
        vec!["Skin1", "SurfacePrimitive1", "Stitch Surface1"]
    );
    {
        let host = world.host();
        assert_healthy(&host);
        add_feature(
            &host,
            "surfacePrimitive",
            json!({
                "primitive": "plane",
                "origin": [0.0, 6.0, 0.0],
                "uAxis": [1.0, 0.0, 0.0],
                "vAxis": [0.0, 1.0, 0.0],
                "width": 3.0,
                "height": 2.0,
            }),
        );
    }
    assert_eq!(world.browser_feature_names().len(), 4);
    let doc_id = world.doc_id();
    world
        .files
        .commands(doc_id)
        .unwrap()
        .undo()
        .expect("undo edit");
    assert_eq!(world.browser_feature_names().len(), 3);
    world
        .files
        .commands(doc_id)
        .unwrap()
        .redo()
        .expect("redo edit");
    assert_eq!(world.browser_feature_names().len(), 4);
}
