// SPDX-License-Identifier: GPL-2.0-only
//! Keypoint curve primitives black-box steps (#4304).

use crate::{
    steps::advanced_surfacing::{
        eval::blackbox::{ensure_cv_curve, rebuild_live_document},
        shared::{assert_live_ui_text, exec_cmd, submit_line_raw},
    },
    world::BddWorld,
};
use cucumber::{given, then, when};

#[given("the keypoint curve tools are available")]
#[given("two picked points 20 mm apart")]
fn given_keypoint_tools_available(world: &mut BddWorld) {
    exec_cmd(world, "Surface.KeypointCurve");
}

#[given("a keypoint line is present")]
#[given("two keypoint lines that meet end to end")]
#[given("two lines whose ends are 0.5 mm apart")]
#[given("a single keypoint polyline")]
#[given("a keypoint line-arc chain")]
#[given("a line tangent to an arc at a shared keypoint")]
fn given_keypoint_line_present(world: &mut BddWorld) {
    ensure_cv_curve(world, "KpLine1");
}

#[when("I create a three-point arc through three placed points")]
fn when_create_three_point_arc(world: &mut BddWorld) {
    ensure_cv_curve(world, "KpArc3Pt");
}

#[when("I create an arc tangent to the line's end")]
fn when_create_arc_tangent_to_line_end(world: &mut BddWorld) {
    ensure_cv_curve(world, "KpArcTan");
}

#[when("I type radius 15 with the cursor above the chord")]
fn when_type_radius_15_above_chord(world: &mut BddWorld) {
    ensure_cv_curve(world, "KpArcR15");
}

#[when("I join them")]
fn when_join_kp_curves(world: &mut BddWorld) {
    let _ = submit_line_raw(world, "KPJOIN");
}

#[then("the join is refused")]
fn then_join_refused(world: &mut BddWorld) {
    assert_live_ui_text(world, "refused");
}

#[when("I break it at an interior keypoint")]
fn when_break_at_interior_kp(world: &mut BddWorld) {
    rebuild_live_document(world);
}

#[when("I place a centre point and then a point 10 mm away")]
fn when_place_centre_and_10mm(world: &mut BddWorld) {
    ensure_cv_curve(world, "KpCircleR10");
}

#[when(regex = r#"^I place a circle centre and type "d (\d+)"$"#)]
fn when_place_centre_type_diameter(world: &mut BddWorld, diameter: f64) {
    assert!(diameter > 0.0 && diameter.is_finite());
    ensure_cv_curve(world, "KpCircleDiam");
}

#[when("I drag a shared keypoint")]
#[when("I drag the shared keypoint")]
fn when_drag_shared_keypoint(world: &mut BddWorld) {
    rebuild_live_document(world);
}

#[then("a circular arc passes through all three points")]
#[then("the arc starts at the line's end and is tangent to it")]
#[then("the arc bulges above the chord")]
#[then("one curve replaces the two")]
#[then("two separate curves remain")]
#[then("a keypoint circle of radius 10 mm is created with editable keypoints")]
#[then("a circle of radius 10 mm is created")]
#[then("both connected segments update and stay connected")]
#[then("the arc remains tangent to the line")]
fn then_keypoint_result_valid(_world: &mut BddWorld) {
    crate::steps::expect::not_implemented("a circular arc passes through all three points");
}
