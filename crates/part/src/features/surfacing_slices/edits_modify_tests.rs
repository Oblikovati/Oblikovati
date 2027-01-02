// SPDX-License-Identifier: GPL-2.0-only
//! Unit tests for `stitch_edit`, `hydrate_trim`, and `hydrate_mesh` (#4304).

use super::{
    edits_modify::{stitch_edit, trim_edit},
    freeform_mesh::MESH_SPEC,
    modify::TRIM_SPEC,
};
use crate::{
    document::PartDocument,
    eval::PartEvaluationService,
    feature::{
        hole::HoleOriginPlane,
        part::PartFeatureDefinition,
        stitch::{StitchDefinition, StitchRecipe},
        surface_trim::{
            SurfaceTrimDefinition, SurfaceTrimRecipe, SurfaceTrimSide,
            SurfaceTrimTool as NativeTrimTool,
        },
        surfacing_feature::{
            MeshFeatureOptions, SurfaceTrimTool, SurfacingFeatureDefinition, SurfacingInputRefs,
            SurfacingMeshKind, SurfacingOperation,
        },
    },
    features::wire_helpers::decode_hex_bytes,
    identity::{DocumentGuid, SemanticReferenceName},
    kernel::body_queries::hex_key,
    surfacing::{
        mesh::TriangleMesh, primary_surfaces::primitive_plane, trim_extend::TrimKeepRegion,
    },
};
use oblikovati_api::{json::JsonValue, wire::EditFeatureArgs};
use oblikovati_command_core::PanelValue;
use oblikovati_foundation::DocumentId;
use serde_json::json;

fn body_key(feature: u64) -> Vec<u8> {
    let doc: DocumentGuid = "11111111-2222-3333-4444-555555555555".parse().unwrap();
    SemanticReferenceName::new(doc, feature, 4, "thicken-offset", "body", &[1])
        .unwrap()
        .encode()
        .unwrap()
}

fn sample_stitch_def() -> PartFeatureDefinition {
    let recipe = StitchRecipe {
        version: 1,
        surfaces: vec![body_key(1), body_key(2)],
        maintain_as_surface: true,
        maximum_tolerance_mm: 0.25,
        show_edge_conditions: false,
        show_near_tangent: false,
        options: Default::default(),
    };
    PartFeatureDefinition::Stitch(Box::new(StitchDefinition::from_recipe(recipe).unwrap()))
}

fn edit_req_for(id: u64, args: serde_json::Value) -> EditFeatureArgs {
    EditFeatureArgs {
        id,
        args: JsonValue(Some(args)),
        ..EditFeatureArgs::default()
    }
}

#[test]
fn stitch_edit_allows_args_only_and_updates_maintain_and_surfaces() {
    let (mut doc, mut eval, [_, _, sid], [k1, k2], def) = live_stitch_fixture(1);
    let req = edit_req_for(
        sid.0,
        json!({"maintainAsSurface": false, "surfaces": [hex_key(&k2), hex_key(&k1)]}),
    );
    let updated = stitch_edit(&mut doc, &mut eval, &def, &req).unwrap();
    let PartFeatureDefinition::Stitch(s) = updated else {
        panic!("expected Stitch");
    };
    assert!(!s.maintain_as_surface());
    assert!((s.maximum_tolerance_mm() - 0.25).abs() < 1e-9);
    assert_eq!(s.surfaces(), &[k2, k1]);
}

#[test]
fn stitch_edit_rejects_non_boolean_maintain_as_surface_quoting_value() {
    let mut doc = PartDocument::new(DocumentId::new(2).unwrap(), "StitchBadBool");
    let mut eval = PartEvaluationService::new();
    let req = EditFeatureArgs {
        id: 10,
        scalars: None,
        args: JsonValue(Some(json!({ "maintainAsSurface": "not-a-bool" }))),
        ..EditFeatureArgs::default()
    };
    let err = stitch_edit(&mut doc, &mut eval, &sample_stitch_def(), &req)
        .unwrap_err()
        .to_string();
    assert!(
        err.contains("not-a-bool") && err.contains("boolean"),
        "{err}"
    );
}

