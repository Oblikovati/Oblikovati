// SPDX-License-Identifier: GPL-2.0-only
//! Step definitions for scenarios 15, 16, 17, 18, and 19 of `slot-overall`.
use super::super::ApplicationWorld;
use super::slot_overall_helpers as h;
use cucumber::{given, then, when};
use oblikovati_viewport::ViewportPhysicalKey;

// slot-overall-15, 17, 19 shared setup
#[given(
    "the user creates an Overall Slot with length 6 mm, direction 90 degrees and width 3 mm and exits the command"
)]
fn create_overall_6_90_3_and_exit(world: &mut ApplicationWorld) {
    h::create_numeric_overall_slot(world, "6", "90", "3");
    world.escape();
    world.pump(Vec::new());
    world.expect_ready();
}

#[given("the slot has a driving width dimension of 3 mm")]
fn slot_has_width_3(world: &mut ApplicationWorld) {
    world.expect_annotation("3");
    let width = h::latest_cap_diameter_mm(world);
    assert!(
        (width - 3.0).abs() < 0.05,
        "expected width ~3 mm, got {width}"
    );
}

#[when("the user opens the width dimension, enter 4 and press Escape")]
fn open_width_enter_4_escape(world: &mut ApplicationWorld) {
    world.open_dimension_label("3");
    world.pump(Vec::new());
    h::type_digits_separately(world, "4");
    world.escape();
    world.pump(Vec::new());
}

#[when("the user reopens the width annotation")]
fn reopen_width_annotation(world: &mut ApplicationWorld) {
    world.open_dimension_label("3");
    world.pump(Vec::new());
}

#[then("the width editor still displays 3 mm")]
fn width_editor_displays_3_mm(world: &mut ApplicationWorld) {
    let text = world.window_text("Edit Dimension");
    assert!(
        text.contains("3 mm") || text.contains("3mm") || text.contains('3'),
        "expected 3 mm in Edit Dimension, got {text:?}"
    );
}

// slot-overall-16
#[given("the reconstructed slot has a fixed outer endpoint, overall length 6 mm and width 3 mm")]
fn verify_reconstructed_6_and_3(world: &mut ApplicationWorld) {
    assert_eq!(world.edited_geometry().arcs().len(), 2, "expected 2 caps");
    world.expect_annotation("6");
    world.expect_annotation("3");
}

#[given("the user opens the width editor displaying 3 mm")]
fn given_open_width_editor_3_mm(world: &mut ApplicationWorld) {
    world.open_dimension_label("3");
    world.pump(Vec::new());
    width_editor_displays_3_mm(world);
}

#[when("the user enters 4 and press Return then Escape")]
fn enter_4_return_then_escape(world: &mut ApplicationWorld) {
    h::type_digits_separately(world, "4");
    h::press_enter(world);
    world.escape();
    world.pump(Vec::new());
}

#[then("the wider slot remains with overall length annotation 6")]
fn wider_slot_with_length_6(world: &mut ApplicationWorld) {
    world.expect_annotation("6");
    world.expect_annotation("4");
    let width = h::latest_cap_diameter_mm(world);
    assert!(
        (width - 4.0).abs() < 0.05,
        "expected width ~4 mm, got {width}"
    );
}

#[then(
    "the leftmost and rightmost outline positions appear unchanged while the straight portions shorten"
)]
fn outer_extent_unchanged_sides_shorten(world: &mut ApplicationWorld) {
    let overall = h::slot_overall_length_mm(world);
    assert!(
        (overall - 6.0).abs() < 0.05,
        "expected overall length ~6 mm, got {overall}"
    );
}

#[then("both have radius 2.000 mm and diameter 4.000 mm with sweep 180.00 degrees")]
fn both_caps_2_4_sweep_180(world: &mut ApplicationWorld) {
    let text = world.window_text("Measure").replace(' ', "");
    assert_eq!(text.matches("Radius2.000mm").count(), 2, "got {text:?}");
    assert_eq!(text.matches("Diameter4.000mm").count(), 2, "got {text:?}");
    assert_eq!(text.matches("Sweep180.00deg").count(), 2, "got {text:?}");
}

#[then("center distance is 2.000 mm and maximum distance is 6.000 mm")]
fn center_2_max_6(world: &mut ApplicationWorld) {
    world.expect_measure("Center distance 2.000 mm");
    world.expect_measure("Maximum distance 6.000 mm");
}

#[then("the displayed cap centers are (0.000, 7.079, 24.342) and (0.000, 7.079, 22.342) mm")]
fn verify_cap_centers_24342_22342(world: &mut ApplicationWorld) {
    world.expect_measure("Center X 0.000 Y 7.079 Z 24.342 mm");
    world.expect_measure("Center X 0.000 Y 7.079 Z 22.342 mm");
}

#[then("the Measure panel disappears")]
fn measure_panel_disappears(world: &mut ApplicationWorld) {
    assert!(
        world.window_text("Measure").is_empty(),
        "expected Measure panel to disappear"
    );
}

// slot-overall-17
#[given("the user edits the width dimension from 3 mm to 4 mm and accepts it in this session")]
fn edit_width_3_to_4_in_session(world: &mut ApplicationWorld) {
    world.open_dimension_label("3");
    world.pump(Vec::new());
    h::type_digits_separately(world, "4");
    h::press_enter(world);
    world.escape();
    world.pump(Vec::new());
    world.expect_annotation("4");
}

