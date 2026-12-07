// SPDX-License-Identifier: GPL-2.0-only
//! Step definitions for Measure verification scenarios 09 and 11 of `slot-center-point`.
use super::super::ApplicationWorld;
use super::slot_center_point_helpers as h;
use cucumber::{given, then, when};
use oblikovati_viewport::ViewportPhysicalKey;

// slot-center-point-09
#[given(
    "the user creates a Center Point Slot using an oblique axis and width 4 mm in this session"
)]
fn create_oblique_center_slot_width_4(world: &mut ApplicationWorld) {
    h::sync_baseline(world);
    h::start_center_point_slot(world);
    world.sketch_click(h::CENTER_POINT);
    world.sketch_click(h::SECOND_POINT);
    world.hover(h::WIDTH_POINT);
    h::type_digits_separately(world, "4");
    h::press_enter(world);
    world.escape();
    world.pump(Vec::new());
    world.expect_ready();
}

#[given("the user undoes and redoes the slot creation")]
fn undo_and_redo_slot_creation(world: &mut ApplicationWorld) {
    world.undo();
    h::assert_no_slot_present(world);
    world.redo();
    h::assert_slot_present(world);
}

#[when("the user opens Measure and select its cap as a Curve away from point snaps")]
fn open_measure_select_cap_away_from_snaps(world: &mut ApplicationWorld) {
    h::frame_for_curve_pick(world, 30.0);
    world.key(ViewportPhysicalKey::M, false);
    world.pump(Vec::new());
    let cap_px = h::arc_point_pixel(world, 0, 0.25);
    world.sketch_click(cap_px);
    world.pump(Vec::new());
}

// slot-center-point-11
#[then("each cap reports radius 2.000 mm and diameter 4.000 mm")]
fn each_cap_reports_radius_2_diameter_4(world: &mut ApplicationWorld) {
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

#[then("Center Distance is 20.000 mm and Maximum Distance is 24.000 mm")]
fn center_20_max_24(world: &mut ApplicationWorld) {
    world.expect_measure("Center distance 20.000 mm");
    world.expect_measure("Maximum distance 24.000 mm");
}

#[then("Minimum Distance is 20.000 mm")]
fn min_distance_20(world: &mut ApplicationWorld) {
    world.expect_measure("Minimum distance 20.000 mm");
}

#[then("each cap reports an arc length of 6.283 mm and angle of 180.00 degrees")]
fn each_cap_reports_length_6283_angle_180(world: &mut ApplicationWorld) {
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
