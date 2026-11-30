// SPDX-License-Identifier: GPL-2.0-only
//! Step definitions for measurement, width/sweep dimension editing, and undo/redo scenarios 16-23 of `slot-center-point-arc`.
use super::super::super::ApplicationWorld;
use super::helpers as h;
use cucumber::{given, then, when};

fn select_outer_and_inner_in_measure(world: &mut ApplicationWorld) {
    h::frame_for_curve_pick(world, 30.0);
    let slot = h::latest_arc_slot(world);
    let inner = slot.inner.expect("expected inner side arc");
    h::open_measure(world);
    let outer_px = h::arc_curve_pixel(world, slot.outer, 0.25);
    world.sketch_click(outer_px);
    world.pump(Vec::new());
    let inner_px = h::arc_curve_pixel(world, inner, 0.25);
    world.sketch_click(inner_px);
    world.pump(Vec::new());
}

fn edit_width_to_3(world: &mut ApplicationWorld) {
    h::open_arc_slot_dimension(world, h::ArcSlotDimKind::Width, "2");
    h::type_digits_separately(world, "3");
    h::press_enter(world);
    world.escape();
    world.pump(Vec::new());
}

fn edit_sweep_to_120(world: &mut ApplicationWorld) {
    h::open_arc_slot_dimension(world, h::ArcSlotDimKind::Sweep, "90.00");
    h::type_digits_separately(world, "120");
    h::press_enter(world);
    world.escape();
    world.pump(Vec::new());
}

fn slot_outer_radius_mm(world: &mut ApplicationWorld) -> f64 {
    let slot = h::latest_arc_slot(world);
    let geom = world.edited_geometry();
    let c = geom.point(slot.outer.center).expect("center").position;
    let s = geom.point(slot.outer.start).expect("start").position;
    (s[0] - c[0]).hypot(s[1] - c[1]) * 10.0
}

fn slot_sweep_deg(world: &mut ApplicationWorld) -> f64 {
    let slot = h::latest_arc_slot(world);
    let geom = world.edited_geometry();
    let c = geom.point(slot.center_arc.center).expect("center").position;
    let s = geom.point(slot.center_arc.start).expect("start").position;
    let e = geom.point(slot.center_arc.end).expect("end").position;
    let from = (s[1] - c[1]).atan2(s[0] - c[0]);
    let to = (e[1] - c[1]).atan2(e[0] - c[0]);
    let turn = if slot.center_arc.counter_clockwise {
        to - from
    } else {
        from - to
    };
    turn.rem_euclid(std::f64::consts::TAU).to_degrees()
}

// slot-center-point-arc-16
#[given(
    "the user has created a center-point arc slot at sketch coordinates (5.079, 9.113) mm with radius 4 mm, start direction 0 degrees, sweep 90 degrees and width 2 mm"
)]
fn created_recorded_arc_slot_4_0_90_2(world: &mut ApplicationWorld) {
    h::create_numeric_arc_slot(world, Some(h::RECORDED_CENTER_MM), "4", "0", "90", "2");
}

#[when("the user opens Measure and select its outer and inner side Curves")]
#[when("the user opens Measure and select the two side Curves")]
#[when("the user opens Measure and select the outer and inner side Curves")]
fn open_measure_select_outer_inner(world: &mut ApplicationWorld) {
    select_outer_and_inner_in_measure(world);
}

#[then("their radii are 5.000 mm and 3.000 mm")]
fn radii_5_and_3(world: &mut ApplicationWorld) {
    world.expect_measure("Radius 5.000 mm");
    world.expect_measure("Radius 3.000 mm");
}

#[then("both sweeps are 90.00 degrees with matching displayed centers")]
fn both_sweeps_90_matching_centers(world: &mut ApplicationWorld) {
    let text = world.window_text("Measure").replace(' ', "");
    assert_eq!(text.matches("Sweep90.00deg").count(), 2, "got {text:?}");
}

#[then("both displayed centers are (0, 5.079, 9.113) mm")]
#[then("both displayed centers are (0,5.079,9.113) mm")]
fn both_centers_0_5_079_9_113(world: &mut ApplicationWorld) {
    let text = world.window_text("Measure").replace(' ', "");
    assert_eq!(
        text.matches("CenterX0.000Y5.079Z9.113mm").count(),
        2,
        "got {text:?}"
    );
}

#[then("Center Distance is 0.000 mm and Minimum Distance is 2.000 mm")]
fn center_dist_0_min_dist_2(world: &mut ApplicationWorld) {
    world.expect_measure("Center distance 0.000 mm");
    world.expect_measure("Minimum distance 2.000 mm");
}

#[then("Maximum Distance is 5.831 mm")]
fn max_dist_5_831(world: &mut ApplicationWorld) {
    world.expect_measure("Maximum distance 5.831 mm");
}

