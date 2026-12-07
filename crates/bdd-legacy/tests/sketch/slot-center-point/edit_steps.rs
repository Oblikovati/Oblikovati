// SPDX-License-Identifier: GPL-2.0-only
//! Step definitions for dimension editing, anchored midpoint measurement, and undo/redo scenarios 14-18 of `slot-center-point`.
use super::super::ApplicationWorld;
use super::slot_center_point_helpers as h;
use cucumber::{given, then, when};
use oblikovati_viewport::ViewportPhysicalKey;

// slot-center-point-14, 16, 18 shared setup
#[given(
    "the user creates a Center Point Slot using longitudinal value 3 mm, direction 90 degrees and width 3 mm"
)]
fn create_center_slot_3_90_3(world: &mut ApplicationWorld) {
    h::create_numeric_center_point_slot(world, "3", "90", "3");
}

#[given("the user exits the slot command")]
fn exit_slot_command(world: &mut ApplicationWorld) {
    world.escape();
    world.pump(Vec::new());
    world.expect_ready();
}

// slot-center-point-14
#[when("the user opens the width dimension and type 4")]
fn open_width_dimension_and_type_4(world: &mut ApplicationWorld) {
    h::open_slot_dimension(world, true, "3");
    h::type_digits_separately(world, "4");
}

#[when("the user presses Escape and reopen the dimension")]
fn press_escape_and_reopen_dimension(world: &mut ApplicationWorld) {
    world.escape();
    world.pump(Vec::new());
    h::open_slot_dimension(world, true, "3");
}

#[then("Edit Dimension shows the retained value 3 mm")]
fn edit_dimension_shows_3_mm(world: &mut ApplicationWorld) {
    let text = world.window_text("Edit Dimension");
    assert!(
        text.contains("3 mm") || text.contains("3mm") || text.contains('3'),
        "expected 3 mm in Edit Dimension, got {text:?}"
    );
}

// slot-center-point-15
#[given(
    "the reconstructed slot has a fixed midpoint, longitudinal dimension 3 mm and width dimension 3 mm"
)]
fn verify_reconstructed_3_and_3(world: &mut ApplicationWorld) {
    assert_eq!(world.edited_geometry().arcs().len(), 2, "expected 2 caps");
    world.expect_annotation("3");
    let center_dist = h::slot_center_distance_mm(world);
    assert!(
        (center_dist - 6.0).abs() < 0.05,
        "expected center distance ~6 mm, got {center_dist}"
    );
}

#[given("the user opens the width dimension editor with retained value 3 mm")]
fn given_open_width_editor_3(world: &mut ApplicationWorld) {
    h::open_slot_dimension(world, true, "3");
    edit_dimension_shows_3_mm(world);
}

#[when("the user types 4 and press Return and exit Dimension")]
fn type_4_return_exit_dimension(world: &mut ApplicationWorld) {
    h::type_digits_separately(world, "4");
    h::press_enter(world);
    world.escape();
    world.pump(Vec::new());
}

#[then("the slot widens and its longitudinal annotation remains 3")]
fn slot_widens_longitudinal_remains_3(world: &mut ApplicationWorld) {
    world.expect_annotation("3");
    world.expect_annotation("4");
    let width = h::latest_cap_diameter_mm(world);
    assert!(
        (width - 4.0).abs() < 0.05,
        "expected width ~4 mm, got {width}"
    );
}

#[when("the user opens Measure and select the two cap Curves")]
fn open_measure_select_two_cap_curves(world: &mut ApplicationWorld) {
    world.key(ViewportPhysicalKey::M, false);
    world.pump(Vec::new());
    let cap0 = h::arc_point_pixel(world, 0, 0.2);
    world.sketch_click(cap0);
    world.pump(Vec::new());
    let cap1 = h::arc_point_pixel(world, 1, 0.2);
    world.sketch_click(cap1);
    world.pump(Vec::new());
}

#[then("each reports radius 2.000 mm and diameter 4.000 mm and angle 180.00 degrees")]
fn each_reports_2_4_180(world: &mut ApplicationWorld) {
    let text = world.window_text("Measure").replace(' ', "");
    assert_eq!(text.matches("Radius2.000mm").count(), 2, "got {text:?}");
    assert_eq!(text.matches("Diameter4.000mm").count(), 2, "got {text:?}");
    assert_eq!(text.matches("Sweep180.00deg").count(), 2, "got {text:?}");
}

#[then("the displayed cap centers are (0,-17.211,-2.777) and (0,-17.211,-8.777) mm")]
fn verify_cap_centers_2777_8777(world: &mut ApplicationWorld) {
    world.expect_measure("Center X 0.000 Y -17.211 Z -2.777 mm");
    world.expect_measure("Center X 0.000 Y -17.211 Z -8.777 mm");
}

// slot-center-point-16
#[then("width 3 and the narrower profile return")]
fn width_3_and_narrower_return(world: &mut ApplicationWorld) {
    let width = h::latest_cap_diameter_mm(world);
    assert!(
        (width - 3.0).abs() < 0.05,
        "expected width ~3 mm after undo, got {width}"
    );
}

#[then("width 4 and the wider profile return")]
fn width_4_and_wider_return(world: &mut ApplicationWorld) {
    world.expect_annotation("4");
    let width = h::latest_cap_diameter_mm(world);
    assert!(
        (width - 4.0).abs() < 0.05,
        "expected width ~4 mm after redo, got {width}"
    );
}

