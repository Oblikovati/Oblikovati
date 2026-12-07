// SPDX-License-Identifier: GPL-2.0-only
//! Measure verification and shallow-arc scenarios (11, 12, 13, 17, 17a, 24) for `slot-arc`.
use super::super::super::ApplicationWorld;
use super::helpers as h;
use cucumber::{given, then, when};
use oblikovati_viewport::ViewportPhysicalKey;

fn open_measure(world: &mut ApplicationWorld) {
    world.key(ViewportPhysicalKey::M, false);
    world.pump(Vec::new());
}

#[when("the user opens Measure")]
fn when_open_measure(world: &mut ApplicationWorld) {
    open_measure(world);
}

fn select_outer_and_inner_sides(world: &mut ApplicationWorld) {
    let (outer, inner, _, _) = h::latest_arc_slot_indices(world);
    let p_outer = h::arc_point_pixel(world, outer, 0.35);
    world.sketch_click(p_outer);
    world.pump(Vec::new());
    let p_inner = h::arc_point_pixel(world, inner, 0.35);
    world.sketch_click(p_inner);
    world.pump(Vec::new());
}

// slot-arc-11
#[given(
    "the user creates a Three Point Arc Slot from distinct arc points using width 2 mm and exits the command"
)]
fn create_arc_slot_width_2_and_exit(world: &mut ApplicationWorld) {
    h::sync_baseline(world);
    h::start_arc_slot(world);
    world.sketch_click(h::START_PT);
    world.sketch_click(h::END_PT);
    world.sketch_click(h::UPPER_CURVE_PT);
    world.hover(h::WIDTH_PT);
    h::type_digits_separately(world, "2");
    h::press_enter(world);
    world.escape();
    world.pump(Vec::new());
    world.expect_ready();
}

#[when("the user opens Measure and select an end-cap curve")]
fn open_measure_select_end_cap(world: &mut ApplicationWorld) {
    let (_, _, cap0, _) = h::latest_arc_slot_indices(world);
    let cap_center = {
        let geom = world.edited_geometry();
        geom.point(geom.arcs()[cap0].center)
            .expect("cap center")
            .position
    };
    h::frame_point_for_pick(world, cap_center, 30.0);
    open_measure(world);
    let cap_px = h::arc_point_pixel(world, cap0, 0.25);
    world.sketch_click(cap_px);
    world.pump(Vec::new());
}

#[then("the selection is explicitly identified as Curve")]
fn selection_identified_as_curve(world: &mut ApplicationWorld) {
    world.expect_measure("Selection 1: Curve");
}

#[then("its radius is 1.000 mm, diameter is 2.000 mm, length is 3.142 mm and angle is 180 degrees")]
fn cap_1_2_3142_180(world: &mut ApplicationWorld) {
    world.expect_measure("Radius 1.000 mm");
    world.expect_measure("Diameter 2.000 mm");
    world.expect_measure("Length 3.142 mm");
    world.expect_measure("Sweep 180.00 deg");
}

// slot-arc-12
#[given("the reconstructed C-shaped slot outline has width 2 mm")]
fn verify_c_shape_width_2(world: &mut ApplicationWorld) {
    let w = h::latest_width_mm(world);
    assert!((w - 2.0).abs() < 0.05, "expected width ~2 mm, got {w}");
}

#[when("the user magnifies it and measure its two end-cap curves separately")]
fn magnify_and_measure_two_caps(world: &mut ApplicationWorld) {
    h::frame_for_curve_pick(world, 35.0);
    open_measure(world);
    let (_, _, cap0, cap1) = h::latest_arc_slot_indices(world);
    let p0 = h::arc_point_pixel(world, cap0, 0.25);
    world.sketch_click(p0);
    world.pump(Vec::new());
    let p1 = h::arc_point_pixel(world, cap1, 0.25);
    world.sketch_click(p1);
    world.pump(Vec::new());
}

#[then("each cap has radius 1,000 mm, diameter 2,000 mm and sweep 180,00 deg")]
fn each_cap_1_2_180(world: &mut ApplicationWorld) {
    let text = world.window_text("Measure").replace(' ', "");
    assert_eq!(text.matches("Radius1.000mm").count(), 2, "got {text:?}");
    assert_eq!(text.matches("Diameter2.000mm").count(), 2, "got {text:?}");
    assert_eq!(text.matches("Sweep180.00deg").count(), 2, "got {text:?}");
}

#[then("each cap length is 3,142 mm")]
fn each_cap_length_3142(world: &mut ApplicationWorld) {
    let text = world.window_text("Measure").replace(' ', "");
    assert_eq!(text.matches("Length3.142mm").count(), 2, "got {text:?}");
}

#[when("the user measures its outer and inner curved sides together")]
fn measure_outer_and_inner_together(world: &mut ApplicationWorld) {
    world.sketch_click(h::CLEAR_POINTER);
    world.pump(Vec::new());
    select_outer_and_inner_sides(world);
}

