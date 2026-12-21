// SPDX-License-Identifier: GPL-2.0-only
//! Regression tests for PR #4372 Round 17 review findings (#4304).

use super::{
    delete_body, sculpt, wire_surfacing_subd, work_axis,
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
    EditFeatureArgs {
        id,
        scalars: Some(vec![ScalarEdit {
            index: 0,
            value: val.into(),
        }]),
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

#[test]
fn sculpt_new_solid_to_fill_targets_prior_solid_not_self_or_downstream() {
    let mut doc = PartDocument::new(DocumentId::new(1).unwrap(), "SculptPrior");
    let mut eval = PartEvaluationService::new();
    let prior_box = add_box(&mut doc, &mut eval);
    let plane = add_plane(&mut doc, &mut eval);
    let ev0 = eval.evaluate(&mut doc).unwrap();
    let prior_key = ev0.body_reference_key(prior_box).unwrap();
    let plane_key = ev0.body_reference_key(plane).unwrap();
    let sculpt_def = PartFeatureDefinition::Sculpt(Box::new(
        SculptDefinition::from_recipe(SculptRecipe {
            version: 1,
            operation: SculptOperation::NewSolid,
            surfaces: vec![SculptSurfaceSelection {
                body: plane_key,
                side: SculptSurfaceSide::Direction1,
            }],
            target_solid: None,
        })
        .unwrap(),
    ));
    let sculpt_id = doc.append_feature("Sculpt 1", sculpt_def.clone()).unwrap();
    let _downstream_box = add_box(&mut doc, &mut eval);
    let updated = (sculpt::SPEC.apply_edit)(
        &mut doc,
        &mut eval,
        &sculpt_def,
        &req(sculpt_id.0, json!({"operation": "Fill"})),
    )
    .unwrap();
    let PartFeatureDefinition::Sculpt(s) = &updated else {
        panic!("expected Sculpt");
    };
    assert_eq!(s.target_solid(), Some(prior_key.as_slice()));
    assert_eq!(s.target_solid_source(), Some(prior_box));
    doc.replace_feature(sculpt_id, updated).unwrap();
    eval.evaluate(&mut doc).unwrap();
}

#[test]
fn sculpt_wire_dto_honors_affected_body_index_and_rejects_bad_op_and_kind() {
    let mut doc = PartDocument::new(DocumentId::new(2).unwrap(), "SculptDto");
    let mut eval = PartEvaluationService::new();
    let box0 = add_box(&mut doc, &mut eval);
    let _box1 = add_box(&mut doc, &mut eval);
    let _plane = add_plane(&mut doc, &mut eval);
    let ev0 = eval.evaluate(&mut doc).unwrap();
    let box0_key = ev0.body_reference_key(box0).unwrap();
    let (name, sc_def) =
        sculpt::wire_add(&mut doc, &mut eval, &json!({"operation": "Fill"})).unwrap();
    let sc_id = doc.append_feature(&name, sc_def.clone()).unwrap();
    let patched = (sculpt::SPEC.apply_edit)(
        &mut doc,
        &mut eval,
        &sc_def,
        &req(sc_id.0, json!({"affectedBodyIndex": 0})),
    )
    .unwrap();
    let PartFeatureDefinition::Sculpt(s) = patched else {
        panic!("expected Sculpt");
    };
    assert_eq!(s.target_solid(), Some(box0_key.as_slice()));
    let bad_op = (sculpt::SPEC.apply_edit)(
        &mut doc,
        &mut eval,
        &sc_def,
        &req(sc_id.0, json!({"operation": 42})),
    )
    .unwrap_err()
    .to_string();
    assert!(bad_op.contains("42"), "{bad_op}");
    let wrong_def = PartFeatureDefinition::Point([DatumLength::Constant(0.0); 3]);
    let bad_kind = (sculpt::SPEC.apply_edit)(
        &mut doc,
        &mut eval,
        &wrong_def,
        &req(sc_id.0, json!({"operation": "Fill"})),
    )
    .unwrap_err()
    .to_string();
    assert!(bad_kind.contains("work-point"), "{bad_kind}");
}

#[test]
fn flip_axis_direction_standalone_and_combined_with_points() {
    let mut doc = PartDocument::new(DocumentId::new(3).unwrap(), "FlipAxis");
    let mut eval = PartEvaluationService::new();
    let def = PartFeatureDefinition::AxisThroughPoints(WorkAxisPoints {
        first: WorkPointReference::Feature(FeatureId(1)),
        second: WorkPointReference::Feature(FeatureId(2)),
    });
    let flipped = work_axis::wire::edit_through_points(
        &mut doc,
        &mut eval,
        &def,
        &req(10, json!({"direction": "Flip"})),
    )
    .unwrap();
    assert_eq!(
        flipped,
        PartFeatureDefinition::AxisThroughPoints(WorkAxisPoints {
            first: WorkPointReference::Feature(FeatureId(2)),
            second: WorkPointReference::Feature(FeatureId(1)),
        })
    );
    let combined = work_axis::wire::edit_through_points(
        &mut doc,
        &mut eval,
        &def,
        &req(
            10,
            json!({"points": ["point/3", "point/4"], "direction": "Flip"}),
        ),
    )
    .unwrap();
    assert_eq!(
        combined,
        PartFeatureDefinition::AxisThroughPoints(WorkAxisPoints {
            first: WorkPointReference::Feature(FeatureId(4)),
            second: WorkPointReference::Feature(FeatureId(3)),
        })
    );
}

#[test]
fn flip_three_points_and_two_axes_standalone_and_combined() {
    let mut doc = PartDocument::new(DocumentId::new(4).unwrap(), "FlipPlanes");
    let mut eval = PartEvaluationService::new();
    let p3 = PartFeatureDefinition::ThroughThreePoints([
        WorkPointReference::Feature(FeatureId(1)),
        WorkPointReference::Feature(FeatureId(2)),
        WorkPointReference::Feature(FeatureId(3)),
    ]);
    let p3_comb = wire_edit::edit_three_points(
        &mut doc,
        &mut eval,
        &p3,
        &req(
            11,
            json!({"points": ["point/4", "point/5", "point/6"], "normal": "Flip"}),
        ),
    )
    .unwrap();
    assert_eq!(
        p3_comb,
        PartFeatureDefinition::ThroughThreePoints([
            WorkPointReference::Feature(FeatureId(4)),
            WorkPointReference::Feature(FeatureId(6)),
            WorkPointReference::Feature(FeatureId(5)),
        ])
    );
    let a2 = PartFeatureDefinition::ThroughTwoAxes([
        WorkAxisReference::Feature(FeatureId(1)),
        WorkAxisReference::Feature(FeatureId(2)),
    ]);
    let a2_comb = wire_edit::edit_two_axes(
        &mut doc,
        &mut eval,
        &a2,
        &req(12, json!({"axes": ["axis/7", "axis/8"], "normal": "Flip"})),
    )
    .unwrap();
    assert_eq!(
        a2_comb,
        PartFeatureDefinition::ThroughTwoAxes([
            WorkAxisReference::Feature(FeatureId(8)),
            WorkAxisReference::Feature(FeatureId(7)),
        ])
    );
}

#[test]
fn reject_unsupported_choice_across_delete_body_and_datums() {
    let mut doc = PartDocument::new(DocumentId::new(5).unwrap(), "RejectChoice");
    let mut eval = PartEvaluationService::new();
    let b1 = add_box(&mut doc, &mut eval);
    let key = eval
        .evaluate(&mut doc)
        .unwrap()
        .body_reference_key(b1)
        .unwrap();
    let db = PartFeatureDefinition::DeleteBody(DeleteBodyDefinition::new(key).unwrap());
    assert!(
        (delete_body::SPEC.apply_edit)(
            &mut doc,
            &mut eval,
            &db,
            &req(2, json!({"scope": "KeepConsumed"}))
        )
        .is_err()
    );
    let wp_ref = PartFeatureDefinition::PointAtReference(WorkPointReference::Origin);
    assert!(
        work_point::wire::edit_at_reference(
            &mut doc,
            &mut eval,
            &wp_ref,
            &req(3, json!({"mode": "Grounded"}))
        )
        .is_err()
    );
    let wp_coord = PartFeatureDefinition::Point([DatumLength::Constant(0.0); 3]);
    assert!(
        work_point::wire::edit_coordinates(
            &mut doc,
            &mut eval,
            &wp_coord,
            &req_with_scalar(4, "1", json!({"frame": "ActiveUcs"}))
        )
        .is_err()
    );
    let wa_line =
        PartFeatureDefinition::Axis(WorkAxisLine::new([0.0; 3], [0.0, 0.0, 1.0]).unwrap());
    assert!(
        work_axis::wire::edit_line(
            &mut doc,
            &mut eval,
            &wa_line,
            &req_with_scalar(5, "1", json!({"axis_direction": "X"}))
        )
        .is_err()
    );
    let wp_off = PartFeatureDefinition::Offset {
        base: WorkPlaneReference::Origin(WorkPlaneOrigin::XY),
        distance: WorkPlaneDistance::Constant(1.0),
    };
    assert!(
        wire_edit::edit_offset(
            &mut doc,
            &mut eval,
            &wp_off,
            &req_with_scalar(6, "2", json!({"direction": "Flip"}))
        )
        .is_err()
    );
    let wp_ang = PartFeatureDefinition::AtAngleAboutAxis(WorkPlaneLineAngle {
        line: WorkAxisReference::OriginX,
        base: WorkPlaneReference::Origin(WorkPlaneOrigin::XY),
        angle: DatumAngle::constant(0.5).unwrap(),
    });
    assert!(
        wire_edit::edit_angle_axis(
            &mut doc,
            &mut eval,
            &wp_ang,
            &req_with_scalar(7, "45", json!({"direction": "Clockwise"}))
        )
        .is_err()
    );
}

#[test]
fn partial_multi_pick_feature_id_datum_edits_preserve_unmodified_refs() {
    let mut doc = PartDocument::new(DocumentId::new(6).unwrap(), "PartialDatum");
    let mut eval = PartEvaluationService::new();
    let par = PartFeatureDefinition::ParallelThroughPoint(WorkPlaneThroughPoint {
        base: WorkPlaneReference::Feature(FeatureId(10)),
        point: WorkPointReference::Feature(FeatureId(20)),
    });
    let par_out = wire_edit::edit_parallel(
        &mut doc,
        &mut eval,
        &par,
        &req(30, json!({"base_plane": "plane/11"})),
    )
    .unwrap();
    assert_eq!(
        par_out,
        PartFeatureDefinition::ParallelThroughPoint(WorkPlaneThroughPoint {
            base: WorkPlaneReference::Feature(FeatureId(11)),
            point: WorkPointReference::Feature(FeatureId(20)),
        })
    );
    let lp = PartFeatureDefinition::LineThroughPoint(WorkPlaneLinePoint {
        line: WorkAxisReference::Feature(FeatureId(12)),
        point: WorkPointReference::Feature(FeatureId(22)),
    });
    let lp_out = wire_edit::edit_line_point(
        &mut doc,
        &mut eval,
        &lp,
        &req(31, json!({"point": "point/23"})),
    )
    .unwrap();
    assert_eq!(
        lp_out,
        PartFeatureDefinition::LineThroughPoint(WorkPlaneLinePoint {
            line: WorkAxisReference::Feature(FeatureId(12)),
            point: WorkPointReference::Feature(FeatureId(23)),
        })
    );
    let hydrated = (work_plane::PARALLEL_SPEC.hydrate_edit)(&par, doc.parameters());
    assert_eq!(
        hydrated.get("base_plane"),
        Some(&oblikovati_command_core::PanelValue::Selection(vec![
            "plane/10".into()
        ]))
    );
}