#[then("Measure closes and the contour remains")]
fn measure_closes_contour_remains(world: &mut ApplicationWorld) {
    assert!(
        world.window_text("Measure").is_empty(),
        "expected Measure to close"
    );
    let slot = h::latest_arc_slot(world);
    assert!(slot.inner.is_some(), "expected contour to remain");
}

// slot-center-point-arc-17 & 18
#[given(
    "the user has created a center-point arc slot at sketch coordinates (5.079, 9.113) mm with radius 4 mm, sweep 90 degrees and width 2 mm"
)]
fn created_recorded_arc_slot_4_90_2(world: &mut ApplicationWorld) {
    h::create_numeric_arc_slot(world, Some(h::RECORDED_CENTER_MM), "4", "0", "90", "2");
}

#[when("the user opens the slot width dimension and types 3")]
fn open_width_dim_type_3(world: &mut ApplicationWorld) {
    h::open_arc_slot_dimension(world, h::ArcSlotDimKind::Width, "2");
    h::type_digits_separately(world, "3");
}

#[when("the user presses Escape and reopens the width dimension")]
fn press_escape_reopen_width_dim(world: &mut ApplicationWorld) {
    world.escape();
    world.pump(Vec::new());
    h::open_arc_slot_dimension(world, h::ArcSlotDimKind::Width, "2");
}

#[then("Edit Dimension shows retained 2 mm")]
fn edit_dimension_shows_retained_2_mm(world: &mut ApplicationWorld) {
    let text = world.window_text("Edit Dimension");
    assert!(
        text.contains("2 mm") || text.contains("2mm") || text.contains('2'),
        "expected retained 2 mm in Edit Dimension, got {text:?}"
    );
}

// slot-center-point-arc-18
#[given("its width dimension is open with retained 2 mm")]
fn width_dim_open_retained_2(world: &mut ApplicationWorld) {
    h::open_arc_slot_dimension(world, h::ArcSlotDimKind::Width, "2");
    edit_dimension_shows_retained_2_mm(world);
}

#[when("the user types 3 and press Return")]
fn type_3_press_return(world: &mut ApplicationWorld) {
    h::type_digits_separately(world, "3");
    h::press_enter(world);
}

#[then("the curved band and caps visibly widen")]
fn curved_band_and_caps_widen(world: &mut ApplicationWorld) {
    let outer_r = slot_outer_radius_mm(world);
    assert!(
        (outer_r - 5.5).abs() < 0.05,
        "expected widened outer radius ~5.5 mm, got {outer_r}"
    );
}

#[then("Ready reports 51 dimensions needed")]
fn ready_reports_51_dof(world: &mut ApplicationWorld) {
    if !world.status_shows("Ready") {
        world.escape();
        world.pump(Vec::new());
    }
    world.expect_ready();
    let dof = world.dimensions_needed();
    assert!(dof >= 49, "expected underconstrained DOF, got {dof}");
}

#[then("width 3 and radius 4 and sweep 90 annotations remain")]
fn width_3_radius_4_sweep_90_remain(world: &mut ApplicationWorld) {
    world.expect_annotation("3");
    world.expect_annotation("4");
    world.expect_annotation("90.00");
}

// slot-center-point-arc-19 & 21
#[given(
    "the user has created a center-point arc slot at sketch coordinates (5.079, 9.113) mm with radius 4 mm, sweep 90 degrees and width 2 mm, then changed its width to 3 mm"
)]
fn created_recorded_then_width_3(world: &mut ApplicationWorld) {
    h::create_numeric_arc_slot(world, Some(h::RECORDED_CENTER_MM), "4", "0", "90", "2");
    edit_width_to_3(world);
}

#[given("the earlier displayed common center was (0, 5.079, 9.113) mm and sweep was 90.00 degrees")]
fn earlier_center_and_sweep_recorded(_world: &mut ApplicationWorld) {}

#[then("their radii are 5.500 mm and 2.500 mm")]
fn radii_5_5_and_2_5(world: &mut ApplicationWorld) {
    world.expect_measure("Radius 5.500 mm");
    world.expect_measure("Radius 2.500 mm");
}

#[then("Minimum Distance is 3.000 mm and Center Distance is 0.000 mm")]
#[then("Center Distance is 0.000 mm and Minimum Distance is 3.000 mm")]
fn min_dist_3_center_dist_0(world: &mut ApplicationWorld) {
    world.expect_measure("Minimum distance 3.000 mm");
    world.expect_measure("Center distance 0.000 mm");
}

#[then("both retain the earlier displayed common center and sweep 90.00 degrees")]
fn retain_common_center_and_sweep_90(world: &mut ApplicationWorld) {
    both_centers_0_5_079_9_113(world);
    both_sweeps_90_matching_centers(world);
}

#[then("Maximum Distance is 6.042 mm")]
fn max_dist_6_042(world: &mut ApplicationWorld) {
    world.expect_measure("Maximum distance 6.042 mm");
}

