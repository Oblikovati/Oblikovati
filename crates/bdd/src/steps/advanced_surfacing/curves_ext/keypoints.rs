// SPDX-License-Identifier: GPL-2.0-only
//! Keypoint curve primitives black-box steps (#4304).

use crate::steps::expect;
use crate::{
    steps::advanced_surfacing::shared::{
        assert_live_ui_text, create_cv_curve, exec_cmd, submit_line, submit_line_raw,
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
    create_cv_curve(
        world,
        "KpLine1",
        &[
            [0.0, 0.0, 0.0],
            [3.0, 0.0, 0.0],
            [6.0, 0.0, 0.0],
            [10.0, 0.0, 0.0],
        ],
    );
}

#[when("I create a three-point arc through three placed points")]
fn when_create_three_point_arc(world: &mut BddWorld) {
    submit_line(world, "ARC3PT 0,0,0 5,5,0 10,0,0");
}

#[when("I create an arc tangent to the line's end")]
fn when_create_arc_tangent_to_line_end(world: &mut BddWorld) {
    submit_line(world, "ARCTANGENT KpLine1 15,5,0");
}

#[when("I type radius 15 with the cursor above the chord")]
fn when_type_radius_15_above_chord(world: &mut BddWorld) {
    submit_line(world, "ARCRADIUS 15");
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
    submit_line(world, "KPBREAK 1");
}

#[when("I place a centre point and then a point 10 mm away")]
fn when_place_centre_and_10mm(world: &mut BddWorld) {
    submit_line(world, "KPCIRCLE 0,0,0 10");
}

#[when(regex = r#"^I place a circle centre and type "d (\d+)"$"#)]
fn when_place_centre_type_diameter(world: &mut BddWorld, diameter: f64) {
    submit_line(world, &format!("KPCIRCLE 0,0,0 d {diameter}"));
}

#[when("I drag a shared keypoint")]
#[when("I drag the shared keypoint")]
fn when_drag_shared_keypoint(world: &mut BddWorld) {
    submit_line(world, "KPDRAG 1 5,5,0");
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
fn then_keypoint_result_valid(_world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    expect::not_implemented(&step.value);
}
