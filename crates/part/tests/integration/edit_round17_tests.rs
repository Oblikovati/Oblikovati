// SPDX-License-Identifier: GPL-2.0-only
//! Integration tests for Round 17 & Round 18 edit and wire_add fixes (Hole, Mirror, DirectEdit, Loft).

use super::support::{part_doc, rect_sketch, xy_at_z};
use base64::{Engine, engine::general_purpose::STANDARD};
use oblikovati_api::{
    json::JsonValue,
    wire::{
        AddFeatureArgs, EditFeatureArgs, METHOD_FEATURES_ADD, METHOD_FEATURES_EDIT, ScalarEdit,
    },
};
use oblikovati_command_core::PanelValue;
use oblikovati_part::{
    PartDocument, PartEvaluationService, PartFeatureSlice,
    legacy::{
        feature::{
            FeatureId,
            direct_edit::{
                DirectEditDefinition, DirectEditOperation, DirectEditOperationKind,
                DirectEditSelectionFilter,
            },
            hole::{HoleExtent, HoleTerminationSurface},
            mirror::{
                MirrorDefinition, MirrorMode, MirrorOriginPlane, MirrorPlaneRef, MirrorRecipe,
            },
            part::PartFeatureDefinition,
            sketch_loft::{
                SketchLoftDefinition, SketchLoftOutput, SketchLoftRecipe, SketchLoftSection,
            },
        },
        kernel::body_queries::hex_key,
    },
};
use oblikovati_sketch::{Sketch2D, SketchEntityId, SketchPlane};
use serde_json::{Value, json};
use std::collections::BTreeMap;

fn dispatch_add(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    kind: &str,
    args: Value,
) -> Result<String, oblikovati_foundation::DomainError> {
    let req = AddFeatureArgs {
        kind: kind.into(),
        args: JsonValue(Some(args)),
    };
    let raw = serde_json::to_string(&req).unwrap();
    PartFeatureSlice::dispatch_wire(doc, eval, METHOD_FEATURES_ADD, &raw)
}

fn dispatch_edit(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    id: FeatureId,
    scalars: Option<Vec<ScalarEdit>>,
    args: Option<Value>,
) -> Result<String, oblikovati_foundation::DomainError> {
    let req = EditFeatureArgs {
        id: id.0,
        scalars,
        args: JsonValue(args),
        ..EditFeatureArgs::default()
    };
    let payload = serde_json::to_string(&req).unwrap();
    PartFeatureSlice::dispatch_wire(doc, eval, METHOD_FEATURES_EDIT, &payload)
}

fn sc(index: i64, value: &str) -> ScalarEdit {
    let owned = value.to_owned();
    ScalarEdit {
        index,
        value: owned,
    }
}

fn box_with_plane() -> (PartDocument, PartEvaluationService, FeatureId, FeatureId) {
    let mut doc = part_doc(970, "R17Box");
    let eval = PartEvaluationService::new();
    let (sketch, sel) = rect_sketch(0.0, 0.0, 4.0, 4.0);
    let sk = doc.add_sketch("S1", xy_at_z(0.0), sketch).unwrap();
    let def = PartFeatureDefinition::extrude_new_body(sk, sel, 4.0, 0.0).unwrap();
    let base_id = doc.append_feature("Base", def).unwrap();
    let plane =
        SketchPlane::from_origin_normal([6.0, 0.0, 0.0], [1.0, 0.0, 0.0], Default::default())
            .unwrap();
    let wp_id = doc
        .append_feature("OffsetX6", PartFeatureDefinition::work_plane_fixed(plane))
        .unwrap();
    (doc, eval, base_id, wp_id)
}

fn box_top_bottom_faces(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    base_id: FeatureId,
) -> (Vec<u8>, Vec<u8>, Vec<u8>) {
    let ev = eval.evaluate(doc).unwrap();
    let body_key = ev.body_reference_key(base_id).unwrap();
    let top = ev
        .pick_face([2.0, 2.0, 10.0], [0.0, 0.0, -1.0])
        .unwrap()
        .unwrap()
        .face_key;
    let bot = ev
        .pick_face([2.0, 2.0, -10.0], [0.0, 0.0, 1.0])
        .unwrap()
        .unwrap()
        .face_key;
    (body_key, top, bot)
}