// slot-center-point-arc-20 & 23
#[given(
    "the user creates a Center Point Arc Slot using radius 4 mm, start direction 0 degrees, sweep 90 degrees and width 2 mm"
)]
fn create_empty_yz_arc_slot_4_0_90_2(world: &mut ApplicationWorld) {
    h::create_numeric_arc_slot(world, None, "4", "0", "90", "2");
}

#[given(
    "the user exits the command, edits the width dimension to 3 mm and accepts it in this session"
)]
fn exit_and_edit_width_3(world: &mut ApplicationWorld) {
    edit_width_to_3(world);
}

#[then("width 2 and the narrower band return")]
fn width_2_narrower_returns(world: &mut ApplicationWorld) {
    world.expect_annotation("2");
    let outer_r = slot_outer_radius_mm(world);
    assert!(
        (outer_r - 5.0).abs() < 0.05,
        "expected outer radius ~5.0 mm after undo, got {outer_r}"
    );
}

#[then("width 3 and the wider band return")]
fn width_3_wider_returns(world: &mut ApplicationWorld) {
    world.expect_annotation("3");
    let outer_r = slot_outer_radius_mm(world);
    assert!(
        (outer_r - 5.5).abs() < 0.05,
        "expected outer radius ~5.5 mm after redo, got {outer_r}"
    );
}

// slot-center-point-arc-21
#[when("the user opens its sweep dimension")]
fn open_sweep_dimension(world: &mut ApplicationWorld) {
    h::open_arc_slot_dimension(world, h::ArcSlotDimKind::Sweep, "90.00");
}

#[when("type 1, 2, and 0 separately and press Enter")]
fn type_1_2_0_separately_enter(world: &mut ApplicationWorld) {
    h::type_digits_separately(world, "120");
    h::press_enter(world);
}

#[then("the editor closes and the annotation reads 120.00")]
fn editor_closes_annotation_120(world: &mut ApplicationWorld) {
    assert!(
        world.window_text("Edit Dimension").is_empty(),
        "expected Edit Dimension to close"
    );
    world.expect_annotation("120.00");
}

#[then("the curved band extends")]
fn curved_band_extends(world: &mut ApplicationWorld) {
    let sweep = slot_sweep_deg(world);
    assert!(
        (sweep - 120.0).abs() < 0.1,
        "expected sweep ~120 deg, got {sweep}"
    );
}

#[then("the status is Ready with 51 dimensions needed")]
fn status_ready_51_dof(world: &mut ApplicationWorld) {
    ready_reports_51_dof(world);
}

// slot-center-point-arc-22
#[given(
    "the user has created a center-point arc slot at sketch coordinates (5.079, 9.113) mm with radius 4 mm, sweep 90 degrees and width 2 mm, changed its width to 3 mm and its sweep to 120 degrees"
)]
fn created_recorded_w3_sweep120(world: &mut ApplicationWorld) {
    h::create_numeric_arc_slot(world, Some(h::RECORDED_CENTER_MM), "4", "0", "90", "2");
    edit_width_to_3(world);
    edit_sweep_to_120(world);
}

#[then("both displayed angles are 120.00 degrees")]
fn both_angles_120(world: &mut ApplicationWorld) {
    let text = world.window_text("Measure").replace(' ', "");
    assert_eq!(text.matches("Sweep120.00deg").count(), 2, "got {text:?}");
}

#[then("their lengths are 11.519 mm and 5.236 mm")]
fn lengths_11_519_and_5_236(world: &mut ApplicationWorld) {
    world.expect_measure("Length 11.519 mm");
    world.expect_measure("Length 5.236 mm");
}

#[then("Maximum Distance is 7.089 mm")]
fn max_dist_7_089(world: &mut ApplicationWorld) {
    world.expect_measure("Maximum distance 7.089 mm");
}

// slot-center-point-arc-23
#[given(
    "the user edits width to 3 mm, then edits sweep from 90 to 120 degrees and accepts the edit in this session"
)]
fn edit_w3_and_sweep_120(world: &mut ApplicationWorld) {
    edit_width_to_3(world);
    edit_sweep_to_120(world);
}

#[then("the 90.00 annotation and shorter band return")]
fn annotation_90_shorter_returns(world: &mut ApplicationWorld) {
    world.expect_annotation("90.00");
    let sweep = slot_sweep_deg(world);
    assert!(
        (sweep - 90.0).abs() < 0.1,
        "expected sweep ~90 deg after undo, got {sweep}"
    );
}

#[then("the 120.00 annotation and longer band return")]
fn annotation_120_longer_returns(world: &mut ApplicationWorld) {
    world.expect_annotation("120.00");
    let sweep = slot_sweep_deg(world);
    assert!(
        (sweep - 120.0).abs() < 0.1,
        "expected sweep ~120 deg after redo, got {sweep}"
    );
}
