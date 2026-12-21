// SPDX-License-Identifier: GPL-2.0-only
//! Integration tests for Round 17 edit and wire_add fixes (Hole, Mirror, DirectEdit, Loft).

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
    legacy::feature::{
        FeatureId,
        direct_edit::{
            DirectEditDefinition, DirectEditOperation, DirectEditOperationKind,
            DirectEditSelectionFilter,
        },
        hole::{HoleExtent, HoleTerminationSurface},
        mirror::{MirrorDefinition, MirrorOriginPlane, MirrorPlaneRef, MirrorRecipe},
        part::PartFeatureDefinition,
        sketch_loft::{
            SketchLoftDefinition, SketchLoftOutput, SketchLoftRecipe, SketchLoftSection,
        },
    },
};
use oblikovati_sketch::{Sketch2D, SketchEntityId, SketchPlane};
use serde_json::{Value, json};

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

fn encode_hex(bytes: &[u8]) -> String {
    const HEX: &[u8; 16] = b"0123456789abcdef";
    let mut out = String::with_capacity(bytes.len() * 2);
    for &b in bytes {
        out.push(HEX[(b >> 4) as usize] as char);
        out.push(HEX[(b & 0x0f) as usize] as char);
    }
    out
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

fn hydrated_values(
    doc: &PartDocument,
    id: FeatureId,
) -> std::collections::BTreeMap<String, PanelValue> {
    let fid = oblikovati_foundation::FeatureId::new(id.0).unwrap();
    let tool = PartFeatureSlice::edit_tool(doc, fid).unwrap();
    tool.commit_values().clone()
}

#[test]
fn hole_wire_add_and_to_surface_face_roundtrip() {
    let (mut doc, mut eval, base_id, _) = box_with_plane();
    let (body_key, top, bot) = box_top_bottom_faces(&mut doc, &mut eval, base_id);
    let top_b64 = STANDARD.encode(&top);
    let bot_hex = encode_hex(&bot);
    let body_b64 = STANDARD.encode(&body_key);
    let add = json!({
        "bodyKey": body_b64, "faceKey": top_b64,
        "diameter": 0.6, "termination": "ToSurface",
        "termination_surface": format!("face:{bot_hex}")
    });
    dispatch_add(&mut doc, &mut eval, "hole", add).unwrap();
    let hole_id = doc.features().features().last().unwrap().id();
    let vals = hydrated_values(&doc, hole_id);
    assert_eq!(
        vals.get("termination_surface"),
        Some(&PanelValue::Selection(vec![format!("face:{bot_hex}")]))
    );
    let edit_args = json!({
        "termination": "ToSurface",
        "termination_surface": [format!("face:{bot_hex}")]
    });
    dispatch_edit(
        &mut doc,
        &mut eval,
        hole_id,
        Some(vec![sc(0, "0.8")]),
        Some(edit_args),
    )
    .unwrap();
    eval.evaluate(&mut doc).unwrap();
}

#[test]
fn hole_to_surface_rejects_empty_selector_and_accepts_body_face_pick() {
    let (mut doc, mut eval, base_id, _) = box_with_plane();
    let (body_key, top, _) = box_top_bottom_faces(&mut doc, &mut eval, base_id);
    let add = json!({
        "bodyKey": STANDARD.encode(&body_key),
        "faceKey": STANDARD.encode(&top), "diameter": 0.6,
        "termination": "ThroughAll"
    });
    dispatch_add(&mut doc, &mut eval, "hole", add).unwrap();
    let hole_id = doc.features().features().last().unwrap().id();
    for bad in [
        json!({ "termination": "ToSurface" }),
        json!({ "termination": "ToSurface", "termination_surface": "" }),
        json!({ "termination": "ToSurface", "termination_surface": [] }),
    ] {
        let err = dispatch_edit(
            &mut doc,
            &mut eval,
            hole_id,
            Some(vec![sc(0, "0.6")]),
            Some(bad),
        );
        assert!(err.is_err(), "empty ToSurface selector must be rejected");
    }
    let pick = json!({ "termination": "ToSurface", "termination_surface": ["body/0/face/0"] });
    dispatch_edit(
        &mut doc,
        &mut eval,
        hole_id,
        Some(vec![sc(0, "0.6")]),
        Some(pick),
    )
    .unwrap();
    let PartFeatureDefinition::Hole(h) = doc.features().get(hole_id).unwrap().definition() else {
        panic!("expected Hole");
    };
    assert!(matches!(
        h.recipe().extent,
        HoleExtent::ToSurface(HoleTerminationSurface::Face(_))
    ));
}

#[test]
fn mirror_custom_plane_roundtrip_and_body_slot_pick() {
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
    let roundtrip = json!({
        "sources": ["body/0"], "mirror_plane": planes, "mode": "Solid"
    });
    dispatch_edit(&mut doc, &mut eval, mir_id, None, Some(roundtrip)).unwrap();
    let feat_add = json!({
        "mode": "Features",
        "sources": [format!("feature:{}", base_id.0)], "mirror_plane": "origin/plane/yz"
    });
    dispatch_add(&mut doc, &mut eval, "mirror", feat_add).unwrap();
}

#[test]
fn mirror_offset_updates_origin_plane_evaluation() {
    let (mut doc, mut eval, base_id, _) = box_with_plane();
    let body = eval
        .evaluate(&mut doc)
        .unwrap()
        .body_reference_key(base_id)
        .unwrap();
    let mut recipe = MirrorRecipe::v1_features(Vec::new(), [0.0; 3], [1.0, 0.0, 0.0]);
    recipe.version = 2;
    recipe.mode = oblikovati_part::legacy::feature::mirror::MirrorMode::Solid;
    recipe.target_body = Some(body);
    recipe.plane_ref = Some(MirrorPlaneRef::Origin(MirrorOriginPlane::Yz));
    let mir_id = doc
        .append_feature(
            "MirOrigin",
            PartFeatureDefinition::Mirror(Box::new(MirrorDefinition::new(recipe).unwrap())),
        )
        .unwrap();
    dispatch_edit(&mut doc, &mut eval, mir_id, Some(vec![sc(0, "5.0")]), None).unwrap();
    let PartFeatureDefinition::Mirror(m) = doc.features().get(mir_id).unwrap().definition() else {
        panic!("expected Mirror");
    };
    assert_eq!(
        m.recipe().plane_ref,
        Some(MirrorPlaneRef::Custom {
            origin: [5.0, 0.0, 0.0],
            normal: [1.0, 0.0, 0.0],
        })
    );
    eval.evaluate(&mut doc).unwrap();
}

#[test]
fn direct_edit_rejects_invalid_scale_scalar_and_honors_panel_wire_add() {
    let (mut doc, mut eval, base_id, _) = box_with_plane();
    let body = eval
        .evaluate(&mut doc)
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
    let de_id = doc
        .append_feature(
            "Direct1",
            PartFeatureDefinition::DirectEdit(Box::new(
                DirectEditDefinition::new(body, vec![op]).unwrap(),
            )),
        )
        .unwrap();
    for bad in ["0.0", "-1.0", "NaN"] {
        let res = dispatch_edit(
            &mut doc,
            &mut eval,
            de_id,
            Some(vec![sc(0, bad)]),
            Some(json!({ "mode": "Scale" })),
        );
        assert!(res.is_err(), "Scale switch with {bad} must be rejected");
    }
    let add = json!({ "body": ["body/0"], "mode": "Move", "value": "2.5 cm" });
    dispatch_add(&mut doc, &mut eval, "directEdit", add).unwrap();
    let added = doc.features().features().last().unwrap();
    let PartFeatureDefinition::DirectEdit(d) = added.definition() else {
        panic!("expected DirectEdit");
    };
    assert!(matches!(
        d.operations()[0].kind,
        DirectEditOperationKind::Move { translation, .. } if (translation[0] - 2.5).abs() < 1e-9
    ));
}

#[test]
fn loft_direct_wire_output_surface_preserves_scalar_0() {
    let mut doc = part_doc(971, "R17Loft");
    let mut eval = PartEvaluationService::new();
    let sk1 = doc
        .add_sketch("S1", xy_at_z(0.0), circle_sketch(10, 2.0))
        .unwrap();
    let sk2 = doc
        .add_sketch("S2", xy_at_z(4.0), circle_sketch(20, 1.0))
        .unwrap();
    let recipe = SketchLoftRecipe {
        sections: [
            SketchLoftSection {
                sketch: sk1,
                circle: SketchEntityId(12),
            },
            SketchLoftSection {
                sketch: sk2,
                circle: SketchEntityId(22),
            },
        ],
        output: SketchLoftOutput::Solid,
        center_line: None,
        placed: None,
        takeoff: None,
    };
    let loft_id = doc
        .append_feature(
            "Loft1",
            PartFeatureDefinition::SketchLoft(Box::new(
                SketchLoftDefinition::from_recipe(recipe).unwrap(),
            )),
        )
        .unwrap();
    dispatch_edit(
        &mut doc,
        &mut eval,
        loft_id,
        Some(vec![sc(0, "2.5")]),
        Some(json!({ "output": "Surface" })),
    )
    .unwrap();
    let PartFeatureDefinition::SketchLoft(l) = doc.features().get(loft_id).unwrap().definition()
    else {
        panic!("expected SketchLoft");
    };
    assert_eq!(l.recipe().output, SketchLoftOutput::Surface);
    assert!((l.recipe().takeoff.unwrap().weight - 2.5).abs() < 1e-9);
}
