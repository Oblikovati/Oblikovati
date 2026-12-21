// SPDX-License-Identifier: GPL-2.0-only
//! Regression tests for PR #4372 Round 17 & Round 18 review findings (#4304).

use super::{
    delete_body, direct_edit, sculpt, wire_surfacing_subd, work_axis,
    work_plane::{self, wire_edit},
    work_point,
};
use crate::{
    document::PartDocument,
    eval::PartEvaluationService,
    feature::{
        FeatureId,
        part::{DeleteBodyDefinition, PartFeatureDefinition},
        sculpt::{
            SculptDefinition, SculptOperation, SculptRecipe, SculptSurfaceSelection,
            SculptSurfaceSide,
        },
        work_axis::{WorkAxisLine, WorkAxisReference},
        work_geometry::{
            DatumAngle, DatumLength, WorkAxisPoints, WorkPlaneLineAngle, WorkPlaneLinePoint,
            WorkPlaneThroughPoint, WorkPointReference,
        },
        work_plane::{WorkPlaneDistance, WorkPlaneReference},
    },
};
use oblikovati_api::{
    json::JsonValue,
    wire::{EditFeatureArgs, ScalarEdit},
};
use oblikovati_command_core::PanelValue;
use oblikovati_foundation::DocumentId;
use oblikovati_sketch::WorkPlaneOrigin;
use serde_json::json;

fn req(id: u64, args: serde_json::Value) -> EditFeatureArgs {
    EditFeatureArgs {
        id,
        args: JsonValue(Some(args)),
        ..EditFeatureArgs::default()
    }
}

fn req_with_scalar(id: u64, val: &str, args: serde_json::Value) -> EditFeatureArgs {
    let sc = ScalarEdit {
        index: 0,
        value: val.into(),
    };
    EditFeatureArgs {
        id,
        scalars: Some(vec![sc]),
        args: JsonValue(Some(args)),
        ..EditFeatureArgs::default()
    }
}

fn add_box(doc: &mut PartDocument, eval: &mut PartEvaluationService) -> FeatureId {
    let args = json!({"sizeX": "4 cm", "sizeY": "4 cm", "sizeZ": "4 cm"});
    let (n, d) = wire_surfacing_subd::wire_add_freeform_box(doc, eval, &args).unwrap();
    doc.append_feature(&n, d).unwrap()
}

fn add_plane(doc: &mut PartDocument, eval: &mut PartEvaluationService) -> FeatureId {
    let args = json!({"sizeX": "8 cm", "sizeY": "8 cm"});
    let (n, d) = wire_surfacing_subd::wire_add_freeform_plane(doc, eval, &args).unwrap();
    doc.append_feature(&n, d).unwrap()
}

fn new_solid_sculpt(plane_key: Vec<u8>) -> PartFeatureDefinition {
    let surface = SculptSurfaceSelection {
        body: plane_key,
        side: SculptSurfaceSide::Direction1,
    };
    let recipe = SculptRecipe {
        version: 1,
        operation: SculptOperation::NewSolid,
        surfaces: vec![surface],
        target_solid: None,
    };
    PartFeatureDefinition::Sculpt(Box::new(SculptDefinition::from_recipe(recipe).unwrap()))
}

struct SculptFixture {
    doc: PartDocument,
    eval: PartEvaluationService,
    prior_box: FeatureId,
    prior_key: Vec<u8>,
    sculpt_id: FeatureId,
    sculpt_def: PartFeatureDefinition,
}

fn sculpt_fixture(doc_id: u64) -> SculptFixture {
    let mut doc = PartDocument::new(DocumentId::new(doc_id).unwrap(), "SculptFix");
    let mut eval = PartEvaluationService::new();
    let prior_box = add_box(&mut doc, &mut eval);
    let plane = add_plane(&mut doc, &mut eval);
    let ev0 = eval.evaluate(&mut doc).unwrap();
    let prior_key = ev0.body_reference_key(prior_box).unwrap();
    let sculpt_def = new_solid_sculpt(ev0.body_reference_key(plane).unwrap());
    let sculpt_id = doc.append_feature("Sculpt 1", sculpt_def.clone()).unwrap();
    SculptFixture {
        doc,
        eval,
        prior_box,
        prior_key,
        sculpt_id,
        sculpt_def,
    }
}