fn circle_sketch(base: u64, radius: f64) -> Sketch2D {
    let raw = json!({
        "version": 5,
        "points": [{"id": base + 1, "position": [0.0, 0.0]}],
        "lines": [],
        "circles": [{"id": base + 2, "center": base + 1, "radius": radius}],
        "arcs": [], "constraints": [],
        "entity_order": [base + 1, base + 2],
        "construction_curves": [], "centerlines": [], "dimension_placements": []
    });
    let recipe = serde_json::from_value(raw).unwrap();
    Sketch2D::from_recipe(&recipe).unwrap()
}

fn hydrated_values(doc: &PartDocument, id: FeatureId) -> BTreeMap<String, PanelValue> {
    let fid = oblikovati_foundation::FeatureId::new(id.0).unwrap();
    let tool = PartFeatureSlice::edit_tool(doc, fid).unwrap();
    let values = tool.commit_values().clone();
    assert!(!values.is_empty());
    values
}

fn append_solid_mirror(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    base_id: FeatureId,
    plane_ref: MirrorPlaneRef,
) -> FeatureId {
    let body = eval
        .evaluate(doc)
        .unwrap()
        .body_reference_key(base_id)
        .unwrap();
    let mut recipe = MirrorRecipe::v1_features(Vec::new(), [0.0; 3], [1.0, 0.0, 0.0]);
    recipe.version = 2;
    recipe.mode = MirrorMode::Solid;
    recipe.target_body = Some(body);
    recipe.plane_ref = Some(plane_ref);
    let def = PartFeatureDefinition::Mirror(Box::new(MirrorDefinition::new(recipe).unwrap()));
    doc.append_feature("MirOrigin", def).unwrap()
}

fn append_move_direct_edit(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    base_id: FeatureId,
) -> FeatureId {
    let body = eval
        .evaluate(doc)
        .unwrap()
        .body_reference_key(base_id)
        .unwrap();
    let op = DirectEditOperation {
        name: "Move1".into(),
        kind: DirectEditOperationKind::Move {
            filter: DirectEditSelectionFilter::Solids,
            faces: Vec::new(),
            translation: [1.0, 0.0, 0.0],
        },
    };
    let def = DirectEditDefinition::new(body, vec![op]).unwrap();
    let wrapped = PartFeatureDefinition::DirectEdit(Box::new(def));
    doc.append_feature("Direct1", wrapped).unwrap()
}

fn add_circle_section(
    doc: &mut PartDocument,
    name: &str,
    z: f64,
    base: u64,
    radius: f64,
) -> SketchLoftSection {
    let sk = doc
        .add_sketch(name, xy_at_z(z), circle_sketch(base, radius))
        .unwrap();
    SketchLoftSection {
        sketch: sk,
        circle: SketchEntityId(base + 2),
    }
}

fn build_circle_loft_doc() -> (PartDocument, PartEvaluationService, FeatureId) {
    let mut doc = part_doc(971, "R17Loft");
    let eval = PartEvaluationService::new();
    let s1 = add_circle_section(&mut doc, "S1", 0.0, 10, 2.0);
    let s2 = add_circle_section(&mut doc, "S2", 4.0, 20, 1.0);
    let recipe = SketchLoftRecipe {
        sections: [s1, s2],
        output: SketchLoftOutput::Solid,
        center_line: None,
        placed: None,
        takeoff: None,
    };
    let def = SketchLoftDefinition::from_recipe(recipe).unwrap();
    let loft_id = doc
        .append_feature("Loft1", PartFeatureDefinition::SketchLoft(Box::new(def)))
        .unwrap();
    (doc, eval, loft_id)
}

