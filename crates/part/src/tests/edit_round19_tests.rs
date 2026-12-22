// SPDX-License-Identifier: GPL-2.0-only
//! Integration tests for Round 19 fixes (Hole, Mirror, DirectEdit, Loft).

use super::edit_support::{part_doc, rect_sketch, xy_at_z};
use crate::{
    PartDocument, PartEvaluationService, PartFeatureKind, PartFeatureSlice,
    feature::{
        FeatureId,
        direct_edit::{
            DirectEditDefinition, DirectEditOperation, DirectEditOperationKind,
            DirectEditSelectionFilter,
        },
        hole::HoleSeat,
        mirror::{
            MirrorDefinition, MirrorMode, MirrorOriginPlane, MirrorPlaneRef, MirrorRecipe,
            MirrorSolidOperation,
        },
        part::PartFeatureDefinition,
        sketch_loft::{
            SketchLoftDefinition, SketchLoftOutput, SketchLoftRecipe, SketchLoftSection,
        },
        work_geometry::DatumLength,
    },
};
use oblikovati_api::{
    json::JsonValue,
    wire::{
        AddFeatureArgs, EditFeatureArgs, METHOD_FEATURES_ADD, METHOD_FEATURES_EDIT, ScalarEdit,
    },
};
use oblikovati_command_core::{CommandToken, PanelValue, ToolLaunchMode, ToolStepOutcome};
use oblikovati_sketch::{Sketch2D, SketchEntityId};
use serde_json::{Value, json};
use std::collections::BTreeMap;

