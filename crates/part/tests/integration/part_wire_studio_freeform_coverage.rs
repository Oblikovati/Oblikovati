// SPDX-License-Identifier: GPL-2.0-only
//! Tier-2 integration coverage for `PartFeatureSlice::dispatch_wire` across Studio collections,
//! Freeform SubD cage mutations & NURBS conversion, and transient B-Rep primitives (#4307).

use crate::support::part_doc;
use oblikovati_api::{
    types::Color,
    wire::{
        BrepHandleArgs, CollectionsAssignBodiesArgs, CollectionsCreateArgs, CollectionsDeleteArgs,
        CollectionsRenameArgs, CollectionsSetPropertiesArgs, CreaseFreeformEdgesArgs,
        CreatePrimitiveArgs, FreeformConvertToNurbsArgs, FreeformGetCageArgs,
        METHOD_BREP_CREATE_PRIMITIVE, METHOD_BREP_DELETE, METHOD_BREP_DESCRIBE, METHOD_BREP_LIST,
        METHOD_COLLECTIONS_ASSIGN_BODIES, METHOD_COLLECTIONS_CREATE, METHOD_COLLECTIONS_DELETE,
        METHOD_COLLECTIONS_LIST, METHOD_COLLECTIONS_RENAME, METHOD_COLLECTIONS_SET_PROPERTIES,
        METHOD_FEATURES_ADD, METHOD_FREEFORM_CONVERT_TO_NURBS, METHOD_FREEFORM_CREASE_EDGES,
        METHOD_FREEFORM_GET_CAGE, METHOD_FREEFORM_MOVE_VERTICES, METHOD_FREEFORM_SET_LEVEL,
        MoveFreeformVerticesArgs, SetFreeformLevelArgs,
    },
};
use oblikovati_part::{PartDocument, PartEvaluationService, PartFeatureSlice};
use serde::Serialize;
use serde_json::{Value, json};

fn call_ok<T: Serialize>(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    method: &str,
    req: &T,
) -> Value {
    let raw = serde_json::to_string(req).unwrap();
    let reply = PartFeatureSlice::dispatch_wire(doc, eval, method, &raw)
        .unwrap_or_else(|e| panic!("wire {method} failed: {e}"));
    serde_json::from_str(&reply).unwrap()
}

fn call_err<T: Serialize>(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    method: &str,
    req: &T,
) {
    let raw = serde_json::to_string(req).unwrap();
    assert!(
        PartFeatureSlice::dispatch_wire(doc, eval, method, &raw).is_err(),
        "expected wire {method} to reject invalid input"
    );
}

#[test]
fn wire_studio_collections_freeform_subd_and_transient_brep_primitives() {
    let mut doc = part_doc(920, "StudioFreeformBrep");
    let mut eval = PartEvaluationService::new();
    verify_studio_collections(&mut doc, &mut eval);
    verify_freeform_cage_and_nurbs(&mut doc, &mut eval);
    verify_transient_brep_and_npb(&mut doc, &mut eval);
}

fn verify_studio_collections(doc: &mut PartDocument, eval: &mut PartEvaluationService) {
    let empty = call_ok(doc, eval, METHOD_COLLECTIONS_LIST, &json!({}));
    assert!(empty["collections"].is_null());
    let c1 = call_ok(
        doc,
        eval,
        METHOD_COLLECTIONS_CREATE,
        &CollectionsCreateArgs {
            name: "Outer Shells".into(),
            body_keys: Some(vec!["aa11".into()]),
            ..CollectionsCreateArgs::default()
        },
    );
    let cid1 = c1["collection"]["id"].as_str().unwrap().to_owned();
    let c2 = call_ok(
        doc,
        eval,
        METHOD_COLLECTIONS_CREATE,
        &CollectionsCreateArgs {
            name: "Inner Ribs".into(),
            body_keys: Some(vec!["aa11".into(), "bb22".into()]),
            ..CollectionsCreateArgs::default()
        },
    );
    let cid2 = c2["collection"]["id"].as_str().unwrap().to_owned();
    let renamed = call_ok(
        doc,
        eval,
        METHOD_COLLECTIONS_RENAME,
        &CollectionsRenameArgs {
            id: cid1.clone(),
            name: "Primary Shells".into(),
        },
    );
    assert_eq!(renamed["collection"]["name"], "Primary Shells");
    update_and_delete_collections(doc, eval, &cid1, cid2);
}