#[test]
fn hole_wire_add_and_to_surface_face_roundtrip() {
    let (mut doc, mut eval, base_id, _) = box_with_plane();
    let (body_key, top, bot) = box_top_bottom_faces(&mut doc, &mut eval, base_id);
    let bot_hex = hex_key(&bot);
    let add = json!({
        "bodyKey": STANDARD.encode(&body_key), "faceKey": STANDARD.encode(&top),
        "diameter": 0.6, "termination": "ToSurface",
        "termination_surface": format!("face:{bot_hex}")
    });
    dispatch_add(&mut doc, &mut eval, "hole", add).unwrap();
    let hole_id = doc.features().features().last().unwrap().id();
    let vals = hydrated_values(&doc, hole_id);
    let expected = Some(&PanelValue::Selection(vec![format!("face:{bot_hex}")]));
    assert_eq!(vals.get("termination_surface"), expected);
    let edit_args = json!({
        "termination": "ToSurface",
        "termination_surface": [format!("face:{bot_hex}")]
    });
    let sc0 = Some(vec![sc(0, "0.8")]);
    dispatch_edit(&mut doc, &mut eval, hole_id, sc0, Some(edit_args)).unwrap();
    eval.evaluate(&mut doc).unwrap();
}

fn add_through_all_hole(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    base_id: FeatureId,
) -> FeatureId {
    let (body_key, top, _) = box_top_bottom_faces(doc, eval, base_id);
    let add = json!({
        "bodyKey": STANDARD.encode(&body_key), "faceKey": STANDARD.encode(&top),
        "diameter": 0.6, "termination": "ThroughAll"
    });
    dispatch_add(doc, eval, "hole", add).unwrap();
    doc.features().features().last().unwrap().id()
}

#[test]
fn hole_to_surface_rejects_empty_and_unknown_face_selectors() {
    let (mut doc, mut eval, base_id, _) = box_with_plane();
    let hole_id = add_through_all_hole(&mut doc, &mut eval, base_id);
    let bad_cases = [
        json!({ "termination": "ToSurface" }),
        json!({ "termination": "ToSurface", "termination_surface": "" }),
        json!({ "termination": "ToSurface", "termination_surface": [] }),
        json!({ "termination": "ToSurface", "termination_surface": "face:deadbeef" }),
    ];
    for bad in bad_cases {
        let sc0 = Some(vec![sc(0, "0.6")]);
        assert!(dispatch_edit(&mut doc, &mut eval, hole_id, sc0, Some(bad)).is_err());
    }
}

#[test]
fn hole_to_surface_accepts_body_face_pick() {
    let (mut doc, mut eval, base_id, _) = box_with_plane();
    let hole_id = add_through_all_hole(&mut doc, &mut eval, base_id);
    let pick = json!({ "termination": "ToSurface", "termination_surface": ["body/0/face/0"] });
    let sc0 = Some(vec![sc(0, "0.6")]);
    dispatch_edit(&mut doc, &mut eval, hole_id, sc0, Some(pick)).unwrap();
    let PartFeatureDefinition::Hole(h) = doc.features().get(hole_id).unwrap().definition() else {
        panic!("expected Hole");
    };
    assert!(matches!(
        h.recipe().extent,
        HoleExtent::ToSurface(HoleTerminationSurface::Face(_))
    ));
}

#[test]
fn hole_wire_add_accepts_panel_placement_selector() {
    let (mut doc, mut eval, _, _) = box_with_plane();
    let add = json!({
        "placement": ["body/0/face/0"],
        "diameter": "6 mm",
        "termination": "ThroughAll"
    });
    dispatch_add(&mut doc, &mut eval, "hole", add).unwrap();
    let hole_id = doc.features().features().last().unwrap().id();
    let PartFeatureDefinition::Hole(_) = doc.features().get(hole_id).unwrap().definition() else {
        panic!("expected Hole");
    };
    eval.evaluate(&mut doc).unwrap();
}

#[test]
fn mirror_custom_plane_roundtrip_and_features_panel_create() {
    let (mut doc, mut eval, base_id, _) = box_with_plane();
    let add = json!({
        "mode": "Solid",
        "sources": ["body/0"], "origin": [6.0, 0.0, 0.0], "normal": [1.0, 0.0, 0.0]
    });
    dispatch_add(&mut doc, &mut eval, "mirror", add).unwrap();
    let mir_id = doc.features().features().last().unwrap().id();
    let vals = hydrated_values(&doc, mir_id);
    let Some(PanelValue::Selection(planes)) = vals.get("mirror_plane") else {
        panic!("expected mirror_plane selection");
    };
    assert_eq!(planes, &["custom:6,0,0:1,0,0"]);
    let rt = json!({ "sources": ["body/0"], "mirror_plane": planes, "mode": "Solid" });
    dispatch_edit(&mut doc, &mut eval, mir_id, None, Some(rt)).unwrap();
    let feat_add = json!({
        "mode": "Features", "operation": "NewSolid",
        "sources": [format!("feature:{}", base_id.0)], "mirror_plane": "origin/plane/yz"
    });
    dispatch_add(&mut doc, &mut eval, "mirror", feat_add).unwrap();
}

