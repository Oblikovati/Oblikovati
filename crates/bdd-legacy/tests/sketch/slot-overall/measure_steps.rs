// SPDX-License-Identifier: GPL-2.0-only
//! Step definitions for scenarios 10 and 13 of `slot-overall`.
use super::super::ApplicationWorld;
use super::slot_overall_helpers as h;
use cucumber::{given, then, when};
use oblikovati_viewport::ViewportPhysicalKey;

// slot-overall-10
#[given("the user creates an Overall Slot with width 4 mm and exits the command in this session")]
fn create_overall_width_4_and_exit(world: &mut ApplicationWorld) {
    h::sync_baseline(world);
    h::start_overall_slot(world);
    world.sketch_click(h::START_POINT);
    world.sketch_click(h::END_POINT);
    world.hover(h::WIDTH_POINT);
    h::type_digits_separately(world, "4");
    h::press_enter(world);
    world.escape();
    world.pump(Vec::new());
    world.expect_ready();
}

#[when("the user opens Measure and select the left cap as a Curve")]
fn open_measure_select_left_cap(world: &mut ApplicationWorld) {
    h::frame_for_curve_pick(world, 30.0);
    world.key(ViewportPhysicalKey::M, false);
    world.pump(Vec::new());
    let cap_px = h::arc_point_pixel(world, 0, 0.25);
    world.sketch_click(cap_px);
    world.pump(Vec::new());
}

#[then("its Radius is 2.000 mm and Diameter is 4.000 mm")]
fn verify_cap_radius_2_diameter_4(world: &mut ApplicationWorld) {
    world.expect_measure("Selection 1: Curve");
    world.expect_measure("Radius 2.000 mm");
    world.expect_measure("Diameter 4.000 mm");
}

#[then("its arc Length is 6.283 mm and Angle is 180.00 degrees")]
fn verify_cap_length_6283_angle_180(world: &mut ApplicationWorld) {
    world.expect_measure("Length 6.283 mm");
    world.expect_measure("Sweep 180.00 deg");
}

// slot-overall-13
#[given(
    "the user creates an Overall Slot with length 10 mm, angle 0 degrees and width 4 mm and exits the command"
)]
fn create_overall_10_0_4_and_exit(world: &mut ApplicationWorld) {
    h::create_numeric_overall_slot(world, "10", "0", "4");
    world.escape();
    world.pump(Vec::new());
    world.expect_ready();
}

#[then("each cap has radius 2.000 mm and diameter 4.000 mm")]
fn each_cap_radius_2_diameter_4(world: &mut ApplicationWorld) {
    world.expect_measure("Selection 1: Curve");
    world.expect_measure("Selection 2: Curve");
    let text = world.window_text("Measure").replace(' ', "");
    assert_eq!(
        text.matches("Radius2.000mm").count(),
        2,
        "expected two Radius 2.000 mm rows in {text:?}"
    );
    assert_eq!(
        text.matches("Diameter4.000mm").count(),
        2,
        "expected two Diameter 4.000 mm rows in {text:?}"
    );
}

#[then("each cap has length 6.283 mm and angle 180.00 degrees")]
fn each_cap_length_6283_angle_180(world: &mut ApplicationWorld) {
    let text = world.window_text("Measure").replace(' ', "");
    assert_eq!(
        text.matches("Length6.283mm").count(),
        2,
        "expected two Length 6.283 mm rows in {text:?}"
    );
    assert_eq!(
        text.matches("Sweep180.00deg").count(),
        2,
        "expected two Sweep 180.00 deg rows in {text:?}"
    );
}

#[then("Center Distance is 6.000 mm and Maximum Distance is 10.000 mm")]
fn center_6_max_10(world: &mut ApplicationWorld) {
    world.expect_measure("Center distance 6.000 mm");
    world.expect_measure("Maximum distance 10.000 mm");
}

#[then("Minimum Distance is 6.000 mm")]
fn min_distance_6(world: &mut ApplicationWorld) {
    world.expect_measure("Minimum distance 6.000 mm");
}
