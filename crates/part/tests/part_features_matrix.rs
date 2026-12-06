// SPDX-License-Identifier: GPL-2.0-only
//! Full Martensite Part feature, datum, pattern, boolean, and quarantine integration suite.

use crate::support::{circle_sketch, rect_sketch, xy_at_z};
use oblikovati_foundation::DocumentId;
use oblikovati_part::{
    BooleanOp, ChamferRecipe, EvaluatedDatum, ExtrudeRecipe, FeatureHealth, FilletRecipe,
    HoleRecipe, PartDocument, PartEvaluationService, PartFeatureRecipe, ScalarExpr, ShellRecipe,
    WorkAxisRecipe, WorkPlaneRecipe, WorkPointRecipe,
};
use oblikovati_sketch::SketchPlane;
use std::f64::consts::{FRAC_PI_2, TAU};

#[test]
fn all_solid_modify_pattern_datum_and_quarantine_operations_execute_on_martensite() {
    let mut doc = PartDocument::new(DocumentId::new(11).unwrap(), "FullSuite");
    let mut svc = PartEvaluationService::new();

    // Datums: all 8 WorkPlane + 2 WorkAxis + 2 WorkPoint constructors.
    let wp_fixed = doc
        .add_feature(
            "WP_Fixed",
            PartFeatureRecipe::WorkPlane(WorkPlaneRecipe::Fixed {
                origin: [0.0, 0.0, 1.0],
                x_axis: [1.0, 0.0, 0.0],
                y_axis: [0.0, 1.0, 0.0],
            }),
        )
        .unwrap();
    let wp_off = doc
        .add_feature(
            "WP_Offset",
            PartFeatureRecipe::WorkPlane(WorkPlaneRecipe::Offset {
                base_plane: Some(wp_fixed),
                base_origin: [0.0; 3],
                base_normal: [0.0, 0.0, 1.0],
                distance: ScalarExpr::Constant(2.0),
            }),
        )
        .unwrap();
    let _wp_par = doc
        .add_feature(
            "WP_Par",
            PartFeatureRecipe::WorkPlane(WorkPlaneRecipe::ParallelThroughPoint {
                base_plane: Some(wp_fixed),
                base_normal: [0.0, 0.0, 1.0],
                point: [1.0, 2.0, 5.0],
            }),
        )
        .unwrap();
    let _wp_3pt = doc
        .add_feature(
            "WP_3Pt",
            PartFeatureRecipe::WorkPlane(WorkPlaneRecipe::ThroughThreePoints {
                points: [[0.0, 0.0, 0.0], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0]],
            }),
        )
        .unwrap();
    let _wp_lp = doc
        .add_feature(
            "WP_LP",
            PartFeatureRecipe::WorkPlane(WorkPlaneRecipe::LineThroughPoint {
                line_origin: [0.0, 0.0, 0.0],
                line_dir: [1.0, 0.0, 0.0],
                point: [0.0, 2.0, 0.0],
            }),
        )
        .unwrap();
    let _wp_na = doc
        .add_feature(
            "WP_NA",
            PartFeatureRecipe::WorkPlane(WorkPlaneRecipe::NormalToAxis {
                axis_origin: [0.0, 0.0, 0.0],
                axis_dir: [0.0, 0.0, 1.0],
                point: [0.0, 0.0, 4.0],
            }),
        )
        .unwrap();
    let _wp_ang = doc
        .add_feature(
            "WP_Ang",
            PartFeatureRecipe::WorkPlane(WorkPlaneRecipe::AtAngleAboutAxis {
                axis_origin: [0.0, 0.0, 0.0],
                axis_dir: [1.0, 0.0, 0.0],
                base_normal: [0.0, 0.0, 1.0],
                angle_rad: ScalarExpr::Constant(FRAC_PI_2),
            }),
        )
        .unwrap();
    let _wp_2ax = doc
        .add_feature(
            "WP_2Ax",
            PartFeatureRecipe::WorkPlane(WorkPlaneRecipe::ThroughTwoAxes {
                axis_1: ([0.0, 0.0, 0.0], [1.0, 0.0, 0.0]),
                axis_2: ([0.0, 0.0, 0.0], [0.0, 1.0, 0.0]),
            }),
        )
        .unwrap();
    let _wa1 = doc
        .add_feature(
            "WA_Line",
            PartFeatureRecipe::WorkAxis(WorkAxisRecipe::Line {
                origin: [0.0; 3],
                direction: [0.0, 0.0, 1.0],
            }),
        )
        .unwrap();
    let _wa2 = doc
        .add_feature(
            "WA_Pts",
            PartFeatureRecipe::WorkAxis(WorkAxisRecipe::ThroughPoints {
                start: [0.0, 0.0, 0.0],
                end: [0.0, 3.0, 0.0],
            }),
        )
        .unwrap();
    let wpt = doc
        .add_feature(
            "WPT_Coord",
            PartFeatureRecipe::WorkPoint(WorkPointRecipe::Coordinates([
                ScalarExpr::Constant(1.0),
                ScalarExpr::Constant(2.0),
                ScalarExpr::Constant(3.0),
            ])),
        )
        .unwrap();
    let wpt_ref = doc
        .add_feature(
            "WPT_Ref",
            PartFeatureRecipe::WorkPoint(WorkPointRecipe::AtReference {
                source_feature: Some(wpt),
                position: [0.0; 3],
            }),
        )
        .unwrap();

    // Base box -> Chamfer -> Hole (with counterbore) -> Shell -> MoveBody -> Split -> Mirror.
    let sk_box = doc
        .add_sketch("Box", SketchPlane::xy(), rect_sketch(0.0, 0.0, 4.0, 4.0))
        .unwrap();
    let ext = doc
        .add_feature(
            "BoxExt",
            PartFeatureRecipe::Extrude(ExtrudeRecipe {
                sketch_id: sk_box,
                distance: ScalarExpr::Constant(4.0),
                symmetric: true,
                taper_angle_rad: None,
                operation: BooleanOp::NewBody,
                target_body: None,
            }),
        )
        .unwrap();
    let base_eval = svc.evaluate(&doc).unwrap();
    assert!(
        matches!(base_eval.datum(wp_off), Some(EvaluatedDatum::Plane(p)) if (p.recipe().origin[2] - 3.0).abs() < 1e-6)
    );
    assert_eq!(
        base_eval.datum(wpt_ref),
        Some(&EvaluatedDatum::Point([1.0, 2.0, 3.0]))
    );
    assert!((base_eval.analytic_properties().unwrap().geometry.volume - 64.0).abs() < 1e-6);

    let edge = base_eval.pick_edge(ext, [2.0, 0.0, 2.0]).unwrap();
    let chamfer = doc
        .add_feature(
            "Chamfer1",
            PartFeatureRecipe::Chamfer(ChamferRecipe {
                target_body: ext,
                edge_keys: vec![edge],
                distance: ScalarExpr::Constant(0.25),
            }),
        )
        .unwrap();
    let hole = doc
        .add_feature(
            "Hole1",
            PartFeatureRecipe::Hole(HoleRecipe {
                target_body: chamfer,
                face_key: None,
                center: [2.0, 2.0, 2.0],
                direction: [0.0, 0.0, -1.0],
                diameter: ScalarExpr::Constant(0.8),
                depth: ScalarExpr::Constant(2.0),
                counterbore_diameter: Some(ScalarExpr::Constant(1.2)),
                counterbore_depth: Some(0.5_f64.into_scalar()),
            }),
        )
        .unwrap();
    let moved = doc
        .add_feature(
            "Move1",
            PartFeatureRecipe::move_body(
                hole,
                [
                    ScalarExpr::Constant(1.0),
                    ScalarExpr::Constant(0.0),
                    ScalarExpr::Constant(0.0),
                ],
                Some(([0.0; 3], [0.0, 0.0, 1.0], ScalarExpr::Constant(0.0))),
            ),
        )
        .unwrap();
    let split = doc
        .add_feature(
            "Split1",
            PartFeatureRecipe::split(moved, [3.0, 0.0, 0.0], [1.0, 0.0, 0.0], true),
        )
        .unwrap();
    let mirror = doc
        .add_feature(
            "Mirror1",
            PartFeatureRecipe::mirror(split, [10.0, 0.0, 0.0], [1.0, 0.0, 0.0], false),
        )
        .unwrap();
    let _del = doc
        .add_feature("DelMirror", PartFeatureRecipe::delete_body(mirror))
        .unwrap();

    // Revolve, Sweep, Loft, Shell, Combine, Patterns on independent sketches.
    let sk_rev = doc
        .add_sketch("RevSk", SketchPlane::xy(), rect_sketch(2.0, 0.0, 1.0, 1.0))
        .unwrap();
    let rev = doc
        .add_feature(
            "Revolve1",
            PartFeatureRecipe::revolve(
                sk_rev,
                [0.0, 0.0, 0.0],
                [0.0, 1.0, 0.0],
                ScalarExpr::Constant(TAU),
                BooleanOp::NewBody,
                None,
            ),
        )
        .unwrap();
    let sk_c1 = doc
        .add_sketch("LoftC1", xy_at_z(0.0), circle_sketch(20.0, 0.0, 1.5))
        .unwrap();
    let sk_c2 = doc
        .add_sketch("LoftC2", xy_at_z(3.0), circle_sketch(20.0, 0.0, 0.8))
        .unwrap();
    let loft = doc
        .add_feature(
            "Loft1",
            PartFeatureRecipe::loft(vec![sk_c1, sk_c2], true, false, BooleanOp::NewBody, None),
        )
        .unwrap();
    let sk_sw = doc
        .add_sketch("SweepC", SketchPlane::xy(), circle_sketch(30.0, 0.0, 0.5))
        .unwrap();
    let sweep = doc
        .add_feature(
            "Sweep1",
            PartFeatureRecipe::sweep(
                sk_sw,
                vec![[30.0, 0.0, 0.0], [30.0, 0.0, 4.0]],
                BooleanOp::NewBody,
                None,
            ),
        )
        .unwrap();
    let sk_sh = doc
        .add_sketch(
            "ShellBox",
            SketchPlane::xy(),
            rect_sketch(40.0, 0.0, 3.0, 3.0),
        )
        .unwrap();
    let sh_box = doc
        .add_feature(
            "ShellBase",
            PartFeatureRecipe::Extrude(ExtrudeRecipe {
                sketch_id: sk_sh,
                distance: ScalarExpr::Constant(3.0),
                symmetric: false,
                taper_angle_rad: None,
                operation: BooleanOp::NewBody,
                target_body: None,
            }),
        )
        .unwrap();
    let shell = doc
        .add_feature(
            "Shell1",
            PartFeatureRecipe::Shell(ShellRecipe {
                target_body: sh_box,
                removed_face_keys: Vec::new(),
                thickness: ScalarExpr::Constant(0.2),
            }),
        )
        .unwrap();
    let sk_p = doc
        .add_sketch(
            "PatBox",
            SketchPlane::xy(),
            rect_sketch(50.0, 0.0, 1.0, 1.0),
        )
        .unwrap();
    let pat_base = doc
        .add_feature(
            "PatBase",
            PartFeatureRecipe::Extrude(ExtrudeRecipe {
                sketch_id: sk_p,
                distance: ScalarExpr::Constant(1.0),
                symmetric: false,
                taper_angle_rad: None,
                operation: BooleanOp::NewBody,
                target_body: None,
            }),
        )
        .unwrap();
    let rect_pat = doc
        .add_feature(
            "RectPat1",
            PartFeatureRecipe::rectangular_pattern(
                pat_base,
                [1.0, 0.0, 0.0],
                2,
                ScalarExpr::Constant(0.5),
                [0.0, 1.0, 0.0],
                1,
                ScalarExpr::Constant(1.0),
                true,
            ),
        )
        .unwrap();
    let circ_pat = doc
        .add_feature(
            "CircPat1",
            PartFeatureRecipe::circular_pattern(
                rect_pat,
                [50.0, 5.0, 0.0],
                [0.0, 0.0, 1.0],
                2,
                ScalarExpr::Constant(FRAC_PI_2),
                false,
            ),
        )
        .unwrap();

    // Failing branch (zero distance) quarantines its Fillet dependent while siblings stay Healthy!
    let bad_ext = doc
        .add_feature(
            "BadExt",
            PartFeatureRecipe::Extrude(ExtrudeRecipe {
                sketch_id: sk_p,
                distance: ScalarExpr::Constant(0.0),
                symmetric: false,
                taper_angle_rad: None,
                operation: BooleanOp::NewBody,
                target_body: None,
            }),
        )
        .unwrap();
    let quarantined = doc
        .add_feature(
            "QuarantinedFillet",
            PartFeatureRecipe::Fillet(FilletRecipe {
                target_body: bad_ext,
                edge_keys: Vec::new(),
                radius: ScalarExpr::Constant(0.1),
            }),
        )
        .unwrap();

    let eval = svc.evaluate(&doc).unwrap();
    for ok_id in [rev, loft, sweep, shell, rect_pat, circ_pat, split] {
        assert_eq!(
            eval.feature_health(ok_id),
            Some(&FeatureHealth::Healthy),
            "expected {ok_id} to be Healthy, got {:?}",
            eval.feature_health(ok_id)
        );
    }
    assert!(matches!(
        eval.feature_health(bad_ext),
        Some(FeatureHealth::Failed(_))
    ));
    assert_eq!(
        eval.feature_health(quarantined),
        Some(&FeatureHealth::Quarantined(bad_ext))
    );
}

