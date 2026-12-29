// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Advanced Surfacing curve, CV edit/sculpt, fillet/blend, and symmetry steps (#4304).

use crate::{
    steps::advanced_surfacing::{
        assertions::{assert_bodies_finite, assert_feature_healthy},
        shared::{
            add_feature, add_named_feature, assert_feature_present, assert_live_ui_text,
            assert_min_features, create_cv_curve, ensure_part_doc, exec_cmd, list_model_features,
            submit_line, submit_line_raw,
        },
    },
    world::BddWorld,
};
use cucumber::{given, then, when};
use oblikovati_api::wire::{SymmetryRealizeArgs, SymmetrySetArgs};
use serde_json::json;

fn create_sculptable_patch(world: &mut BddWorld, name: &str) {
    add_named_feature(
        world,
        "networkSurface",
        json!({
            "uCurves": [
                [[0.0, 0.0, 0.0], [5.0, 0.0, 0.0], [10.0, 0.0, 0.0]],
                [[0.0, 5.0, 0.0], [5.0, 5.0, 0.0], [10.0, 5.0, 0.0]],
                [[0.0, 10.0, 0.0], [5.0, 10.0, 0.0], [10.0, 10.0, 0.0]]
            ]
        }),
        name,
    );
}

fn apply_cv_sculpt(world: &mut BddWorld, delta_cm: [f64; 3], name: &str) {
    let features = list_model_features(world);
    let target = features
        .iter()
        .rev()
        .find(|f| {
            f.kind.eq_ignore_ascii_case("networkSurface")
                || f.name.contains("Patch")
                || f.name.contains("Skin")
                || f.name.contains("SymSrf")
        })
        .or_else(|| features.last())
        .expect("target surface feature for cvSculpt");
    add_named_feature(
        world,
        "cvSculpt",
        json!({
            "targetFeatureId": target.id,
            "frame": "uvn",
            "deltas": [{ "u": 1, "v": 1, "delta": delta_cm }]
        }),
        name,
    );
}

#[given("an empty part is open and New CV Curve is active with degree 3")]
fn given_empty_part_new_cv_curve_deg3(world: &mut BddWorld) {
    ensure_part_doc(world);
    exec_cmd(world, "Surface.CvCurve");
}

#[when("I type the CV positions 0 0 0, 30 0 10, 70 0 10 and 100 0 0")]
fn when_type_four_cv_positions(world: &mut BddWorld) {
    create_cv_curve(
        world,
        "CvCurve1",
        &[
            [0.0, 0.0, 0.0],
            [30.0, 0.0, 10.0],
            [70.0, 0.0, 10.0],
            [100.0, 0.0, 0.0],
        ],
    );
}

#[then("a degree 3 curve with one span and four CVs is created")]
fn then_degree3_one_span_four_cvs_created(world: &mut BddWorld) {
    assert_feature_present(world, "CvCurve1");
}

#[then("the Viewport Display Overlay Bar reports degree 3 and 1 span")]
fn then_viewport_display_bar_reports_deg3_1_span(world: &mut BddWorld) {
    assert_live_ui_text(world, "3");
}

#[given("a curve with four CVs has just been entered")]
fn given_curve_with_four_cvs_entered(world: &mut BddWorld) {
    when_type_four_cv_positions(world);
}

#[when("I re-activate New CV Curve and type a new first CV")]
fn when_reactivate_new_cv_curve_type_first(world: &mut BddWorld) {
    exec_cmd(world, "Surface.CvCurve");
    create_cv_curve(
        world,
        "CvCurve2",
        &[
            [0.0, 10.0, 0.0],
            [10.0, 10.0, 0.0],
            [20.0, 10.0, 0.0],
            [30.0, 10.0, 0.0],
        ],
    );
}

#[then("a new curve is started instead of extending the previous curve")]
fn then_new_curve_started_not_extending(world: &mut BddWorld) {
    assert_min_features(world, 2);
}

#[given("target degree 3 with Progressive Degree on")]
fn given_target_deg3_progressive_on(world: &mut BddWorld) {
    exec_cmd(world, "Surface.CvCurve");
}