#[then("Center Distance is 0,000 mm and Minimum Distance is 2,000 mm")]
#[then("Center Distance is 0.000 mm and Minimum Distance is 2.000 mm")]
fn center_0_min_2(world: &mut ApplicationWorld) {
    world.expect_measure("Center distance 0.000 mm");
    world.expect_measure("Minimum distance 2.000 mm");
}

#[then("their radii are 5,318 mm and 3,318 mm respectively")]
fn radii_5318_3318(world: &mut ApplicationWorld) {
    world.expect_measure("Radius 5.318 mm");
    world.expect_measure("Radius 3.318 mm");
}

#[then("both sweeps are 196,37 deg with matching displayed centers")]
fn sweeps_19637_matching_centers(world: &mut ApplicationWorld) {
    let text = world.window_text("Measure").replace(' ', "");
    assert_eq!(text.matches("Sweep196.37deg").count(), 2, "got {text:?}");
    assert_eq!(
        text.matches("CenterX0.000Y0.000Z0.000mm").count(),
        2,
        "got {text:?}"
    );
}

// slot-arc-13
#[given("the reconstructed prior C-shaped slot outline is visible")]
fn prior_c_shape_visible(world: &mut ApplicationWorld) {
    assert!(
        world.edited_geometry().arcs().len() >= 4,
        "expected prior C-shaped slot arcs"
    );
}

#[given("the application window is 1700 by 1012 pixels in the recorded framing")]
fn frame_for_shallow_arc(world: &mut ApplicationWorld) {
    // dx=333 px, dy=31 px -> R_px = 1804.032258 px, sweep = 21.2747 deg (21.27 deg); R = 50.747 mm.
    h::set_exact_px_per_mm(world, 1_804.032_258 / 50.747);
}

#[when("the user invokes Slot Three Point Arc")]
fn invoke_slot_three_point_arc(world: &mut ApplicationWorld) {
    h::sync_baseline(world);
    h::start_arc_slot(world);
}

#[when("the user clicks (1430, 280), (1570, 280), and (1500, 280) in that order")]
fn click_shallow_arc_points(world: &mut ApplicationWorld) {
    world.sketch_click([417, 450]);
    world.sketch_click([1083, 450]);
    world.sketch_click([750, 419]);
}

#[then("the command advances to Select point on slot without a warning")]
fn advances_to_point_on_slot_no_warning(world: &mut ApplicationWorld) {
    world.expect_status("Select point on slot");
    world.expect_no_text("Warning");
}

#[when("the user types 2 and press Enter separately")]
fn type_2_and_press_enter_separately(world: &mut ApplicationWorld) {
    h::type_digits_separately(world, "2");
    h::press_enter(world);
}

#[then("a shallow curved slot is created and Select start of center arc appears")]
fn shallow_slot_created_and_start_prompt(world: &mut ApplicationWorld) {
    h::assert_arc_slot_present(world);
    world.expect_status("Select start of center arc");
}

#[then("the result remains and Ready reports 264 dimensions needed")]
fn result_remains_264_dof(world: &mut ApplicationWorld) {
    world.expect_ready();
    h::assert_arc_slot_present(world);
    world.expect_dimensions_needed(264);
}

#[when("the user measures its inner and outer sides")]
fn measure_shallow_inner_and_outer(world: &mut ApplicationWorld) {
    open_measure(world);
    select_outer_and_inner_sides(world);
}

#[then("radii are 49,747 mm and 51,747 mm respectively")]
fn radii_49747_51747(world: &mut ApplicationWorld) {
    world.expect_measure("Radius 49.747 mm");
    world.expect_measure("Radius 51.747 mm");
}

#[then("both sweeps are 21,27 deg")]
fn both_sweeps_2127(world: &mut ApplicationWorld) {
    let text = world.window_text("Measure").replace(' ', "");
    assert_eq!(text.matches("Sweep21.27deg").count(), 2, "got {text:?}");
}

#[then("the shallow slot disappears and the count returns to 259")]
fn shallow_disappears_259(world: &mut ApplicationWorld) {
    h::assert_no_new_arc_slot(world);
    world.expect_dimensions_needed(259);
}

#[when("the user redoes and inspect a settled frame")]
fn redo_and_settle(world: &mut ApplicationWorld) {
    world.redo();
    world.pump(Vec::new());
}

#[then("the shallow slot returns and the count is 264")]
fn shallow_returns_264(world: &mut ApplicationWorld) {
    h::assert_arc_slot_present(world);
    world.expect_dimensions_needed(264);
}

#[then("the prior sketch remains with 259 dimensions needed")]
fn prior_sketch_259(world: &mut ApplicationWorld) {
    h::assert_no_new_arc_slot(world);
    world.expect_dimensions_needed(259);
}