#[test]
fn mirror_offset_updates_origin_plane_evaluation() {
    let (mut doc, mut eval, base_id, _) = box_with_plane();
    let origin_ref = MirrorPlaneRef::Origin(MirrorOriginPlane::Yz);
    let mir_id = append_solid_mirror(&mut doc, &mut eval, base_id, origin_ref);
    dispatch_edit(&mut doc, &mut eval, mir_id, Some(vec![sc(0, "5.0")]), None).unwrap();
    let PartFeatureDefinition::Mirror(m) = doc.features().get(mir_id).unwrap().definition() else {
        panic!("expected Mirror");
    };
    let expected = MirrorPlaneRef::Custom {
        origin: [5.0, 0.0, 0.0],
        normal: [1.0, 0.0, 0.0],
    };
    assert_eq!(m.recipe().plane_ref, Some(expected));
    eval.evaluate(&mut doc).unwrap();
}

#[test]
fn mirror_offset_rejects_work_plane_lineage_break() {
    let (mut doc, mut eval, base_id, wp_id) = box_with_plane();
    let wp_ref = MirrorPlaneRef::WorkPlane(wp_id);
    let wp_mir = append_solid_mirror(&mut doc, &mut eval, base_id, wp_ref);
    let wp_err = dispatch_edit(&mut doc, &mut eval, wp_mir, Some(vec![sc(0, "2.0")]), None);
    assert!(wp_err.is_err(), "offset edit on WorkPlane must be rejected");
}

#[test]
fn direct_edit_rejects_invalid_scale_and_honors_body_edit() {
    let (mut doc, mut eval, base_id, _) = box_with_plane();
    let de_id = append_move_direct_edit(&mut doc, &mut eval, base_id);
    for bad in ["0.0", "-1.0", "NaN"] {
        let sc0 = Some(vec![sc(0, bad)]);
        let args = Some(json!({ "mode": "Scale" }));
        assert!(dispatch_edit(&mut doc, &mut eval, de_id, sc0, args).is_err());
    }
    let vals = hydrated_values(&doc, de_id);
    let expected_body = Some(&PanelValue::Selection(vec![format!("body:{}", base_id.0)]));
    assert_eq!(vals.get("body"), expected_body);
    let body_patch = Some(json!({ "body": "body/0" }));
    dispatch_edit(&mut doc, &mut eval, de_id, None, body_patch).unwrap();
}

#[test]
fn direct_edit_wire_add_evaluates_scale_expression() {
    let (mut doc, mut eval, _, _) = box_with_plane();
    let scale_add = json!({ "body": ["body/0"], "mode": "Scale", "value": "2 * 0.75" });
    dispatch_add(&mut doc, &mut eval, "directEdit", scale_add).unwrap();
    let added = doc.features().features().last().unwrap();
    let PartFeatureDefinition::DirectEdit(d) = added.definition() else {
        panic!("expected DirectEdit");
    };
    assert!(matches!(
        d.operations()[0].kind,
        DirectEditOperationKind::Scale { uniform, .. } if (uniform - 1.5).abs() < 1e-9
    ));
}

#[test]
fn loft_direct_wire_output_surface_preserves_scalar_0() {
    let (mut doc, mut eval, loft_id) = build_circle_loft_doc();
    let sc0 = Some(vec![sc(0, "2.5")]);
    let args = Some(json!({ "output": "Surface" }));
    dispatch_edit(&mut doc, &mut eval, loft_id, sc0, args).unwrap();
    let PartFeatureDefinition::SketchLoft(l) = doc.features().get(loft_id).unwrap().definition()
    else {
        panic!("expected SketchLoft");
    };
    assert_eq!(l.recipe().output, SketchLoftOutput::Surface);
    assert!((l.recipe().takeoff.unwrap().weight - 2.5).abs() < 1e-9);
}