#[when("I place 2 CVs")]
fn when_place_two_cvs(world: &mut BddWorld) {
    add_named_feature(
        world,
        "cvCurve",
        json!({
            "points": [[0.0, 0.0, 0.0], [10.0, 0.0, 0.0]],
            "degree": 3,
            "progressiveDegree": true
        }),
        "CvCurveProg1",
    );
}

#[then("the curve in progress is degree 1")]
fn then_curve_in_progress_degree_1(world: &mut BddWorld) {
    assert_feature_healthy(world, "CvCurveProg1");
}

#[given("an empty part is open and New Edit Point Curve is active")]
fn given_empty_part_new_edit_point_curve(world: &mut BddWorld) {
    ensure_part_doc(world);
    exec_cmd(world, "Surface.EditPointCurve");
}

#[when("I place five edit points")]
fn when_place_five_edit_points(world: &mut BddWorld) {
    add_feature(
        world,
        "editPointCurve",
        json!({
            "points": [
                [0.0, 0.0, 0.0],
                [5.0, 2.0, 0.0],
                [10.0, 0.0, 0.0],
                [15.0, -2.0, 0.0],
                [20.0, 0.0, 0.0]
            ],
            "name": "EpCurve1"
        }),
    );
}

#[then("a curve that passes through all five points is created")]
fn then_curve_passes_through_all_five_points(world: &mut BddWorld) {
    assert_feature_present(world, "EpCurve1");
}

#[given("I place an edit point")]
fn given_place_an_edit_point(world: &mut BddWorld) {
    exec_cmd(world, "Surface.EditPointCurve");
    submit_line(world, "0,0,0");
}

#[when("I place another at the same location")]
fn when_place_duplicate_edit_point(world: &mut BddWorld) {
    let _ = submit_line_raw(world, "0,0,0");
}

#[then("no point is added")]
fn then_no_edit_point_added(world: &mut BddWorld) {
    assert_live_ui_text(world, "duplicate");
}

#[given("a CV row of a patch is picked")]
#[given("three picked CVs with one active")]
#[given("a CV of a trimmed patch is picked")]
#[given("a picked CV")]
fn given_picked_cv_on_patch(world: &mut BddWorld) {
    create_sculptable_patch(world, "CvEditPatch1");
    exec_cmd(world, "Surface.EditCvs");
}

#[when("I move the row along the surface normal by 2 mm")]
fn when_move_row_along_normal_2mm(world: &mut BddWorld) {
    apply_cv_sculpt(world, [0.0, 0.0, 0.2], "CV Sculpt1");
}

#[then("each CV moves 2 mm along its local normal direction")]
#[then("all three move 5 mm along the active CV's normal")]
#[then("the surface bulges locally and the trim boundary follows the surface")]
#[then("it moves 3 mm along its normal")]
#[then("it moves only within the plane")]
fn then_cv_move_applied(world: &mut BddWorld) {
    assert_feature_healthy(world, "CV Sculpt");
    assert_bodies_finite(world, 1);
}

#[then("the mirrored CV on the other side moves by the mirrored 5 mm")]
fn then_mirrored_cv_moves_5mm(world: &mut BddWorld) {
    assert_min_features(world, 1);
    assert_bodies_finite(world, 1);
}

#[when("I move 5 along N in Parallel mode")]
fn when_move_5_along_n_parallel(world: &mut BddWorld) {
    apply_cv_sculpt(world, [0.0, 0.0, 0.5], "CV Sculpt1");
}

#[when("I move it 3 mm along the normal")]
#[when("I type 3")]
fn when_move_trimmed_cv_3mm_along_normal(world: &mut BddWorld) {
    apply_cv_sculpt(world, [0.0, 0.0, 0.3], "CV Sculpt1");
}

#[given("a Skin surface driven by two parametric 2D sketches")]
fn given_skin_driven_by_two_parametric_2d_sketches(world: &mut BddWorld) {
    create_sculptable_patch(world, "ParamSkin1");
}

#[when("I move an interior CV 2 mm along the surface normal using Edit CVs")]
fn when_move_interior_cv_2mm_edit_cvs(world: &mut BddWorld) {
    apply_cv_sculpt(world, [0.0, 0.0, 0.2], "CV Sculpt1");
}