#[test]
fn hydrate_trim_preserves_keep_outside() {
    let doc = PartDocument::new(DocumentId::new(3).unwrap(), "TrimHydrate");
    let op = SurfacingOperation::TrimSurface {
        base_surface: primitive_plane([0.0; 3], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0], 4.0, 4.0)
            .unwrap(),
        base_body: None,
        tool: SurfaceTrimTool::UvLoop {
            uv_loop: vec![[0.2, 0.2], [0.8, 0.2], [0.8, 0.8], [0.2, 0.8]],
        },
        keep: TrimKeepRegion::KeepOutside,
        regions: Default::default(),
    };
    let def =
        PartFeatureDefinition::Surfacing(Box::new(SurfacingFeatureDefinition::new(op).unwrap()));
    let values = (TRIM_SPEC.hydrate_edit)(&def, &doc);
    assert_eq!(
        values.get("trimMode"),
        Some(&PanelValue::Choice("KeepOutside".into()))
    );
}

fn sample_tetra_mesh() -> TriangleMesh {
    TriangleMesh::new(
        vec![[0.0; 3], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]],
        vec![[0, 2, 1], [0, 1, 3], [1, 2, 3], [2, 0, 3]],
    )
    .unwrap()
}

#[test]
fn hydrate_mesh_preserves_solid_true() {
    let doc = PartDocument::new(DocumentId::new(4).unwrap(), "MeshHydrate");
    let op = SurfacingOperation::MeshSurface {
        kind: SurfacingMeshKind::NurbsToMesh,
        mesh: sample_tetra_mesh(),
        iterations: 0,
        factor: 0.0,
        inputs: Default::default(),
    };
    let opts = Some(MeshFeatureOptions {
        solid: true,
        target_spans: None,
    });
    let def = PartFeatureDefinition::Surfacing(Box::new(
        SurfacingFeatureDefinition::new_with_mesh_options(op, SurfacingInputRefs::default(), opts)
            .unwrap(),
    ));
    let values = (MESH_SPEC.hydrate_edit)(&def, &doc);
    assert_eq!(values.get("solid"), Some(&PanelValue::Toggle(true)));
}

#[test]
fn stitch_edit_honors_args_tolerance_and_rejects_empty_or_unknown_keys() {
    let (mut doc, mut eval) = (
        PartDocument::new(DocumentId::new(5).unwrap(), "StitchTol"),
        PartEvaluationService::new(),
    );
    let def = sample_stitch_def();
    let req = edit_req_for(10, json!({"tolerance": "0.5 mm"}));
    let PartFeatureDefinition::Stitch(s) = stitch_edit(&mut doc, &mut eval, &def, &req).unwrap()
    else {
        panic!("expected Stitch");
    };
    assert!((s.maximum_tolerance_mm() - 0.5).abs() < 1e-9);
    let empty_err =
        stitch_edit(&mut doc, &mut eval, &def, &edit_req_for(10, json!({}))).unwrap_err();
    assert!(empty_err.to_string().contains("{}"), "{empty_err}");
    let bad = edit_req_for(10, json!({"bogusKey": 1}));
    let bad_err = stitch_edit(&mut doc, &mut eval, &def, &bad).unwrap_err();
    assert!(bad_err.to_string().contains("bogusKey"), "{bad_err}");
}

#[test]
fn native_surface_trim_edit_honors_args_trim_mode() {
    let mut doc = PartDocument::new(DocumentId::new(6).unwrap(), "NativeTrim");
    let mut eval = PartEvaluationService::new();
    let recipe = SurfaceTrimRecipe {
        version: 1,
        tool: NativeTrimTool::OriginPlane(HoleOriginPlane::Xy),
        target_body: body_key(1),
        remove_side: SurfaceTrimSide::Positive,
    };
    let def = PartFeatureDefinition::SurfaceTrim(Box::new(
        SurfaceTrimDefinition::from_recipe(recipe).unwrap(),
    ));
    let req = edit_req_for(10, json!({"trimMode": "KeepOutside"}));
    let updated = trim_edit(&mut doc, &mut eval, &def, &req).unwrap();
    let PartFeatureDefinition::SurfaceTrim(t) = updated else {
        panic!("expected SurfaceTrim");
    };
    assert_eq!(t.recipe().remove_side, SurfaceTrimSide::Negative);
}