fn update_and_delete_collections(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    cid1: &str,
    cid2: String,
) {
    for mode in ["add", "remove", "replace"] {
        let _ = call_ok(
            doc,
            eval,
            METHOD_COLLECTIONS_ASSIGN_BODIES,
            &CollectionsAssignBodiesArgs {
                id: cid1.into(),
                body_keys: Some(vec!["cc33".into()]),
                mode: mode.into(),
            },
        );
    }
    call_err(
        doc,
        eval,
        METHOD_COLLECTIONS_ASSIGN_BODIES,
        &CollectionsAssignBodiesArgs {
            id: cid1.into(),
            body_keys: None,
            mode: "bogus".into(),
        },
    );
    let props = call_ok(
        doc,
        eval,
        METHOD_COLLECTIONS_SET_PROPERTIES,
        &CollectionsSetPropertiesArgs {
            id: cid1.into(),
            visible: Some(Box::new(false)),
            color: Some(Box::new(Color::default())),
            reference_lock: Some(Box::new(true)),
            ..Default::default()
        },
    );
    assert_eq!(props["collection"]["visible"], false);
    let del = call_ok(
        doc,
        eval,
        METHOD_COLLECTIONS_DELETE,
        &CollectionsDeleteArgs { id: cid2 },
    );
    assert_eq!(del["deleted"], true);
}

fn verify_freeform_cage_and_nurbs(doc: &mut PartDocument, eval: &mut PartEvaluationService) {
    let added = call_ok(
        doc,
        eval,
        METHOD_FEATURES_ADD,
        &json!({
            "kind": "freeformBox",
            "args": { "sizeX": "20 mm", "sizeY": "20 mm", "sizeZ": "20 mm", "level": 2 }
        }),
    );
    let fid = added["id"].as_u64().unwrap();
    let _ = call_ok(
        doc,
        eval,
        METHOD_FREEFORM_SET_LEVEL,
        &SetFreeformLevelArgs { id: fid, level: 2 },
    );
    let _ = call_ok(
        doc,
        eval,
        METHOD_FREEFORM_MOVE_VERTICES,
        &MoveFreeformVerticesArgs {
            id: fid,
            vertices: Some(vec![0, 1]),
            translation: [0.1, 0.0, 0.2],
        },
    );
    let _ = call_ok(
        doc,
        eval,
        METHOD_FREEFORM_CREASE_EDGES,
        &CreaseFreeformEdgesArgs {
            id: fid,
            edges: Some(vec![[0, 1]]),
            sharpness: 0.75,
        },
    );
    let cage = call_ok(
        doc,
        eval,
        METHOD_FREEFORM_GET_CAGE,
        &FreeformGetCageArgs { id: fid },
    );
    assert!(!cage["vertices"].as_array().unwrap().is_empty());
    let nurbs = call_ok(
        doc,
        eval,
        METHOD_FREEFORM_CONVERT_TO_NURBS,
        &FreeformConvertToNurbsArgs {
            id: fid,
            ..FreeformConvertToNurbsArgs::default()
        },
    );
    assert!(nurbs.is_object());
}

fn verify_transient_brep_and_npb(doc: &mut PartDocument, eval: &mut PartEvaluationService) {
    let blk = call_ok(
        doc,
        eval,
        METHOD_BREP_CREATE_PRIMITIVE,
        &CreatePrimitiveArgs {
            kind: "block".into(),
            min: Some(vec![10.0, 0.0, 0.0]),
            max: Some(vec![12.0, 2.0, 2.0]),
            ..CreatePrimitiveArgs::default()
        },
    );
    let h_blk = blk["handle"].as_i64().unwrap();
    let _ = call_ok(
        doc,
        eval,
        METHOD_BREP_CREATE_PRIMITIVE,
        &CreatePrimitiveArgs {
            kind: "cylinderCone".into(),
            bottom: Some(vec![0.0, 0.0, 0.0]),
            top: Some(vec![0.0, 0.0, 3.0]),
            bottom_radius: 1.5,
            top_radius: 1.0,
            ..CreatePrimitiveArgs::default()
        },
    );
    let sph = call_ok(
        doc,
        eval,
        METHOD_BREP_CREATE_PRIMITIVE,
        &CreatePrimitiveArgs {
            kind: "sphere".into(),
            center: Some(vec![0.0, 0.0, 0.0]),
            radius: 1.5,
            ..CreatePrimitiveArgs::default()
        },
    );
    let h_sph = sph["handle"].as_i64().unwrap();
    let list = call_ok(doc, eval, METHOD_BREP_LIST, &json!({}));
    assert_eq!(list["handles"].as_array().unwrap().len(), 3);
    let desc = call_ok(
        doc,
        eval,
        METHOD_BREP_DESCRIBE,
        &BrepHandleArgs { handle: h_blk },
    );
    assert_eq!(desc["stats"]["solid"], true);
    let del = call_ok(
        doc,
        eval,
        METHOD_BREP_DELETE,
        &BrepHandleArgs { handle: h_sph },
    );
    assert_eq!(del["ok"], true);
    // The contract accepts a handle "returned by brep.createFromDefinition or any brep.* method".
    let base = |handle: i64| json!({ "kind": "nonParametricBaseFeature", "args": { "bodyHandle": handle } });
    call_ok(doc, eval, METHOD_FEATURES_ADD, &base(h_blk));
    call_err(doc, eval, METHOD_FEATURES_ADD, &base(h_sph));
}