#[test]
fn sculpt_new_solid_to_fill_targets_prior_solid_after_downstream_replace() {
    let mut f = sculpt_fixture(1);
    let args = json!({"operation": "scale", "scale": 1.2, "bodyIndex": 0});
    let (n, de) = direct_edit::wire_add(&mut f.doc, &mut f.eval, &args).unwrap();
    let _de_id = f.doc.append_feature(&n, de).unwrap();
    let _ = f.eval.evaluate(&mut f.doc).unwrap();
    let args = req(f.sculpt_id.0, json!({"operation": "Fill"}));
    let updated = (sculpt::SPEC.apply_edit)(&mut f.doc, &mut f.eval, &f.sculpt_def, &args).unwrap();
    let PartFeatureDefinition::Sculpt(s) = &updated else {
        panic!("expected Sculpt");
    };
    assert_eq!(s.target_solid(), Some(f.prior_key.as_slice()));
    assert_eq!(s.target_solid_source(), Some(f.prior_box));
}

#[test]
fn sculpt_affected_body_index_uses_pre_sculpt_slots_and_rejects_downstream() {
    let mut f = sculpt_fixture(2);
    let _downstream = add_box(&mut f.doc, &mut f.eval);
    let _ = f.eval.evaluate(&mut f.doc).unwrap();
    let ok_req = req(
        f.sculpt_id.0,
        json!({"operation": "Fill", "affectedBodyIndex": 0}),
    );
    let ok = (sculpt::SPEC.apply_edit)(&mut f.doc, &mut f.eval, &f.sculpt_def, &ok_req).unwrap();
    let PartFeatureDefinition::Sculpt(s) = ok else {
        panic!("expected Sculpt");
    };
    assert_eq!(s.target_solid(), Some(f.prior_key.as_slice()));
    let bad_req = req(
        f.sculpt_id.0,
        json!({"operation": "Fill", "affectedBodyIndex": 2}),
    );
    assert!((sculpt::SPEC.apply_edit)(&mut f.doc, &mut f.eval, &f.sculpt_def, &bad_req).is_err());
}

#[test]
fn sculpt_wire_dto_rejects_bad_op_and_wrong_definition_kind() {
    let mut f = sculpt_fixture(3);
    let bad_op = req(f.sculpt_id.0, json!({"operation": 42}));
    let err = (sculpt::SPEC.apply_edit)(&mut f.doc, &mut f.eval, &f.sculpt_def, &bad_op)
        .unwrap_err()
        .to_string();
    assert!(err.contains("42"), "{err}");
    let wrong = PartFeatureDefinition::Point([DatumLength::Constant(0.0); 3]);
    let fill = req(f.sculpt_id.0, json!({"operation": "Fill"}));
    let err2 = (sculpt::SPEC.apply_edit)(&mut f.doc, &mut f.eval, &wrong, &fill)
        .unwrap_err()
        .to_string();
    assert!(err2.contains("work-point"), "{err2}");
}

fn empty_part(id: u64, name: &str) -> (PartDocument, PartEvaluationService) {
    (
        PartDocument::new(DocumentId::new(id).unwrap(), name),
        PartEvaluationService::new(),
    )
}

fn axis_pts(a: u64, b: u64) -> PartFeatureDefinition {
    PartFeatureDefinition::AxisThroughPoints(WorkAxisPoints {
        first: WorkPointReference::Feature(FeatureId(a)),
        second: WorkPointReference::Feature(FeatureId(b)),
    })
}

fn three_pts(a: u64, b: u64, c: u64) -> PartFeatureDefinition {
    PartFeatureDefinition::ThroughThreePoints([
        WorkPointReference::Feature(FeatureId(a)),
        WorkPointReference::Feature(FeatureId(b)),
        WorkPointReference::Feature(FeatureId(c)),
    ])
}

fn two_axes(a: u64, b: u64) -> PartFeatureDefinition {
    PartFeatureDefinition::ThroughTwoAxes([
        WorkAxisReference::Feature(FeatureId(a)),
        WorkAxisReference::Feature(FeatureId(b)),
    ])
}

#[test]
fn flip_axis_direction_standalone_and_combined_with_points() {
    let (mut doc, mut eval) = empty_part(4, "FlipAxis");
    let def = axis_pts(1, 2);
    let r = req(10, json!({"direction": "Flip"}));
    let out = work_axis::wire::edit_through_points(&mut doc, &mut eval, &def, &r).unwrap();
    assert_eq!(out, axis_pts(2, 1));
    let fwd = req(10, json!({"direction": "Forward"}));
    assert_eq!(
        work_axis::wire::edit_through_points(&mut doc, &mut eval, &def, &fwd).unwrap(),
        def
    );
}