#[test]
fn decode_hex_bytes_rejects_empty_odd_and_multibyte_utf8() {
    assert_eq!(decode_hex_bytes("k", "0aFF").unwrap(), vec![0x0a, 0xff]);
    for bad in ["", "   ", "abc", "aéb"] {
        let err = decode_hex_bytes("k", bad).unwrap_err().to_string();
        assert!(err.contains(bad.trim()), "expected {bad:?} in {err}");
    }
}

#[test]
fn parse_tolerance_mm_supports_compact_units_expressions_and_quotes_errors() {
    use crate::features::wire_ext::parse_tolerance_mm as parse;
    let mut doc = PartDocument::new(DocumentId::new(15).unwrap(), "TolExpr");
    doc.add_user_parameter("tol", "0.4 mm").unwrap();
    assert!((parse(&doc, Some("0.5 mm")).unwrap() - 0.5).abs() < 1e-9);
    assert!((parse(&doc, Some("0.5mm")).unwrap() - 0.5).abs() < 1e-9);
    assert!((parse(&doc, Some("2 cm")).unwrap() - 20.0).abs() < 1e-9);
    assert!((parse(&doc, Some("tol * 2")).unwrap() - 0.8).abs() < 1e-9);
    for bad in ["bogus mm", "-0.5 mm", "0.5 px"] {
        let err = parse(&doc, Some(bad)).unwrap_err().to_string();
        assert!(err.contains(bad), "expected {bad:?} in {err}");
    }
}

fn sample_native_trim() -> PartFeatureDefinition {
    let recipe = SurfaceTrimRecipe {
        version: 1,
        tool: NativeTrimTool::OriginPlane(HoleOriginPlane::Xy),
        target_body: body_key(1),
        remove_side: SurfaceTrimSide::Positive,
    };
    PartFeatureDefinition::SurfaceTrim(Box::new(
        SurfaceTrimDefinition::from_recipe(recipe).unwrap(),
    ))
}

#[test]
fn trim_edit_rejects_non_string_trim_mode_quoting_value() {
    let mut doc = PartDocument::new(DocumentId::new(7).unwrap(), "TrimNonString");
    let mut eval = PartEvaluationService::new();
    let bad_mode = edit_req_for(10, json!({"trimMode": 42}));
    let err = trim_edit(&mut doc, &mut eval, &sample_native_trim(), &bad_mode)
        .unwrap_err()
        .to_string();
    assert!(err.contains("42"), "{err}");
    let bad_surf = edit_req_for(10, json!({"surfaces": 99}));
    let s_err = stitch_edit(&mut doc, &mut eval, &sample_stitch_def(), &bad_surf)
        .unwrap_err()
        .to_string();
    assert!(s_err.contains("99"), "{s_err}");
}

fn add_plane(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    sz: &str,
) -> crate::feature::FeatureId {
    use crate::features::wire_surfacing_subd::wire_add_freeform_plane;
    let args = json!({"sizeX": sz, "sizeY": sz});
    let (n, d) = wire_add_freeform_plane(doc, eval, &args).unwrap();
    doc.append_feature(&n, d).unwrap()
}

#[test]
fn stitch_edit_accepts_body_id_selector_picks() {
    let mut doc = PartDocument::new(DocumentId::new(8).unwrap(), "StitchBodySel");
    let mut eval = PartEvaluationService::new();
    let [p1, p2, p3] = ["4 cm", "4 cm", "6 cm"].map(|size| add_plane(&mut doc, &mut eval, size));
    let before = eval.evaluate(&mut doc).unwrap();
    let [k1, k2, k3] = [p1, p2, p3].map(|id| before.body_reference_key(id).unwrap());
    let def = stitch_def_from_keys(vec![k1.clone(), k2]);
    let sid = doc.append_feature("Stitch 1", def.clone()).unwrap();
    let req = edit_req_for(
        sid.0,
        json!({"surfaces": [format!("body:{}", p1.0), format!("body:{}", p3.0)]}),
    );
    let updated = stitch_edit(&mut doc, &mut eval, &def, &req).unwrap();
    let PartFeatureDefinition::Stitch(s) = updated else {
        panic!("expected Stitch");
    };
    assert_eq!(s.surfaces(), &[k1, k3]);
}