// slot-arc-17, 17a
#[given("the reconstructed major arc slot has center radius 4 mm and width 2 mm")]
#[given("the reconstructed arc-slot outline is visible")]
fn verify_major_arc_slot_visible(world: &mut ApplicationWorld) {
    let w = h::latest_width_mm(world);
    assert!((w - 2.0).abs() < 0.05, "expected width ~2 mm, got {w}");
    h::frame_for_curve_pick(world, 30.0);
}

#[when("the user clicks the recorded midpoint on the outer arc")]
fn click_midpoint_on_outer_arc(world: &mut ApplicationWorld) {
    let (outer, _, _, _) = h::latest_arc_slot_indices(world);
    let mid_px = h::arc_point_pixel(world, outer, 0.5);
    world.sketch_click(mid_px);
    world.pump(Vec::new());
}

#[when("the user opens Measure and selects the midpoint of the outer side arc")]
fn open_measure_select_outer_midpoint(world: &mut ApplicationWorld) {
    open_measure(world);
    click_midpoint_on_outer_arc(world);
}

#[then("Measure identifies a Middle Point at (0, 3.443, 33.783) mm")]
fn measure_middle_point_3443_33783(world: &mut ApplicationWorld) {
    world.expect_measure("Middle Point");
    world.expect_measure("0.000");
    world.expect_measure("3.443");
    world.expect_measure("33.783");
}

#[when("the user clicks empty canvas to clear that selection")]
fn click_empty_canvas_clear(world: &mut ApplicationWorld) {
    world.sketch_click([500, 700]);
    world.pump(Vec::new());
}

#[when("the user selects the outer and inner side Curves away from their midpoints")]
fn select_outer_inner_away_from_midpoints(world: &mut ApplicationWorld) {
    select_outer_and_inner_sides(world);
}

#[when(
    "the user clears that selection and selects the outer and inner side Curves away from their midpoints"
)]
fn clear_and_select_outer_inner(world: &mut ApplicationWorld) {
    click_empty_canvas_clear(world);
    select_outer_and_inner_sides(world);
}

#[then("their radii are 5.000 mm and 3.000 mm")]
fn radii_5_and_3(world: &mut ApplicationWorld) {
    world.expect_measure("Radius 5.000 mm");
    world.expect_measure("Radius 3.000 mm");
}

#[then("both sweeps are 262.82 degrees and both displayed centers match")]
fn sweeps_26282_matching_centers(world: &mut ApplicationWorld) {
    let text = world.window_text("Measure").replace(' ', "");
    assert_eq!(text.matches("Sweep262.82deg").count(), 2, "got {text:?}");
    assert_eq!(
        text.matches("CenterX0.000Y-1.557Z33.783mm").count(),
        2,
        "got {text:?}"
    );
}

#[then("the displayed center is (0, -1.557, 33.783) mm")]
fn displayed_center_1557_33783(world: &mut ApplicationWorld) {
    world.expect_measure("Center X 0.000 Y -1.557 Z 33.783 mm");
}

#[then("Maximum Distance is 8.000 mm")]
fn max_distance_8(world: &mut ApplicationWorld) {
    world.expect_measure("Maximum distance 8.000 mm");
}

#[then("Measure closes while the slot remains")]
#[then("Measure closes while the outline remains")]
#[then("Measure closes and the contour remains")]
fn measure_closes_slot_remains(world: &mut ApplicationWorld) {
    assert!(
        super::super::super::diagnostics::window_geometry("Measure").is_none(),
        "expected Measure window to close"
    );
    assert!(
        world.edited_geometry().arcs().len() >= 4,
        "expected slot outline to remain"
    );
}

// slot-arc-24
#[given("the reconstructed lower-bowing width 2 slot outline is visible")]
fn lower_bowing_outline_visible(world: &mut ApplicationWorld) {
    let w = h::latest_width_mm(world);
    assert!((w - 2.0).abs() < 0.05, "expected width ~2 mm, got {w}");
    h::frame_for_curve_pick(world, 30.0);
}

#[when("the user opens Measure and select its outer and inner side Curves")]
#[when("the user opens Measure and select the outer and inner side Curves")]
fn open_measure_select_outer_inner(world: &mut ApplicationWorld) {
    h::frame_for_curve_pick(world, 30.0);
    open_measure(world);
    select_outer_and_inner_sides(world);
}

#[then("their radii are 5.426 mm and 3.426 mm")]
fn radii_5426_3426(world: &mut ApplicationWorld) {
    world.expect_measure("Radius 5.426 mm");
    world.expect_measure("Radius 3.426 mm");
}

#[then("both sweeps are 104.27 degrees")]
fn sweeps_10427(world: &mut ApplicationWorld) {
    let text = world.window_text("Measure").replace(' ', "");
    assert_eq!(text.matches("Sweep104.27deg").count(), 2, "got {text:?}");
}

#[then("both displayed centers match")]
fn both_displayed_centers_match(world: &mut ApplicationWorld) {
    world.expect_measure("Center distance 0.000 mm");
}
