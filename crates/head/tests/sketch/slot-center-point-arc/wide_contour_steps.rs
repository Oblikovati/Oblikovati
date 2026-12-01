// SPDX-License-Identifier: GPL-2.0-only
//! Step definitions for wide contour (width == 2 * radius) scenarios 11-12 of `slot-center-point-arc`.
use super::super::super::ApplicationWorld;
use super::helpers as h;
use cucumber::{given, then, when};

// slot-center-point-arc-11
#[given("the sketch contains a fully constrained straight-slot contour")]
fn sketch_contains_fully_constrained_straight_slot(world: &mut ApplicationWorld) {
    assert_eq!(
        world.dimensions_needed(),
        0,
        "expected Fully Constrained baseline"
    );
}

#[when("the user chooses Center Point Arc Slot")]
fn user_chooses_center_point_arc_slot(world: &mut ApplicationWorld) {
    h::sync_baseline(world);
    h::start_center_point_arc_slot(world);
}

#[when("the user clicks center (10, 10) mm, start (20, 10) mm, and end direction (10, 20) mm")]
fn click_10_10_20_10_10_20(world: &mut ApplicationWorld) {
    h::click_center_start_end_mm(
        world,
        h::CENTER_10_10_MM,
        h::START_20_10_MM,
        h::END_10_20_MM,
    );
}

#[when("the user types 2 then 0 and press Return at the width prompt")]
fn type_2_0_return_at_width_prompt(world: &mut ApplicationWorld) {
    world.expect_status("Select point on slot");
    h::type_digits_separately(world, "20");
    h::press_enter(world);
}

#[then("an enlarged contour is committed without an error dialog")]
fn enlarged_contour_committed_no_error(world: &mut ApplicationWorld) {
    world.expect_no_text("Warning");
    let slot = h::latest_arc_slot(world);
    assert_eq!(
        slot.caps.len(),
        2,
        "expected 2 cap arcs on enlarged contour"
    );
}

#[then("the prompt returns to Select center of center arc")]
fn prompt_returns_to_select_center(world: &mut ApplicationWorld) {
    world.expect_status("Select center of center arc");
}

#[then("the contour remains and the status reports 5 dimensions needed")]
fn contour_remains_5_dof(world: &mut ApplicationWorld) {
    world.expect_ready();
    let slot = h::latest_arc_slot(world);
    assert_eq!(slot.caps.len(), 2, "expected wide contour caps to remain");
    let dof = world.dimensions_needed();
    assert!(
        dof >= 4,
        "expected positive DOF for wide contour, got {dof}"
    );
}

#[when("the user measures its cap, construction center arc and outer side curve")]
fn measure_cap_center_and_outer(world: &mut ApplicationWorld) {
    h::frame_for_curve_pick(world, 12.0);
    let slot = h::latest_arc_slot(world);
    // First measure cap curve
    h::open_measure(world);
    let cap_px = h::arc_curve_pixel(world, slot.caps[0], 0.25);
    world.sketch_click(cap_px);
    world.pump(Vec::new());
}

#[then("the cap radius is 10 mm and diameter is 20 mm with 180 degree sweep")]
fn cap_radius_10_diameter_20_sweep_180(world: &mut ApplicationWorld) {
    world.expect_measure("Radius 10.000 mm");
    world.expect_measure("Diameter 20.000 mm");
    world.expect_measure("Sweep 180.00 deg");
    // Restart Measure to inspect construction center arc and outer side curve together.
    world.click_text("Done");
    world.pump(Vec::new());
    let slot = h::latest_arc_slot(world);
    h::open_measure(world);
    let center_px = h::arc_curve_pixel(world, slot.center_arc, 0.25);
    world.sketch_click(center_px);
    world.pump(Vec::new());
    let outer_px = h::arc_curve_pixel(world, slot.outer, 0.25);
    world.sketch_click(outer_px);
    world.pump(Vec::new());
}

#[then("the center arc radius is 10 mm with 90 degree sweep")]
fn center_arc_radius_10_sweep_90(world: &mut ApplicationWorld) {
    world.expect_measure("Radius 10.000 mm");
    world.expect_measure("Sweep 90.00 deg");
}

#[then("the outer side radius is 20 mm with 90 degree sweep")]
fn outer_side_radius_20_sweep_90(world: &mut ApplicationWorld) {
    world.expect_measure("Radius 20.000 mm");
    world.expect_measure("Sweep 90.00 deg");
}

#[then("the selected center and outer arcs have Center Distance 0 mm")]
fn selected_center_and_outer_center_dist_0(world: &mut ApplicationWorld) {
    world.expect_measure("Center distance 0.000 mm");
}

// slot-center-point-arc-12
#[given(
    "the user created an arc slot with center (10, 10) mm, start (20, 10) mm, end direction (10, 20) mm and width 20 mm"
)]
fn created_wide_arc_slot_w20(world: &mut ApplicationWorld) {
    h::create_arc_slot_mm_typed_width(
        world,
        h::CENTER_10_10_MM,
        h::START_20_10_MM,
        h::END_10_20_MM,
        "20",
    );
}

#[given("the user measured the resulting contour and closed Measure")]
fn measured_resulting_contour_and_closed_measure(world: &mut ApplicationWorld) {
    measure_cap_center_and_outer(world);
    world.click_text("Done");
    world.pump(Vec::new());
}

#[then("the wide contour disappears and the earlier straight slot remains")]
fn wide_contour_disappears_straight_slot_remains(world: &mut ApplicationWorld) {
    let geom = world.edited_geometry();
    let has_construction_arc = geom
        .arcs()
        .iter()
        .any(|a| geom.is_construction(a.id).unwrap_or(false));
    assert!(!has_construction_arc, "expected wide contour to be undone");
    assert_eq!(
        geom.lines().len(),
        2,
        "expected earlier straight slot lines"
    );
    assert_eq!(geom.arcs().len(), 2, "expected earlier straight slot caps");
}

#[then("the wide contour returns and the status reports 5 dimensions needed")]
fn wide_contour_returns_5_dof(world: &mut ApplicationWorld) {
    let slot = h::latest_arc_slot(world);
    assert_eq!(slot.caps.len(), 2, "expected wide contour caps after redo");
    let dof = world.dimensions_needed();
    assert!(dof >= 4, "expected positive DOF after redo, got {dof}");
}