fn edit_req_with_scalar(args: serde_json::Value, val: &str) -> EditFeatureArgs {
    let mut req = edit_req_for(10, args);
    req.scalars = Some(vec![oblikovati_api::wire::ScalarEdit {
        index: 0,
        value: val.into(),
    }]);
    req
}

#[test]
fn trim_edit_processes_target_with_scalars() {
    let id = DocumentId::new(9).unwrap();
    let mut doc = PartDocument::new(id, "TrimTarget");
    let mut eval = PartEvaluationService::new();
    let p1 = add_plane(&mut doc, &mut eval, "4 cm");
    let req = edit_req_with_scalar(json!({"target": [format!("body:{}", p1.0)]}), "1");
    let updated = trim_edit(&mut doc, &mut eval, &sample_native_trim(), &req).unwrap();
    let PartFeatureDefinition::SurfaceTrim(t) = updated else {
        panic!("expected SurfaceTrim");
    };
    let evaluated = eval.evaluate(&mut doc).unwrap();
    assert_eq!(t.recipe().remove_side, SurfaceTrimSide::Negative);
    assert_eq!(
        t.recipe().target_body,
        evaluated.body_reference_key(p1).unwrap()
    );
}

#[test]
fn trim_edit_rejects_unknown_args_even_with_scalars() {
    use oblikovati_api::wire::ScalarEdit;
    let mut doc = PartDocument::new(DocumentId::new(10).unwrap(), "TrimBadArgs");
    let mut eval = PartEvaluationService::new();
    let mut bad = edit_req_for(10, json!({"unknownKey": 1}));
    bad.scalars = Some(vec![ScalarEdit {
        index: 0,
        value: "1".into(),
    }]);
    let err = trim_edit(&mut doc, &mut eval, &sample_native_trim(), &bad)
        .unwrap_err()
        .to_string();
    assert!(err.contains("unknownKey"), "{err}");
}

#[test]
fn hydrate_stitch_emits_body_id_tokens() {
    use super::stitch_panels::STITCH_SPEC;
    let doc = PartDocument::new(DocumentId::new(11).unwrap(), "StitchHydrate");
    let def = sample_stitch_def();
    let values = (STITCH_SPEC.hydrate_edit)(&def, &doc);
    assert_eq!(
        values.get("surfaces"),
        Some(&PanelValue::Selection(vec![
            "body:1".into(),
            "body:2".into()
        ]))
    );
}

type StitchFixture = (
    PartDocument,
    PartEvaluationService,
    [crate::feature::FeatureId; 3],
    [Vec<u8>; 2],
    PartFeatureDefinition,
);

fn live_stitch_fixture(doc_id: u64) -> StitchFixture {
    let mut doc = PartDocument::new(DocumentId::new(doc_id).unwrap(), "StitchLive");
    let mut eval = PartEvaluationService::new();
    let p1 = add_plane(&mut doc, &mut eval, "4 cm");
    let p2 = add_plane(&mut doc, &mut eval, "4 cm");
    let ev = eval.evaluate(&mut doc).unwrap();
    let k1 = ev.body_reference_key(p1).unwrap();
    let k2 = ev.body_reference_key(p2).unwrap();
    let def = stitch_def_from_keys(vec![k1.clone(), k2.clone()]);
    let sid = doc.append_feature("Stitch 1", def.clone()).unwrap();
    (doc, eval, [p1, p2, sid], [k1, k2], def)
}