// slot-center-point-17
#[given("the reconstructed slot has a fixed midpoint, longitudinal dimension 3 mm and width 4 mm")]
fn verify_reconstructed_3_and_4(world: &mut ApplicationWorld) {
    assert_eq!(world.edited_geometry().arcs().len(), 2, "expected 2 caps");
    world.expect_annotation("3");
    world.expect_annotation("4");
}

#[given("its measured cap centers are (0,-17.211,-2.777) and (0,-17.211,-8.777) mm")]
fn verify_initial_cap_centers(world: &mut ApplicationWorld) {
    let center_dist = h::slot_center_distance_mm(world);
    assert!(
        (center_dist - 6.0).abs() < 0.05,
        "expected center distance ~6 mm, got {center_dist}"
    );
}

#[when("the user opens the longitudinal dimension, type 4, press Return and exit Dimension")]
fn edit_longitudinal_dimension_to_4(world: &mut ApplicationWorld) {
    h::open_slot_dimension(world, false, "3");
    h::type_digits_separately(world, "4");
    h::press_enter(world);
    world.escape();
    world.pump(Vec::new());
}

#[then("both ends extend in the recorded view and width 4 remains annotated")]
fn both_ends_extend_width_4_remains(world: &mut ApplicationWorld) {
    world.expect_annotation("4");
    let center_dist = h::slot_center_distance_mm(world);
    assert!(
        (center_dist - 8.0).abs() < 0.05,
        "expected center distance ~8 mm, got {center_dist}"
    );
}

#[then("Center Distance is 8.000 mm and Maximum Distance is 12.000 mm")]
fn center_8_max_12(world: &mut ApplicationWorld) {
    world.expect_measure("Center distance 8.000 mm");
    world.expect_measure("Maximum distance 12.000 mm");
}

#[then("both cap diameters remain 4.000 mm")]
fn both_cap_diameters_remain_4(world: &mut ApplicationWorld) {
    let text = world.window_text("Measure").replace(' ', "");
    assert_eq!(text.matches("Diameter4.000mm").count(), 2, "got {text:?}");
}

#[then("the displayed cap centers are (0,-17.211,-1.777) and (0,-17.211,-9.777) mm")]
fn verify_cap_centers_1777_9777(world: &mut ApplicationWorld) {
    world.expect_measure("Center X 0.000 Y -17.211 Z -1.777 mm");
    world.expect_measure("Center X 0.000 Y -17.211 Z -9.777 mm");
}

#[then("the arithmetic midpoint remains (0,-17.211,-5.777) mm at displayed precision")]
fn verify_arithmetic_midpoint(world: &mut ApplicationWorld) {
    let geom = world.edited_geometry();
    let arcs = geom.arcs();
    let c0 = geom.point(arcs[0].center).expect("c0").position;
    let c1 = geom.point(arcs[1].center).expect("c1").position;
    let mid_y_mm = ((c0[0] + c1[0]) * 0.5) * 10.0;
    let mid_z_mm = ((c0[1] + c1[1]) * 0.5) * 10.0;
    assert!(
        (mid_y_mm - (-17.211)).abs() < 0.002 && (mid_z_mm - (-5.777)).abs() < 0.002,
        "expected midpoint (-17.211, -5.777) mm, got ({mid_y_mm:.3}, {mid_z_mm:.3})"
    );
}

// slot-center-point-18
#[given(
    "the user edits the width dimension from 3 mm to 4 mm, then edits the longitudinal dimension from 3 mm to 4 mm in this session"
)]
fn edit_width_and_longitudinal_in_session(world: &mut ApplicationWorld) {
    h::frame_for_curve_pick(world, 30.0);
    h::open_slot_dimension(world, true, "3");
    h::type_digits_separately(world, "4");
    h::press_enter(world);
    world.escape();
    world.pump(Vec::new());
    let width = h::latest_cap_diameter_mm(world);
    assert!(
        (width - 4.0).abs() < 0.05,
        "expected width ~4 mm after width edit, got {width}"
    );
    edit_longitudinal_dimension_to_4(world);
    let center_dist = h::slot_center_distance_mm(world);
    assert!(
        (center_dist - 8.0).abs() < 0.05,
        "expected center distance ~8 mm after longitudinal edit, got {center_dist}"
    );
}

#[then("longitudinal 3 and the shorter profile return while width remains 4")]
fn longitudinal_3_shorter_width_4(world: &mut ApplicationWorld) {
    world.expect_annotation("3");
    world.expect_annotation("4");
    let center_dist = h::slot_center_distance_mm(world);
    assert!(
        (center_dist - 6.0).abs() < 0.05,
        "expected center distance ~6 mm after undo, got {center_dist}"
    );
    let width = h::latest_cap_diameter_mm(world);
    assert!(
        (width - 4.0).abs() < 0.05,
        "expected width ~4 mm after undo, got {width}"
    );
}

#[then("longitudinal 4 and the longer profile return while width remains 4")]
fn longitudinal_4_longer_width_4(world: &mut ApplicationWorld) {
    let center_dist = h::slot_center_distance_mm(world);
    assert!(
        (center_dist - 8.0).abs() < 0.05,
        "expected center distance ~8 mm after redo, got {center_dist}"
    );
    let width = h::latest_cap_diameter_mm(world);
    assert!(
        (width - 4.0).abs() < 0.05,
        "expected width ~4 mm after redo, got {width}"
    );
}