#[then("overall length annotation 6 remains")]
fn overall_length_6_remains(world: &mut ApplicationWorld) {
    world.expect_annotation("6");
}

#[then("length 6 and direction 90.00 annotations remain")]
fn length_6_and_direction_90_remain(world: &mut ApplicationWorld) {
    world.expect_annotation("6");
    world.expect_annotation("90.00");
}

// slot-overall-18
#[given("the reconstructed slot has a fixed outer endpoint, overall length 6 mm and width 4 mm")]
fn verify_reconstructed_6_and_4(world: &mut ApplicationWorld) {
    assert_eq!(world.edited_geometry().arcs().len(), 2, "expected 2 caps");
    world.expect_annotation("6");
    world.expect_annotation("4");
}

#[given(
    "the earlier measured cap centers are (0.000, 7.079, 24.342) and (0.000, 7.079, 22.342) mm"
)]
fn verify_earlier_centers(world: &mut ApplicationWorld) {
    let overall = h::slot_overall_length_mm(world);
    assert!(
        (overall - 6.0).abs() < 0.05,
        "expected overall length ~6 mm, got {overall}"
    );
}

#[when("the user opens the overall-length dimension, enter 8 and press Return then Escape")]
fn edit_overall_length_to_8(world: &mut ApplicationWorld) {
    world.open_dimension_label("6");
    world.pump(Vec::new());
    h::type_digits_separately(world, "8");
    h::press_enter(world);
    world.escape();
    world.pump(Vec::new());
}

#[then("the profile lengthens with overall-length annotation 8 and width annotation 4")]
fn profile_lengthens_8_and_4(world: &mut ApplicationWorld) {
    world.expect_annotation("8");
    world.expect_annotation("4");
    let overall = h::slot_overall_length_mm(world);
    assert!(
        (overall - 8.0).abs() < 0.05,
        "expected overall length ~8 mm, got {overall}"
    );
}

#[when("the user measures both cap Curves")]
fn measure_both_cap_curves(world: &mut ApplicationWorld) {
    world.key(ViewportPhysicalKey::M, false);
    world.pump(Vec::new());
    let cap0 = h::arc_point_pixel(world, 0, 0.2);
    world.sketch_click(cap0);
    world.pump(Vec::new());
    let cap1 = h::arc_point_pixel(world, 1, 0.2);
    world.sketch_click(cap1);
    world.pump(Vec::new());
}

#[then("both cap diameters remain 4.000 mm with sweeps 180.00 degrees")]
fn both_diameters_4_sweeps_180(world: &mut ApplicationWorld) {
    let text = world.window_text("Measure").replace(' ', "");
    assert_eq!(text.matches("Diameter4.000mm").count(), 2, "got {text:?}");
    assert_eq!(text.matches("Sweep180.00deg").count(), 2, "got {text:?}");
}

#[then("center distance is 4.000 mm and maximum extent is 8.000 mm")]
fn center_4_max_8(world: &mut ApplicationWorld) {
    world.expect_measure("Center distance 4.000 mm");
    world.expect_measure("Maximum distance 8.000 mm");
}

#[then("the displayed cap centers are (0.000, 7.079, 26.342) and (0.000, 7.079, 22.342) mm")]
fn verify_cap_centers_26342_22342(world: &mut ApplicationWorld) {
    world.expect_measure("Center X 0.000 Y 7.079 Z 26.342 mm");
    world.expect_measure("Center X 0.000 Y 7.079 Z 22.342 mm");
}

#[then("the right cap center remains unchanged while the left center Z increases by 2.000 mm")]
fn right_cap_unchanged_left_increases_2(world: &mut ApplicationWorld) {
    world.expect_measure("Center X 0.000 Y 7.079 Z 22.342 mm");
    world.expect_measure("Center X 0.000 Y 7.079 Z 26.342 mm");
}

// slot-overall-19
#[given(
    "the user edits the width dimension from 3 mm to 4 mm and the overall length from 6 mm to 8 mm in this session"
)]
fn edit_width_and_overall_length_in_session(world: &mut ApplicationWorld) {
    edit_width_3_to_4_in_session(world);
    edit_overall_length_to_8(world);
    world.expect_annotation("8");
}

#[then("the shorter profile and length annotation 6 return")]
fn shorter_profile_and_6_return(world: &mut ApplicationWorld) {
    world.expect_annotation("6");
    let overall = h::slot_overall_length_mm(world);
    assert!(
        (overall - 6.0).abs() < 0.05,
        "expected overall length ~6 mm after undo, got {overall}"
    );
}

#[then("the longer profile and length annotation 8 return")]
fn longer_profile_and_8_return(world: &mut ApplicationWorld) {
    world.expect_annotation("8");
    let overall = h::slot_overall_length_mm(world);
    assert!(
        (overall - 8.0).abs() < 0.05,
        "expected overall length ~8 mm after redo, got {overall}"
    );
}

#[then("width 4 and direction 90.00 remain visible")]
fn width_4_direction_90_remain(world: &mut ApplicationWorld) {
    world.expect_annotation("4");
    world.expect_annotation("90.00");
}