#[test]
fn flip_axis_direction_combined_with_points() {
    let (mut doc, mut eval) = empty_part(5, "FlipAxis2");
    let def = axis_pts(1, 2);
    let r = req(
        10,
        json!({"points": ["point/3", "point/4"], "direction": "Flip"}),
    );
    let out = work_axis::wire::edit_through_points(&mut doc, &mut eval, &def, &r).unwrap();
    assert_eq!(out, axis_pts(4, 3));
}

#[test]
fn flip_three_points_and_two_axes_combined() {
    let (mut doc, mut eval) = empty_part(6, "FlipPlanes");
    let p3 = three_pts(1, 2, 3);
    let r3 = req(
        11,
        json!({"points": ["point/4", "point/5", "point/6"], "normal": "Flip"}),
    );
    let o3 = wire_edit::edit_three_points(&mut doc, &mut eval, &p3, &r3).unwrap();
    assert_eq!(o3, three_pts(4, 6, 5));
    let a2 = two_axes(1, 2);
    let r2 = req(12, json!({"axes": ["axis/7", "axis/8"], "normal": "Flip"}));
    let o2 = wire_edit::edit_two_axes(&mut doc, &mut eval, &a2, &r2).unwrap();
    assert_eq!(o2, two_axes(8, 7));
    let rh = req(12, json!({"normal": "RightHanded"}));
    assert_eq!(
        wire_edit::edit_two_axes(&mut doc, &mut eval, &a2, &rh).unwrap(),
        a2
    );
}

#[test]
fn reject_unsupported_choice_on_delete_body_and_work_point() {
    let (mut doc, mut eval) = empty_part(8, "RejectChoice1");
    let b1 = add_box(&mut doc, &mut eval);
    let key = eval
        .evaluate(&mut doc)
        .unwrap()
        .body_reference_key(b1)
        .unwrap();
    let db = PartFeatureDefinition::DeleteBody(DeleteBodyDefinition::new(key).unwrap());
    let r_db = req(2, json!({"scope": "KeepConsumed"}));
    assert!((delete_body::SPEC.apply_edit)(&mut doc, &mut eval, &db, &r_db).is_err());
    let wp_ref = PartFeatureDefinition::PointAtReference(WorkPointReference::Origin);
    let r_ref = req(3, json!({"mode": "Grounded"}));
    assert!(work_point::wire::edit_at_reference(&mut doc, &mut eval, &wp_ref, &r_ref).is_err());
    let wp_c = PartFeatureDefinition::Point([DatumLength::Constant(0.0); 3]);
    let r_c = req_with_scalar(4, "1", json!({"frame": "ActiveUcs"}));
    assert!(work_point::wire::edit_coordinates(&mut doc, &mut eval, &wp_c, &r_c).is_err());
}

#[test]
fn axis_line_and_offset_plane_support_advertised_choices_without_scalars() {
    let (mut doc, mut eval) = empty_part(9, "ChoiceSupport1");
    let wa = PartFeatureDefinition::Axis(WorkAxisLine::new([0.0; 3], [0.0, 0.0, 1.0]).unwrap());
    let r_wa = req(5, json!({"axis_direction": "X"}));
    let out_wa = work_axis::wire::edit_line(&mut doc, &mut eval, &wa, &r_wa).unwrap();
    let exp_wa = PartFeatureDefinition::Axis(WorkAxisLine::new([0.0; 3], [1.0, 0.0, 0.0]).unwrap());
    assert_eq!(out_wa, exp_wa);
    let base = WorkPlaneReference::Origin(WorkPlaneOrigin::XY);
    let off = PartFeatureDefinition::Offset {
        base: base.clone(),
        distance: WorkPlaneDistance::Constant(2.0),
    };
    let r_off = req(6, json!({"direction": "Flip"}));
    let out_off = wire_edit::edit_offset(&mut doc, &mut eval, &off, &r_off).unwrap();
    let exp = PartFeatureDefinition::Offset {
        base,
        distance: WorkPlaneDistance::Constant(-2.0),
    };
    assert_eq!(out_off, exp);
}

#[test]
fn angle_plane_supports_clockwise_choice_without_scalars_and_rejects_bad() {
    let (mut doc, mut eval) = empty_part(18, "ChoiceSupport2");
    let ang = PartFeatureDefinition::AtAngleAboutAxis(WorkPlaneLineAngle {
        line: WorkAxisReference::OriginX,
        base: WorkPlaneReference::Origin(WorkPlaneOrigin::XY),
        angle: DatumAngle::constant(45.0_f64.to_radians()).unwrap(),
    });
    let r_ang = req(7, json!({"direction": "Clockwise"}));
    let PartFeatureDefinition::AtAngleAboutAxis(ang_out) =
        wire_edit::edit_angle_axis(&mut doc, &mut eval, &ang, &r_ang).unwrap()
    else {
        panic!("expected AtAngleAboutAxis");
    };
    let deg = ang_out
        .angle
        .resolve(doc.parameters())
        .unwrap()
        .to_degrees();
    assert!((deg + 45.0).abs() < 1e-6);
    let bad = req(7, json!({"direction": "Bogus"}));
    assert!(wire_edit::edit_angle_axis(&mut doc, &mut eval, &ang, &bad).is_err());
}