trait IntoScalar {
    fn into_scalar(self) -> ScalarExpr;
}
impl IntoScalar for f64 {
    fn into_scalar(self) -> ScalarExpr {
        ScalarExpr::Constant(self)
    }
}

#[test]
fn combine_draft_and_feature_kind_labels_work_cleanly() {
    let mut doc = PartDocument::new(DocumentId::new(12).unwrap(), "CombineDraft");
    let mut svc = PartEvaluationService::new();
    let sk_a = doc
        .add_sketch("CombA", SketchPlane::xy(), rect_sketch(0.0, 0.0, 2.0, 2.0))
        .unwrap();
    let sk_b = doc
        .add_sketch("CombB", SketchPlane::xy(), rect_sketch(1.0, 0.0, 2.0, 2.0))
        .unwrap();
    let ba = doc
        .add_feature(
            "BodyA",
            PartFeatureRecipe::Extrude(ExtrudeRecipe {
                sketch_id: sk_a,
                distance: ScalarExpr::Constant(2.0),
                symmetric: false,
                taper_angle_rad: None,
                operation: BooleanOp::NewBody,
                target_body: None,
            }),
        )
        .unwrap();
    let bb = doc
        .add_feature(
            "BodyB",
            PartFeatureRecipe::Extrude(ExtrudeRecipe {
                sketch_id: sk_b,
                distance: ScalarExpr::Constant(2.0),
                symmetric: false,
                taper_angle_rad: None,
                operation: BooleanOp::NewBody,
                target_body: None,
            }),
        )
        .unwrap();
    let comb = doc
        .add_feature(
            "Combine1",
            PartFeatureRecipe::combine(ba, vec![bb], BooleanOp::Join, false),
        )
        .unwrap();
    let draft = doc
        .add_feature(
            "Draft1",
            PartFeatureRecipe::draft(comb, [0.0, 0.0, 1.0], ScalarExpr::Constant(0.05)),
        )
        .unwrap();
    let eval = svc.evaluate(&doc).unwrap();
    assert_eq!(eval.feature_health(comb), Some(&FeatureHealth::Healthy));
    assert_eq!(eval.feature_health(draft), Some(&FeatureHealth::Healthy));
    assert!((eval.body(draft).unwrap().properties().geometry.volume - 12.0).abs() < 1e-5);
    assert_eq!(doc.features().get(comb).unwrap().kind().label(), "combine");
    assert!(!doc.features().get(comb).unwrap().kind().is_datum());
    svc.clear();
    assert_eq!(svc.checkpoint_count(), 0);
}