#[test]
fn stitch_edit_resolves_retired_input_body_ids_on_live_stitch() {
    let (mut doc, mut eval, [p1, p2, sid], [k1, k2], def) = live_stitch_fixture(12);
    assert!(
        eval.evaluate(&mut doc)
            .unwrap()
            .body_reference_key(p1)
            .is_err()
    );
    let req = edit_req_for(
        sid.0,
        json!({"surfaces": [format!("body:{}", p1.0), format!("body:{}", p2.0)], "tolerance": "0.5 mm"}),
    );
    let updated = stitch_edit(&mut doc, &mut eval, &def, &req).unwrap();
    doc.replace_feature(sid, updated.clone()).unwrap();
    let PartFeatureDefinition::Stitch(s) = updated else {
        panic!("expected Stitch");
    };
    assert_eq!(s.surfaces(), &[k1, k2]);
    assert!((s.maximum_tolerance_mm() - 0.5).abs() < 1e-9);
}

#[test]
fn stitch_edit_rejects_self_pick_selector() {
    let (mut doc, mut eval, [p1, _, sid], _, def) = live_stitch_fixture(13);
    let _ = eval.evaluate(&mut doc).unwrap();
    let req = edit_req_for(
        sid.0,
        json!({"surfaces": [format!("body:{}", p1.0), format!("body:{}", sid.0)]}),
    );
    let err = stitch_edit(&mut doc, &mut eval, &def, &req)
        .unwrap_err()
        .to_string();
    assert!(err.contains("non-self"), "{err}");
}

fn multi_output_key(feature: u64, slot: u64) -> Vec<u8> {
    let doc: DocumentGuid = "11111111-2222-3333-4444-555555555555".parse().unwrap();
    SemanticReferenceName::new(doc, feature, 4, "thicken-offset", "body", &[slot])
        .unwrap()
        .encode()
        .unwrap()
}

fn stitch_def_from_keys(surfaces: Vec<Vec<u8>>) -> PartFeatureDefinition {
    let recipe = StitchRecipe {
        version: 1,
        surfaces,
        maintain_as_surface: true,
        maximum_tolerance_mm: 0.25,
        show_edge_conditions: false,
        show_near_tangent: false,
        options: Default::default(),
    };
    PartFeatureDefinition::Stitch(Box::new(StitchDefinition::from_recipe(recipe).unwrap()))
}

#[test]
fn hydrate_and_edit_stitch_preserves_multi_output_producer_surfaces() {
    use super::stitch_panels::STITCH_SPEC;
    let (mut doc, mut eval, [_, _, sid], _, _) = live_stitch_fixture(14);
    let (ka, kb) = (multi_output_key(5, 1), multi_output_key(5, 2));
    let def = stitch_def_from_keys(vec![ka.clone(), kb.clone()]);
    let vals = (STITCH_SPEC.hydrate_edit)(&def, &doc);
    let expected = PanelValue::Selection(vec![hex_key(&ka), hex_key(&kb)]);
    assert_eq!(vals.get("surfaces"), Some(&expected));
    let ambig = edit_req_for(sid.0, json!({"surfaces": ["body:5", "body:5"]}));
    assert!(stitch_edit(&mut doc, &mut eval, &def, &ambig).is_err());
}

#[test]
fn stitch_create_accepts_body_id_picks_and_edit_rejects_downstream() {
    use crate::features::wire_ext::wire_add_stitch;
    let (mut doc, mut eval, [p1, p2, sid], _, def) = live_stitch_fixture(16);
    let downstream = add_plane(&mut doc, &mut eval, "4 cm");
    let bad = edit_req_for(
        sid.0,
        json!({"surfaces": [format!("body:{}", p1.0), format!("body:{}", downstream.0)]}),
    );
    assert!(stitch_edit(&mut doc, &mut eval, &def, &bad).is_err());
    let mut doc2 = PartDocument::new(DocumentId::new(17).unwrap(), "StitchCreateSel");
    let (a, b) = (
        add_plane(&mut doc2, &mut eval, "4 cm"),
        add_plane(&mut doc2, &mut eval, "4 cm"),
    );
    let v = json!({"surfaces": [format!("body:{}", a.0), format!("body:{}", b.0)], "tolerance": "0.5mm"});
    let (_, created) = wire_add_stitch(&mut doc2, &mut eval, &v).unwrap();
    let PartFeatureDefinition::Stitch(s) = created else {
        panic!("expected Stitch");
    };
    assert!((s.maximum_tolerance_mm() - 0.5).abs() < 1e-9);
    let _ = p2;
}
