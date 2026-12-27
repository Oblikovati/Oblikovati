// SPDX-License-Identifier: GPL-2.0-only
//! Regression tests for `features.add` `"mirror"` wire mode default, body-only option
//! rejection in features mode, and strict `bodyKey` / `bodyFeature` validation.

use crate::{
    document::PartDocument,
    eval::PartEvaluationService,
    feature::{mirror::MirrorMode, part::PartFeatureDefinition},
    features::PartFeatureSlice,
};
use oblikovati_api::wire::METHOD_FEATURES_ADD;
use oblikovati_foundation::DocumentId;
use oblikovati_sketch::{Sketch2D, SketchEntityId, SketchPlane};
use serde_json::{Value, json};

fn build_two_cylinder_doc(id: u64) -> (PartDocument, PartEvaluationService) {
    let mut doc = PartDocument::new(DocumentId::new(id).unwrap(), "MirrorWireValidation");
    let mut eval = PartEvaluationService::new();
    for (idx, cx) in [1.0f64, 3.0].into_iter().enumerate() {
        let mut sk = Sketch2D::default();
        let base = (idx as u64 + 1) * 10;
        sk.add_point(SketchEntityId(base + 1), [cx, 0.0]).unwrap();
        sk.add_circle(SketchEntityId(base + 2), SketchEntityId(base + 1), 0.3)
            .unwrap();
        let sk_id = doc
            .add_sketch(&format!("Sk{}", idx + 1), SketchPlane::xy(), sk)
            .unwrap();
        let req = json!({
            "kind": "extrude",
            "args": { "sketchIndex": doc.sketches().wire_index(sk_id).unwrap(), "profileIndex": 0, "distance": 0.5, "operation": "new" }
        });
        PartFeatureSlice::dispatch_wire(&mut doc, &mut eval, METHOD_FEATURES_ADD, &req.to_string())
            .unwrap();
    }
    (doc, eval)
}

fn dispatch_mirror(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    args: Value,
) -> Result<String, String> {
    let req = json!({ "kind": "mirror", "args": args });
    PartFeatureSlice::dispatch_wire(doc, eval, METHOD_FEATURES_ADD, &req.to_string())
        .map_err(|e| e.to_string())
}

#[test]
fn mirror_omitted_empty_and_null_mode_default_to_features() {
    for (idx, extra_mode) in [
        (10u64, None),
        (11u64, Some(json!(""))),
        (12u64, Some(Value::Null)),
    ] {
        let (mut doc, mut eval) = build_two_cylinder_doc(idx);
        let first = doc.features().features()[0].clone();
        let mut args = json!({
            "sourceFeatures": [first.name()],
            "origin": [0.0, 0.0, 0.0],
            "normal": [1.0, 0.0, 0.0],
        });
        if let Some(m) = extra_mode {
            args.as_object_mut().unwrap().insert("mode".into(), m);
        }
        dispatch_mirror(&mut doc, &mut eval, args).expect("default features mode should succeed");
        let added = doc.features().features().last().unwrap();
        let PartFeatureDefinition::Mirror(def) = added.definition() else {
            panic!("expected Mirror definition");
        };
        assert_eq!(def.mode(), MirrorMode::Features);
        assert_eq!(def.recipe().sources, vec![first.id()]);
        assert!(def.recipe().target_body.is_none());
        assert!(def.recipe().additional_target_bodies.is_empty());
    }
}

#[test]
fn mirror_non_string_mode_is_rejected_with_offending_value() {
    let (mut doc, mut eval) = build_two_cylinder_doc(13);
    let err = dispatch_mirror(
        &mut doc,
        &mut eval,
        json!({ "mode": 42, "origin": [0.0, 0.0, 0.0], "normal": [1.0, 0.0, 0.0] }),
    )
    .expect_err("non-string mode must fail");
    assert!(err.contains("42"), "expected offending value in {err}");
    assert!(err.contains("features"), "expected shape hint in {err}");
}

#[test]
fn mirror_features_mode_rejects_body_only_options() {
    let (mut doc, mut eval) = build_two_cylinder_doc(14);
    let first_name = doc.features().features()[0].name().to_owned();
    let cases = [
        ("removeOriginal", json!(true)),
        ("removeOriginal", json!("yes")),
        ("operation", json!("join")),
        ("operation", json!("newSolid")),
        ("operation", json!(99)),
        ("includeSurfaces", json!(true)),
        ("includedSurfaceKeys", json!(["AAAA"])),
        ("bodyKey", json!("AAAA")),
        ("bodyKeys", json!(["AAAA"])),
        ("bodyFeature", json!(1)),
    ];
    for (field, val) in cases {
        let mut args = json!({
            "mode": "features",
            "sourceFeatures": [first_name],
            "origin": [0.0, 0.0, 0.0],
            "normal": [1.0, 0.0, 0.0],
        });
        args.as_object_mut()
            .unwrap()
            .insert(field.into(), val.clone());
        let err = dispatch_mirror(&mut doc, &mut eval, args).unwrap_err();
        assert!(
            err.contains(field) && err.contains("body"),
            "case ({field}={val}) expected field & body-only message, got: {err}"
        );
    }
}

#[test]
fn mirror_body_mode_rejects_malformed_body_key_and_body_feature() {
    let (mut doc, mut eval) = build_two_cylinder_doc(15);
    let cases = [
        ("bodyKey", json!(123)),
        ("bodyKey", json!("")),
        ("bodyKey", json!("   ")),
        ("bodyKey", json!("!!!not-base64")),
        ("bodyFeature", json!("bad")),
        ("bodyFeature", json!(-1)),
        ("bodyKeys", json!([""])),
    ];
    for (field, val) in cases {
        let mut args = json!({
            "mode": "body",
            "origin": [0.0, 0.0, 0.0],
            "normal": [1.0, 0.0, 0.0],
        });
        args.as_object_mut()
            .unwrap()
            .insert(field.into(), val.clone());
        let err = dispatch_mirror(&mut doc, &mut eval, args).expect_err(&format!(
            "malformed {field}={val} must fail instead of falling back"
        ));
        assert!(
            err.contains(field),
            "expected field name {field} in error: {err}"
        );
    }
    // Verify no mirror feature was silently added by any failing request.
    assert_eq!(doc.features().features().len(), 2);
}