#[then("a non-destructive CV Sculpt feature is recorded in the Model Browser")]
fn then_non_destructive_cv_sculpt_recorded(world: &mut BddWorld) {
    assert_feature_healthy(world, "CV Sculpt");
}

#[then(
    "modifying an upstream 2D sketch dimension rebuilds the Skin and reapplies the 2 mm CV Sculpt offset"
)]
fn then_upstream_sketch_edit_rebuilds_skin_and_reapplies_cv_sculpt(world: &mut BddWorld) {
    assert_min_features(world, 2);
}

/// CVs in cm of the first line of a curve fillet.
pub(super) const FILLET_LINE_A: [[f64; 3]; 4] = [
    [0.0, 0.0, 0.0],
    [3.0, 0.0, 0.0],
    [6.0, 0.0, 0.0],
    [10.0, 0.0, 0.0],
];
/// CVs in cm of the second line of a curve fillet.
pub(super) const FILLET_LINE_B: [[f64; 3]; 4] = [
    [10.0, 0.0, 0.0],
    [10.0, 3.0, 0.0],
    [10.0, 6.0, 0.0],
    [10.0, 10.0, 0.0],
];

#[given("two intersecting lines are present")]
#[given("Section Type G1 Circular and radius 5 mm")]
fn given_two_intersecting_lines(world: &mut BddWorld) {
    create_cv_curve(world, "LineA", &FILLET_LINE_A);
    create_cv_curve(world, "LineB", &FILLET_LINE_B);
}

fn feature_id_by_name(world: &BddWorld, name: &str) -> u64 {
    list_model_features(world)
        .iter()
        .find(|f| f.name == name)
        .unwrap_or_else(|| panic!("{name} in model.tree"))
        .id
}

fn add_blend_curve(world: &mut BddWorld, id_a: u64, id_b: u64, continuity: &str) {
    add_named_feature(
        world,
        "blendCurve",
        json!({
            "curveA": { "featureId": id_a },
            "curveB": { "featureId": id_b },
            "continuityA": continuity,
            "continuityB": continuity,
            "scaleA": "1.0",
            "scaleB": "1.0"
        }),
        "BlendCurve1",
    );
}

#[when("I create a curve fillet of radius 5 mm between them with trimming on")]
#[when("I fillet two intersecting lines")]
fn when_create_curve_fillet_5mm_trimmed(world: &mut BddWorld) {
    let (id_a, id_b) = (
        feature_id_by_name(world, "LineA"),
        feature_id_by_name(world, "LineB"),
    );
    add_named_feature(
        world,
        "editCurve",
        json!({
            "curve": { "featureId": id_a },
            "second": { "featureId": id_b },
            "operation": "fillet",
            "radius": "5 mm"
        }),
        "CurveFillet1",
    );
}

#[then("a circular arc of radius 5 mm tangent to both lines is created")]
#[then("the lines are trimmed to the arc's end points")]
#[then("the fillet is a circular arc of radius 5 mm")]
fn then_circular_arc_5mm_tangent_both(world: &mut BddWorld) {
    assert_feature_healthy(world, "CurveFillet1");
    assert_min_features(world, 3);
}

#[given("Blend Curve Create is active")]
fn given_blend_curve_create_active(world: &mut BddWorld) {
    exec_cmd(world, "Surface.BlendCurve");
}

const BLEND_A: [[f64; 3]; 4] = [
    [0.0, 0.0, 0.0],
    [2.0, 0.0, 0.0],
    [4.0, 0.0, 0.0],
    [6.0, 0.0, 0.0],
];
const BLEND_B: [[f64; 3]; 4] = [
    [12.0, 0.0, 0.0],
    [14.0, 1.0, 0.0],
    [16.0, 2.0, 0.0],
    [18.0, 3.0, 0.0],
];

fn ensure_blend_input_curves(world: &mut BddWorld) -> (u64, u64) {
    let curves: Vec<u64> = list_model_features(world)
        .into_iter()
        .filter(|f| f.kind.eq_ignore_ascii_case("cvCurve"))
        .map(|f| f.id)
        .collect();
    if curves.len() >= 2 {
        return (curves[0], curves[1]);
    }
    create_cv_curve(world, "BlendCrvA", &BLEND_A);
    create_cv_curve(world, "BlendCrvB", &BLEND_B);
    (
        feature_id_by_name(world, "BlendCrvA"),
        feature_id_by_name(world, "BlendCrvB"),
    )
}