#[test]
fn unchanged_default_choices_are_accepted_on_direct_features_edit() {
    let (mut doc, mut eval) = empty_part(15, "DefaultChoices");
    let b1 = add_box(&mut doc, &mut eval);
    let ev = eval.evaluate(&mut doc).unwrap();
    let key = ev.body_reference_key(b1).unwrap();
    let db = PartFeatureDefinition::DeleteBody(DeleteBodyDefinition::new(key).unwrap());
    let r_db = req(
        2,
        json!({"bodies": format!("body:{}", b1.0), "scope": "SingleBody"}),
    );
    assert!((delete_body::SPEC.apply_edit)(&mut doc, &mut eval, &db, &r_db).is_ok());
    let wp_c = PartFeatureDefinition::Point([DatumLength::Constant(0.0); 3]);
    let r_c = req_with_scalar(4, "1", json!({"frame": "ModelOrigin"}));
    assert!(work_point::wire::edit_coordinates(&mut doc, &mut eval, &wp_c, &r_c).is_ok());
    let wp_r = PartFeatureDefinition::PointAtReference(WorkPointReference::Origin);
    let r_r = req(
        3,
        json!({"reference": oblikovati_api::types::WORK_REF_CENTER, "mode": "Associative"}),
    );
    assert!(work_point::wire::edit_at_reference(&mut doc, &mut eval, &wp_r, &r_r).is_ok());
}

#[test]
fn sculpt_prefix_edit_rejects_downstream_and_surface_target_solid() {
    let mut f = sculpt_fixture(16);
    let downstream = add_plane(&mut f.doc, &mut f.eval);
    let bad_sel = req(
        f.sculpt_id.0,
        json!({"surfaces": [format!("body:{}", downstream.0)]}),
    );
    assert!((sculpt::SPEC.apply_edit)(&mut f.doc, &mut f.eval, &f.sculpt_def, &bad_sel).is_err());
    let bad_target = req(
        f.sculpt_id.0,
        json!({"operation": "Fill", "affectedBodyIndex": 1}),
    );
    assert!(
        (sculpt::SPEC.apply_edit)(&mut f.doc, &mut f.eval, &f.sculpt_def, &bad_target).is_err()
    );
    let (mut doc2, mut eval2) = empty_part(17, "SculptCreatePanel");
    let _b = add_box(&mut doc2, &mut eval2);
    let pl = add_plane(&mut doc2, &mut eval2);
    let v = json!({"surfaces": [format!("body:{}", pl.0)], "operation": "NewSolid"});
    assert!(sculpt::wire_add(&mut doc2, &mut eval2, &v).is_ok());
}

fn multi_body_key(feature: u64, slot: u64) -> Vec<u8> {
    let guid = "11111111-2222-3333-4444-555555555555".parse().unwrap();
    crate::identity::SemanticReferenceName::new(guid, feature, 4, "thicken", "body", &[slot])
        .unwrap()
        .encode()
        .unwrap()
}

fn sculpt_from_keys(keys: &[Vec<u8>]) -> PartFeatureDefinition {
    let surfaces = keys
        .iter()
        .map(|k| SculptSurfaceSelection {
            body: k.clone(),
            side: SculptSurfaceSide::Direction1,
        })
        .collect();
    let recipe = SculptRecipe {
        version: 1,
        operation: SculptOperation::NewSolid,
        surfaces,
        target_solid: None,
    };
    PartFeatureDefinition::Sculpt(Box::new(SculptDefinition::from_recipe(recipe).unwrap()))
}

#[test]
fn sculpt_hydrate_emits_distinct_hex_tokens_for_multi_output_producer() {
    use crate::kernel::body_queries::hex_key;
    let doc = PartDocument::new(DocumentId::new(19).unwrap(), "SculptMulti");
    let (k1, k2) = (multi_body_key(5, 1), multi_body_key(5, 2));
    let def = sculpt_from_keys(&[k1.clone(), k2.clone()]);
    let hyd = (sculpt::SPEC.hydrate_edit)(&def, doc.parameters());
    let exp = PanelValue::Selection(vec![hex_key(&k1), hex_key(&k2)]);
    assert_eq!(hyd.get("surfaces"), Some(&exp));
}

