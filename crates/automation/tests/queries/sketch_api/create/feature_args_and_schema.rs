// SPDX-License-Identifier: GPL-2.0-only
//! Regression coverage for #4215 (unknown add_feature argument rejection) and
//! #4213 (features.list schema, sketch.autoDimension, commands.list, ribbon.list,
//! and read-only gate diagnostics).
use super::*;
use oblikovati_automation::feature_args_schema::{accepted_keys, feature_kind_infos};
use serde_json::json;

#[test]
fn extrude_rejects_unknown_keys_before_mutating_model() {
    let (mut files, doc, mut guids) = configured_files(DOCUMENT_PART, Default::default());
    let sketch_index = {
        let client = Client::new(FileHost::new(&mut files, &mut guids, "test"));
        let sk = client
            .sketch()
            .create(&CreateSketchArgs {
                plane: "XY".into(),
                ..Default::default()
            })
            .expect("create sketch");
        client
            .sketch()
            .add_entity(&AddSketchEntityArgs {
                sketch_index: sk.sketch_index,
                kind: "circle".into(),
                points: Some(vec![Some(vec![0.0, 0.0])]),
                radius: "10 mm".into(),
                ..Default::default()
            })
            .expect("add circle");
        sk.sketch_index
    };
    let generation_before = files.workspace().session(doc).unwrap().generation();
    let features_before = files
        .workspace()
        .session(doc)
        .unwrap()
        .snapshot()
        .work_geometry
        .features()
        .len();

    for (key, val) in [
        ("flip", json!(true)),
        ("reverse", json!(true)),
        ("flipped", json!(true)),
        ("termination", json!("through-all")),
    ] {
        let mut obj = serde_json::Map::new();
        obj.insert("sketchIndex".into(), json!(sketch_index));
        obj.insert("profileIndex".into(), json!(0));
        obj.insert("distance".into(), json!("23 mm"));
        obj.insert("operation".into(), json!("new"));
        obj.insert(key.into(), val);
        let err = Client::new(FileHost::new(&mut files, &mut guids, "test"))
            .features()
            .add(&AddFeatureArgs {
                kind: "extrude".into(),
                args: serde_json::from_value(serde_json::Value::Object(obj)).unwrap(),
            })
            .expect_err("unknown extrude key must fail");
        let msg = err.to_string();
        assert!(
            msg.contains(key),
            "error for {key} should name the unknown key: {msg}"
        );
        assert!(
            msg.contains("direction") && msg.contains("extent"),
            "error for {key} should list accepted keys: {msg}"
        );
    }

    assert_eq!(
        files.workspace().session(doc).unwrap().generation(),
        generation_before,
        "rejected add_feature must not mutate document generation"
    );
    assert_eq!(
        files
            .workspace()
            .session(doc)
            .unwrap()
            .snapshot()
            .work_geometry
            .features()
            .len(),
        features_before
    );
}

#[test]
fn every_feature_kind_rejects_unknown_argument_keys_without_mutation() {
    let (mut files, doc, mut guids) = configured_files(DOCUMENT_PART, Default::default());
    let generation_before = files.workspace().session(doc).unwrap().generation();

    let kinds = Client::new(FileHost::new(&mut files, &mut guids, "test"))
        .features()
        .list()
        .expect("features.list should succeed")
        .kinds
        .expect("kinds present");
    assert!(!kinds.is_empty(), "expected non-empty feature kinds list");

    for info in &kinds {
        let accepted = accepted_keys(&info.kind).expect("schema keys for listed kind");
        let err = Client::new(FileHost::new(&mut files, &mut guids, "test"))
            .features()
            .add(&AddFeatureArgs {
                kind: info.kind.clone(),
                args: serde_json::from_value(json!({ "bogusUnknownKey": true })).unwrap(),
            })
            .expect_err("unknown key must fail for every feature kind");
        let msg = err.to_string();
        assert!(
            msg.contains("bogusUnknownKey"),
            "kind {} error must name unknown key: {msg}",
            info.kind
        );
        assert!(
            msg.contains(accepted[0]),
            "kind {} error must list accepted keys: {msg}",
            info.kind
        );
    }

    assert_eq!(
        files.workspace().session(doc).unwrap().generation(),
        generation_before
    );
}