fn hex_key(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

fn dispatch_add(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    kind: &str,
    args: Value,
) -> Result<String, String> {
    let req = AddFeatureArgs {
        kind: kind.into(),
        args: JsonValue(Some(args)),
    };
    let payload = serde_json::to_string(&req).unwrap();
    PartFeatureSlice::dispatch_wire(doc, eval, METHOD_FEATURES_ADD, &payload)
        .map_err(|e| e.to_string())
}

fn dispatch_edit(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    id: FeatureId,
    scalars: Option<Vec<ScalarEdit>>,
    args: Option<Value>,
) -> Result<String, String> {
    let req = EditFeatureArgs {
        id: id.0,
        scalars,
        args: JsonValue(args),
        ..EditFeatureArgs::default()
    };
    let payload = serde_json::to_string(&req).unwrap();
    PartFeatureSlice::dispatch_wire(doc, eval, METHOD_FEATURES_EDIT, &payload)
        .map_err(|e| e.to_string())
}

fn hydrated_values(doc: &PartDocument, id: FeatureId) -> BTreeMap<String, PanelValue> {
    let fid = oblikovati_foundation::FeatureId::new(id.0).unwrap();
    PartFeatureSlice::edit_tool(doc, fid)
        .unwrap()
        .commit_values()
        .clone()
}

fn two_box_doc() -> (PartDocument, PartEvaluationService, FeatureId, FeatureId) {
    let mut doc = part_doc(990, "R19TwoBox");
    let eval = PartEvaluationService::new();
    let (sk1_g, sel1) = rect_sketch(0.0, 0.0, 2.0, 2.0);
    let sk1 = doc.add_sketch("S1", xy_at_z(0.0), sk1_g).unwrap();
    let b1 = doc
        .append_feature(
            "B1",
            PartFeatureDefinition::extrude_new_body(sk1, sel1, 2.0, 0.0).unwrap(),
        )
        .unwrap();
    let (sk2_g, sel2) = rect_sketch(4.0, 0.0, 2.0, 2.0);
    let sk2 = doc.add_sketch("S2", xy_at_z(0.0), sk2_g).unwrap();
    let b2 = doc
        .append_feature(
            "B2",
            PartFeatureDefinition::extrude_new_body(sk2, sel2, 2.0, 0.0).unwrap(),
        )
        .unwrap();
    (doc, eval, b1, b2)
}

fn top_bottom_faces(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    fid: FeatureId,
) -> (Vec<u8>, Vec<u8>, Vec<u8>) {
    let ev = eval.evaluate(doc).unwrap();
    let bk = ev.body_reference_key(fid).unwrap();
    let top = ev
        .pick_face([1.0, 1.0, 10.0], [0.0, 0.0, -1.0])
        .unwrap()
        .unwrap()
        .face_key;
    let bot = ev
        .pick_face([1.0, 1.0, -10.0], [0.0, 0.0, 1.0])
        .unwrap()
        .unwrap()
        .face_key;
    (bk, top, bot)
}

fn circle_section(
    doc: &mut PartDocument,
    name: &str,
    z: f64,
    base: u64,
    r: f64,
) -> SketchLoftSection {
    let raw = json!({
        "version": 5, "points": [{"id": base + 1, "position": [0.0, 0.0]}],
        "lines": [], "circles": [{"id": base + 2, "center": base + 1, "radius": r}],
        "arcs": [], "constraints": [], "entity_order": [base + 1, base + 2],
        "construction_curves": [], "centerlines": [], "dimension_placements": []
    });
    let sk2d = Sketch2D::from_recipe(&serde_json::from_value(raw).unwrap()).unwrap();
    let sketch = doc.add_sketch(name, xy_at_z(z), sk2d).unwrap();
    SketchLoftSection {
        sketch,
        circle: SketchEntityId(base + 2),
    }
}

fn solid_loft_doc() -> (PartDocument, PartEvaluationService, FeatureId) {
    let mut doc = part_doc(991, "R19Loft");
    let s1 = circle_section(&mut doc, "S1", 0.0, 10, 2.0);
    let s2 = circle_section(&mut doc, "S2", 4.0, 20, 1.0);
    let recipe = SketchLoftRecipe {
        sections: [s1, s2],
        output: SketchLoftOutput::Solid,
        center_line: None,
        placed: None,
        takeoff: None,
    };
    let def = SketchLoftDefinition::from_recipe(recipe).unwrap();
    let lid = doc
        .append_feature("Loft1", PartFeatureDefinition::SketchLoft(Box::new(def)))
        .unwrap();
    (doc, PartEvaluationService::new(), lid)
}

fn scalar0(val: &str) -> Option<Vec<ScalarEdit>> {
    Some(vec![ScalarEdit {
        index: 0,
        value: val.into(),
    }])
}

fn scalar1(val: &str) -> Option<Vec<ScalarEdit>> {
    Some(vec![ScalarEdit {
        index: 1,
        value: val.into(),
    }])
}

#[test]
fn hole_hydrate_placement_and_arg_only_edit_preserves_parameter() {
    let (mut doc, mut eval, b1, _) = two_box_doc();
    let (_, top, bot) = top_bottom_faces(&mut doc, &mut eval, b1);
    let pid = doc.add_user_parameter("hole_dia", "0.6 cm").unwrap();
    let add = json!({"faceRef": hex_key(&top), "diameter": "hole_dia"});
    dispatch_add(&mut doc, &mut eval, "hole", add).unwrap();
    let hid = doc.features().features().last().unwrap().id();
    let want = PanelValue::Selection(vec![format!("face:{}", hex_key(&top))]);
    assert_eq!(hydrated_values(&doc, hid).get("placement"), Some(&want));
    let args = json!({"placement": format!("face:{}", hex_key(&bot)), "seat": "Counterbore",
        "seat_diameter": "10 mm", "seat_depth": "2 mm"});
    dispatch_edit(&mut doc, &mut eval, hid, None, Some(args)).unwrap();
    let PartFeatureDefinition::Hole(h) = doc.features().get(hid).unwrap().definition() else {
        panic!("expected Hole");
    };
    assert_eq!(h.recipe().diameter, DatumLength::Parameter(pid.raw()));
    assert_eq!(h.recipe().face, bot);
    assert!(matches!(
        h.recipe().options.seat,
        HoleSeat::Counterbore { .. }
    ));
}

#[test]
fn hole_rejects_nan_depth_and_reports_planar_face_for_placement() {
    let (mut doc, mut eval, b1, _) = two_box_doc();
    let (_, top, _) = top_bottom_faces(&mut doc, &mut eval, b1);
    let add = json!({"faceRef": hex_key(&top), "diameter": "6 mm"});
    dispatch_add(&mut doc, &mut eval, "hole", add).unwrap();
    let hid = doc.features().features().last().unwrap().id();
    let args = Some(json!({"termination": "Distance"}));
    let err = dispatch_edit(&mut doc, &mut eval, hid, scalar1("NaN"), args).unwrap_err();
    assert!(err.contains("NaN"), "expected NaN rejection: {err}");
    let p_err = dispatch_add(
        &mut doc,
        &mut eval,
        "hole",
        json!({"faceRef": "bad", "diameter": "6 mm"}),
    )
    .unwrap_err();
    assert!(p_err.contains("faceRef"));
}

fn append_yz_mirror(doc: &mut PartDocument, sources: Vec<FeatureId>) -> FeatureId {
    let mut r = MirrorRecipe::v1_features(sources, [0.0; 3], [1.0, 0.0, 0.0]);
    r.plane_ref = Some(MirrorPlaneRef::Origin(MirrorOriginPlane::Yz));
    let def = MirrorDefinition::new(r).unwrap();
    doc.append_feature("M1", PartFeatureDefinition::Mirror(Box::new(def)))
        .unwrap()
}

fn mirror_recipe(doc: &PartDocument, id: FeatureId) -> MirrorRecipe {
    let PartFeatureDefinition::Mirror(m) = doc.features().get(id).unwrap().definition() else {
        panic!("expected Mirror");
    };
    m.recipe().clone()
}

#[test]
fn mirror_mode_case_insensitive_preserves_bodies_and_clears_solid_fields() {
    let (mut doc, mut eval, b1, b2) = two_box_doc();
    let mid = append_yz_mirror(&mut doc, vec![b1, b2]);
    let to_solid = json!({"mode": "body", "operation": "Join"});
    dispatch_edit(&mut doc, &mut eval, mid, None, Some(to_solid)).unwrap();
    let r1 = mirror_recipe(&doc, mid);
    assert_eq!(
        (r1.mode, r1.additional_target_bodies.len()),
        (MirrorMode::Solid, 1)
    );
    dispatch_edit(
        &mut doc,
        &mut eval,
        mid,
        None,
        Some(json!({"mode": "features"})),
    )
    .unwrap();
    let r2 = mirror_recipe(&doc, mid);
    assert_eq!(r2.solid_operation, MirrorSolidOperation::NewSolid);
    assert!(!r2.remove_original && r2.included_surfaces.is_empty());
    let err = dispatch_edit(
        &mut doc,
        &mut eval,
        mid,
        None,
        Some(json!({"operation": "Join"})),
    )
    .unwrap_err();
    assert!(err.contains("Join"), "expected Join rejection: {err}");
}

#[test]
fn mirror_solid_sources_accepts_hydrated_feature_tags() {
    let (mut doc, mut eval, b1, _) = two_box_doc();
    let mid = append_yz_mirror(&mut doc, vec![b1]);
    let args = json!({"mode": "Solid", "sources": [format!("feature:{}", b1.0)]});
    dispatch_edit(&mut doc, &mut eval, mid, None, Some(args)).unwrap();
    let r = mirror_recipe(&doc, mid);
    assert_eq!(r.mode, MirrorMode::Solid);
    assert!(r.target_body.is_some());
}

#[test]
fn direct_edit_tool_rejects_non_positive_scale_and_invalid_delete_value() {
    let params = part_doc(992, "R19Tool").parameters().clone();
    let mut tool = PartFeatureSlice::new(PartFeatureKind::DirectEdit)
        .start_tool_with_parameters(ToolLaunchMode::Create, params);
    assert!(matches!(
        tool.on_command_token(&CommandToken::Value(0.0)),
        ToolStepOutcome::Rejected { .. }
    ));
    assert!(matches!(
        tool.on_command_token(&CommandToken::Value(-2.0)),
        ToolStepOutcome::Rejected { .. }
    ));
    tool.on_panel_edit("mode", PanelValue::Choice("Delete".into()));
    let bad = tool.on_panel_edit("value", PanelValue::Expression("bad_expr".into()));
    assert!(matches!(bad, ToolStepOutcome::Rejected { .. }));
}

fn direct_edit_move_x(doc: &PartDocument, id: FeatureId) -> f64 {
    let PartFeatureDefinition::DirectEdit(d) = doc.features().get(id).unwrap().definition() else {
        panic!("expected DirectEdit");
    };
    let DirectEditOperationKind::Move { translation, .. } = &d.operations()[0].kind else {
        panic!("expected Move");
    };
    translation[0]
}

#[test]
fn direct_edit_unit_aware_scalars_evaluate_mm_and_expressions() {
    let (mut doc, mut eval, b1, _) = two_box_doc();
    let (bk, _, _) = top_bottom_faces(&mut doc, &mut eval, b1);
    let op = DirectEditOperation {
        name: "Move1".into(),
        kind: DirectEditOperationKind::Move {
            filter: DirectEditSelectionFilter::Solids,
            faces: Vec::new(),
            translation: [1.0, 0.0, 0.0],
        },
    };
    let def = DirectEditDefinition::new(bk, vec![op]).unwrap();
    let did = doc
        .append_feature("DE1", PartFeatureDefinition::DirectEdit(Box::new(def)))
        .unwrap();
    dispatch_edit(&mut doc, &mut eval, did, scalar0("25 mm"), None).unwrap();
    assert!((direct_edit_move_x(&doc, did) - 2.5).abs() < 1e-6);
    dispatch_edit(&mut doc, &mut eval, did, scalar0("2 + 3"), None).unwrap();
    assert!((direct_edit_move_x(&doc, did) - 5.0).abs() < 1e-6);
}

#[test]
fn direct_edit_rejects_delete_scalar_edit() {
    let (mut doc, mut eval, b1, _) = two_box_doc();
    let (bk, top, _) = top_bottom_faces(&mut doc, &mut eval, b1);
    let op = DirectEditOperation {
        name: "Del1".into(),
        kind: DirectEditOperationKind::Delete { faces: vec![top] },
    };
    let def = DirectEditDefinition::new(bk, vec![op]).unwrap();
    let did = doc
        .append_feature("DE2", PartFeatureDefinition::DirectEdit(Box::new(def)))
        .unwrap();
    let err = dispatch_edit(&mut doc, &mut eval, did, scalar0("2"), None).unwrap_err();
    assert!(err.contains("Delete"), "expected Delete rejection: {err}");
}

#[test]
fn loft_rejects_incompatible_dirty_flags_and_nan_scalars() {
    let (mut doc, mut eval, lid) = solid_loft_doc();
    let a1 = Some(json!({"panelEdit": true, "takeoffDirty": true}));
    let err1 = dispatch_edit(&mut doc, &mut eval, lid, scalar0("1.5"), a1).unwrap_err();
    assert!(
        err1.contains("Surface"),
        "expected Solid takeoffDirty error: {err1}"
    );
    let a2 = Some(json!({"panelEdit": true, "placedDirty": true}));
    let err2 = dispatch_edit(&mut doc, &mut eval, lid, scalar1("0.5"), a2).unwrap_err();
    assert!(
        err2.contains("centerline"),
        "expected placedDirty error: {err2}"
    );
    let err3 = dispatch_edit(&mut doc, &mut eval, lid, scalar0("NaN"), None).unwrap_err();
    assert!(err3.contains("NaN"), "expected NaN rejection: {err3}");
}