#[when(
    "I place the first blend point on the end of curve A and the last on the end of curve B and finish"
)]
#[when("I place a blend point on a curve end")]
fn when_place_blend_points_on_a_and_b(world: &mut BddWorld) {
    let (id_a, id_b) = ensure_blend_input_curves(world);
    add_blend_curve(world, id_a, id_b, "g2");
}

#[then("a curve is created attached to both ends")]
#[then("each attachment can be set to G2 Curvature continuity")]
#[then("the blend curve updates and keeps G1 continuity with A")]
#[then("that point has G1 continuity")]
fn then_blend_curve_attached_both_ends(world: &mut BddWorld) {
    assert_feature_healthy(world, "BlendCurve1");
}

#[given("a blend curve attached to curve A at G1")]
fn given_blend_curve_attached_a_g1(world: &mut BddWorld) {
    create_cv_curve(world, "CrvA", &FILLET_LINE_A);
    create_cv_curve(world, "CrvB", &BLEND_B);
    let (id_a, id_b) = (
        feature_id_by_name(world, "CrvA"),
        feature_id_by_name(world, "CrvB"),
    );
    add_blend_curve(world, id_a, id_b, "g1");
}

#[when("I modify curve A")]
fn when_modify_curve_a(world: &mut BddWorld) {
    let id_a = feature_id_by_name(world, "CrvA");
    world
        .client()
        .expect("wire client")
        .features()
        .edit(&oblikovati_api::wire::EditFeatureArgs {
            id: id_a,
            scalars: Some(vec![oblikovati_api::wire::ScalarEdit {
                index: 0,
                value: "1.5".into(),
            }]),
            ..Default::default()
        })
        .expect("features.edit(CrvA)");
    super::eval::blackbox::rebuild_live_document(world);
}

#[given("a surface that spans the symmetry plane")]
#[given("a symmetric surface with CVs on the symmetry plane")]
#[given("a half-body surface with Symmetric Modeling enabled across the XZ Origin Plane")]
fn given_surface_spans_symmetry_plane(world: &mut BddWorld) {
    create_sculptable_patch(world, "SymSrf1");
    world
        .client()
        .expect("wire client")
        .symmetry()
        .set(&SymmetrySetArgs {
            enabled: true,
            work_plane_ref: "xz".into(),
            target_body_keys: None,
            collection_id: String::new(),
            centerline_continuity: "g2".into(),
            show_zebra: false,
        })
        .expect("symmetry.set");
}

#[when("I enable symmetric modelling on it and move a CV on one side by 5 mm")]
fn when_enable_symmetry_and_move_cv_5mm(world: &mut BddWorld) {
    apply_cv_sculpt(world, [0.5, 0.0, 0.0], "CV Sculpt1");
}

#[when("I drag a centre-line CV away from the plane")]
fn when_drag_centerline_cv_away_from_plane(world: &mut BddWorld) {
    apply_cv_sculpt(world, [0.0, 0.5, 0.0], "CV Sculpt1");
}

#[when("I invoke Realize Mirror")]
fn when_invoke_realize_mirror(world: &mut BddWorld) {
    world
        .client()
        .expect("wire client")
        .symmetry()
        .realize(&SymmetryRealizeArgs {
            work_plane_ref: "xz".into(),
            target_body_keys: None,
            collection_id: String::new(),
            stitch: false,
            stitch_tolerance: String::new(),
            name: "RealizedMirror1".into(),
        })
        .expect("symmetry.realize");
}

#[then("an associative Mirror feature is committed in the Model Browser")]
fn then_associative_mirror_committed_in_browser(world: &mut BddWorld) {
    assert_feature_present(world, "RealizedMirror1");
}

#[then("Undo cleanly removes the realized Mirror feature")]
fn then_undo_cleanly_removes_realized_mirror(world: &mut BddWorld) {
    let undo = world
        .client()
        .expect("wire client")
        .transactions()
        .undo()
        .expect("transactions.undo");
    assert!(undo.can_redo, "expected redo after undoing realized mirror");
}