#[test]
fn feature_kinds_schema_exposes_extrude_types_and_allowed_values() {
    let (mut files, _, mut guids) = configured_files(DOCUMENT_PART, Default::default());
    let listed = Client::new(FileHost::new(&mut files, &mut guids, "test"))
        .features()
        .list()
        .expect("features.list")
        .kinds
        .expect("kinds");
    assert_eq!(listed.len(), feature_kind_infos().len());

    let extrude = listed
        .iter()
        .find(|info| info.kind == "extrude")
        .expect("extrude kind in schema");
    let schema = extrude.schema.0.as_ref().expect("extrude schema object");
    let props = schema
        .get("properties")
        .and_then(|v| v.as_object())
        .expect("properties object");
    for required_key in [
        "sketchIndex",
        "profileIndex",
        "distance",
        "operation",
        "extent",
        "direction",
        "toFace",
    ] {
        let prop = props
            .get(required_key)
            .unwrap_or_else(|| panic!("missing extrude property {required_key}"));
        assert!(
            prop.get("type").and_then(|v| v.as_str()).is_some(),
            "extrude property {required_key} should declare type"
        );
    }
    let dir_enum = props["direction"]["enum"]
        .as_array()
        .expect("direction enum");
    assert!(dir_enum.iter().any(|v| v == "negative"));
    let extent_enum = props["extent"]["enum"].as_array().expect("extent enum");
    assert!(extent_enum.iter().any(|v| v == "through-all"));
}

#[test]
fn auto_dimension_lowers_dof_and_is_idempotent_when_fully_constrained() {
    let (mut files, _, mut guids) = configured_files(DOCUMENT_PART, Default::default());
    let client = Client::new(FileHost::new(&mut files, &mut guids, "test"));
    let sk = client
        .sketch()
        .create(&CreateSketchArgs {
            plane: "XY".into(),
            ..Default::default()
        })
        .expect("create sketch");
    client
        .sketch()
        .add_entity(&AddSketchEntityArgs {
            sketch_index: sk.sketch_index,
            kind: "rectangle".into(),
            points: Some(vec![Some(vec![0.0, 0.0]), Some(vec![2.0, 1.0])]),
            ..Default::default()
        })
        .expect("add rectangle");

    let before = client
        .sketch()
        .constraint_status(&SketchArgs {
            sketch_index: sk.sketch_index,
        })
        .expect("constraint_status before");
    let first = client
        .sketch()
        .auto_dimension(&SketchArgs {
            sketch_index: sk.sketch_index,
        })
        .expect("first auto_dimension should succeed");
    assert!(
        first.added > 0,
        "expected auto_dimension to add constraints"
    );
    assert!(
        first.dof < before.dof,
        "expected auto_dimension to lower DOF (before={}, after={})",
        before.dof,
        first.dof
    );

    let sk2 = client
        .sketch()
        .create(&CreateSketchArgs {
            plane: "XY".into(),
            ..Default::default()
        })
        .expect("create second sketch");
    let pt = client
        .sketch()
        .add_entity(&AddSketchEntityArgs {
            sketch_index: sk2.sketch_index,
            kind: "point".into(),
            points: Some(vec![Some(vec![1.0, 2.0])]),
            ..Default::default()
        })
        .expect("add point");
    client
        .constrain()
        .add(&AddConstraintArgs {
            sketch_index: sk2.sketch_index,
            kind: "fix".into(),
            entities: Some(vec![pt.entity_id]),
            ..Default::default()
        })
        .expect("fix point");
    let before_full = client
        .sketch()
        .constraint_status(&SketchArgs {
            sketch_index: sk2.sketch_index,
        })
        .expect("constraint_status before full");
    assert_eq!(before_full.dof, 0);
    let full = client
        .sketch()
        .auto_dimension(&SketchArgs {
            sketch_index: sk2.sketch_index,
        })
        .expect("auto_dimension on fully constrained sketch");
    assert_eq!(full.added, 0);
    assert_eq!(full.dof, 0);

    let repeated = client
        .sketch()
        .auto_dimension(&SketchArgs {
            sketch_index: sk2.sketch_index,
        })
        .expect("repeated auto_dimension on fully constrained sketch should succeed");
    assert_eq!(repeated.added, 0);
    assert_eq!(repeated.dof, 0);
}

#[test]
fn schema_queries_and_read_only_gate_diagnostics_work() {
    let (files, _, _) = configured_files(DOCUMENT_PART, Default::default());
    let host = SessionQueryHost::new(files.workspace());
    assert!(host.call(METHOD_FEATURES_LIST, b"{}").is_ok());
    assert!(host.call(METHOD_COMMANDS_LIST, b"{}").is_ok());
    assert!(host.call(METHOD_RIBBON_LIST, b"{}").is_ok());

    let write_err = host
        .call(METHOD_SKETCH_AUTO_DIMENSION, b"{}")
        .expect_err("write method must be rejected by read-only gate")
        .to_string();
    assert!(
        write_err.contains("read-only QueryHost gate") && write_err.contains("write"),
        "expected read-only gate write diagnostic, got: {write_err}"
    );

    let read_err = host
        .call("nonexistent.query", b"{}")
        .expect_err("unknown read method must be rejected")
        .to_string();
    assert!(
        read_err.contains("read-only QueryHost gate") && read_err.contains("read"),
        "expected read-only gate read diagnostic, got: {read_err}"
    );
}