#[test]
fn reject_parallel_choice_even_when_refs_array_is_passed() {
    let (mut doc, mut eval) = empty_part(10, "RejectRefsPar");
    let par = PartFeatureDefinition::ParallelThroughPoint(WorkPlaneThroughPoint {
        base: WorkPlaneReference::Origin(WorkPlaneOrigin::XY),
        point: WorkPointReference::Origin,
    });
    let r = req(
        30,
        json!({"refs": ["XY Plane", "Center Point"], "orientation": "Flip"}),
    );
    assert!(wire_edit::edit_parallel(&mut doc, &mut eval, &par, &r).is_err());
}

#[test]
fn reject_line_point_and_normal_axis_choice_even_with_refs() {
    let (mut doc, mut eval) = empty_part(14, "RejectRefsLp");
    let d = WorkPlaneLinePoint {
        line: WorkAxisReference::OriginX,
        point: WorkPointReference::Origin,
    };
    let r = req(
        31,
        json!({"refs": ["X Axis", "Center Point"], "normal": "Flip"}),
    );
    let (lp, na) = (
        PartFeatureDefinition::LineThroughPoint(d),
        PartFeatureDefinition::NormalToAxis(d),
    );
    assert!(wire_edit::edit_line_point(&mut doc, &mut eval, &lp, &r).is_err());
    assert!(wire_edit::edit_normal_axis(&mut doc, &mut eval, &na, &r).is_err());
}

#[test]
fn partial_multi_pick_datum_edits_preserve_unmodified_refs() {
    let (mut doc, mut eval) = empty_part(11, "PartialDatum");
    let par = PartFeatureDefinition::ParallelThroughPoint(WorkPlaneThroughPoint {
        base: WorkPlaneReference::Feature(FeatureId(10)),
        point: WorkPointReference::Feature(FeatureId(20)),
    });
    let r = req(30, json!({"base_plane": "plane/11"}));
    let out = wire_edit::edit_parallel(&mut doc, &mut eval, &par, &r).unwrap();
    let expected = WorkPlaneThroughPoint {
        base: WorkPlaneReference::Feature(FeatureId(11)),
        point: WorkPointReference::Feature(FeatureId(20)),
    };
    assert_eq!(out, PartFeatureDefinition::ParallelThroughPoint(expected));
}

#[test]
fn hydrate_work_axis_and_work_point_choice_controls() {
    let doc = PartDocument::new(DocumentId::new(12).unwrap(), "HydrateChoice1");
    let p = doc.parameters();
    let wa = PartFeatureDefinition::Axis(WorkAxisLine::new([0.0; 3], [0.0, 0.0, 1.0]).unwrap());
    assert_eq!(
        (work_axis::LINE_SPEC.hydrate_edit)(&wa, p).get("axis_direction"),
        Some(&PanelValue::Choice("Z".into()))
    );
    let wp = PartFeatureDefinition::Point([DatumLength::Constant(0.0); 3]);
    assert_eq!(
        (work_point::COORDINATES_SPEC.hydrate_edit)(&wp, p).get("frame"),
        Some(&PanelValue::Choice("ModelOrigin".into()))
    );
    let pr = PartFeatureDefinition::PointAtReference(WorkPointReference::Origin);
    assert_eq!(
        (work_point::AT_REFERENCE_SPEC.hydrate_edit)(&pr, p).get("mode"),
        Some(&PanelValue::Choice("Associative".into()))
    );
}

#[test]
fn hydrate_work_plane_choice_controls() {
    use PanelValue::Choice;
    let doc = PartDocument::new(DocumentId::new(13).unwrap(), "HydrateChoice2");
    let p = doc.parameters();
    let off = PartFeatureDefinition::Offset {
        base: WorkPlaneReference::Origin(WorkPlaneOrigin::XY),
        distance: WorkPlaneDistance::Constant(1.0),
    };
    let h1 = (work_plane::OFFSET_SPEC.hydrate_edit)(&off, p);
    let h2 = (work_plane::THREE_POINTS_SPEC.hydrate_edit)(&three_pts(1, 2, 3), p);
    let h3 = (work_plane::TWO_AXES_SPEC.hydrate_edit)(&two_axes(1, 2), p);
    assert_eq!(h1.get("direction"), Some(&Choice("Positive".into())));
    assert_eq!(h2.get("normal"), Some(&Choice("RightHanded".into())));
    assert_eq!(h3.get("normal"), Some(&Choice("RightHanded".into())));
}
