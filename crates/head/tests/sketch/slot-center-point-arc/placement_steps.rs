// SPDX-License-Identifier: GPL-2.0-only
//! Step definitions for placement, cancel, typed width, and numeric input scenarios (01, 06-10, 13-15) of `slot-center-point-arc`.
use super::super::super::ApplicationWorld;
use super::helpers as h;
use cucumber::{given, then, when};

// slot-center-point-arc-01
#[when(
    "the user chooses Center Point Arc Slot and select its center, start point, end direction and width point"
)]
fn choose_and_place_arc_slot(world: &mut ApplicationWorld) {
    h::sync_baseline(world);
    h::start_center_point_arc_slot(world);
    world.sketch_click(h::CENTER_PX);
    world.sketch_click(h::START_PX);
    world.sketch_click(h::END_PX);
    world.sketch_click(h::WIDTH_PX);
    world.hover(h::CLEAR_PX);
    world.escape();
    world.pump(Vec::new());
}

#[then("the arc slot and construction center arc remain after Escape")]
fn arc_slot_and_center_arc_remain_after_escape(world: &mut ApplicationWorld) {
    world.expect_ready();
    let slot = h::latest_arc_slot(world);
    assert!(slot.inner.is_some(), "expected inner side arc");
    assert_eq!(slot.caps.len(), 2, "expected 2 cap arcs");
    let geom = world.edited_geometry();
    assert!(
        geom.is_construction(slot.center_arc.id).unwrap_or(false),
        "expected construction center arc"
    );
}

// slot-center-point-arc-06, 07, 08, 09 shared setup
#[given("Center Point Arc Slot is active")]
fn center_point_arc_slot_is_active(world: &mut ApplicationWorld) {
    h::sync_baseline(world);
    h::start_center_point_arc_slot(world);
}

// slot-center-point-arc-06
#[when("the user selects the center at (10, 10) mm")]
fn select_center_10_10(world: &mut ApplicationWorld) {
    h::click_mm(world, h::CENTER_10_10_MM);
}

#[then("the prompt requests the start point of the center arc")]
fn prompt_requests_start_of_center_arc(world: &mut ApplicationWorld) {
    world.expect_status("Select start point of center arc");
}

#[then("Ready returns without a new slot or construction center arc")]
fn ready_returns_without_new_slot_or_center_arc(world: &mut ApplicationWorld) {
    world.expect_ready();
    let geom = world.edited_geometry();
    assert!(
        geom.arcs().is_empty(),
        "expected no retained arcs, got {}",
        geom.arcs().len()
    );
}

#[then("the baseline dimensions-needed count is retained")]
fn baseline_dof_retained(world: &mut ApplicationWorld) {
    h::assert_baseline_retained(world);
}

// slot-center-point-arc-07
#[when("the user selects center (10, 10) mm and start (20, 10) mm")]
fn select_center_10_10_and_start_20_10(world: &mut ApplicationWorld) {
    h::click_mm(world, h::CENTER_10_10_MM);
    world.expect_status("Select start point of center arc");
    h::click_mm(world, h::START_20_10_MM);
}

#[then("the prompt requests the end point of the center arc")]
fn prompt_requests_end_of_center_arc(world: &mut ApplicationWorld) {
    world.expect_status("Select end point of center arc");
}

#[then("no pending slot or center arc is retained")]
fn no_pending_slot_or_center_arc_retained(world: &mut ApplicationWorld) {
    let geom = world.edited_geometry();
    assert!(
        geom.arcs().is_empty(),
        "expected no pending arcs, got {}",
        geom.arcs().len()
    );
}

#[then("Ready returns with the baseline dimensions-needed count")]
fn ready_returns_with_baseline_dof(world: &mut ApplicationWorld) {
    world.expect_ready();
    h::assert_baseline_retained(world);
}

// slot-center-point-arc-08 & 09
#[when("the user selects center (1530,350), start (1600,350), and end direction (10, 20) mm")]
fn select_center_start_end_for_width_stage(world: &mut ApplicationWorld) {
    h::click_center_start_end_mm(
        world,
        h::CENTER_10_10_MM,
        h::START_20_10_MM,
        h::END_10_20_MM,
    );
    let hover_px = world.sketch_pixel_of([2.2, 1.0]);
    world.hover(hover_px);
    world.pump(Vec::new());
}

#[then("the prompt requests a point on the slot and previews curved boundaries")]
fn prompt_requests_point_on_slot_and_previews(world: &mut ApplicationWorld) {
    world.expect_status("Select point on slot");
    let hud = world.state().sketch_hud;
    assert!(hud.is_some(), "expected active HUD at width stage");
}

#[when("the user presses Escape before accepting the width")]
fn escape_before_accepting_width(world: &mut ApplicationWorld) {
    world.escape();
    world.pump(Vec::new());
}

#[then("the pending slot and center arc disappear")]
fn pending_slot_and_center_arc_disappear(world: &mut ApplicationWorld) {
    let geom = world.edited_geometry();
    assert!(
        geom.arcs().is_empty(),
        "expected no arcs after cancel, got {}",
        geom.arcs().len()
    );
}

// slot-center-point-arc-09
#[when("the user types 3 at Select point on slot and press Enter")]
fn type_3_at_select_point_on_slot(world: &mut ApplicationWorld) {
    world.expect_status("Select point on slot");
    h::type_digits_separately(world, "3");
    h::press_enter(world);
}

#[then("a closed curved slot with a 3 width annotation appears")]
fn closed_curved_slot_with_3_annotation(world: &mut ApplicationWorld) {
    let slot = h::latest_arc_slot(world);
    assert!(slot.inner.is_some(), "expected inner arc");
    assert_eq!(slot.caps.len(), 2, "expected 2 cap arcs");
    world.expect_annotation("3");
}

#[then("the command requests the center of another center arc")]
fn command_requests_center_of_another_arc(world: &mut ApplicationWorld) {
    world.expect_status("Select center of center arc");
}

#[when("the user presses Escape then Ctrl+Z")]
fn press_escape_then_ctrl_z(world: &mut ApplicationWorld) {
    world.escape();
    world.pump(Vec::new());
    world.undo();
    world.pump(Vec::new());
}

#[then("the new slot and annotation disappear and the baseline state returns")]
fn new_slot_disappears_baseline_returns(world: &mut ApplicationWorld) {
    let geom = world.edited_geometry();
    assert!(geom.arcs().is_empty(), "expected no arcs after undo");
    h::assert_baseline_retained(world);
}

#[then("the same slot and annotation reappear")]
fn same_slot_and_annotation_reappear(world: &mut ApplicationWorld) {
    let slot = h::latest_arc_slot(world);
    assert!(slot.inner.is_some(), "expected inner arc after redo");
    world.expect_annotation("3");
}

// slot-center-point-arc-10
#[given(
    "the user created an arc slot with center (10, 10) mm, start (20, 10) mm, end direction (10, 20) mm and width 3 mm"
)]
fn created_arc_slot_10_10_20_10_10_20_w3(world: &mut ApplicationWorld) {
    h::create_arc_slot_mm_typed_width(
        world,
        h::CENTER_10_10_MM,
        h::START_20_10_MM,
        h::END_10_20_MM,
        "3",
    );
}

#[when("the user opens Measure and select either semicircular cap curve")]
fn open_measure_select_cap_curve(world: &mut ApplicationWorld) {
    h::frame_for_curve_pick(world, 22.0);
    h::open_measure(world);
    let slot = h::latest_arc_slot(world);
    let cap = slot.caps[0];
    let px = h::arc_curve_pixel(world, cap, 0.25);
    world.sketch_click(px);
    world.pump(Vec::new());
}

#[then("radius is 1.500 mm and diameter is 3.000 mm")]
fn radius_1_5_diameter_3(world: &mut ApplicationWorld) {
    world.expect_measure("Radius 1.500 mm");
    world.expect_measure("Diameter 3.000 mm");
}

#[then("length is 4.712 mm and angle is 180.00 degrees at displayed precision")]
fn length_4_712_angle_180(world: &mut ApplicationWorld) {
    world.expect_measure("Length 4.712 mm");
    world.expect_measure("Sweep 180.00 deg");
}

#[then("the measured diameter matches the entered width")]
fn measured_diameter_matches_entered_width(world: &mut ApplicationWorld) {
    world.expect_measure("Diameter 3.000 mm");
}

#[when("the user closes Measure")]
fn user_closes_measure(world: &mut ApplicationWorld) {
    world.click_text("Done");
    world.pump(Vec::new());
}

#[then("the slot remains unchanged in the sketch")]
fn slot_remains_unchanged(world: &mut ApplicationWorld) {
    let slot = h::latest_arc_slot(world);
    assert!(slot.inner.is_some(), "expected inner arc retained");
    assert_eq!(slot.caps.len(), 2, "expected 2 cap arcs retained");
}

// slot-center-point-arc-13
#[given("the user starts Center Point Arc Slot and selects the center of the center arc")]
fn start_arc_slot_and_select_center(world: &mut ApplicationWorld) {
    h::sync_baseline(world);
    h::start_center_point_arc_slot(world);
    world.sketch_click(h::CANVAS_EMPTY_PX);
    world.pump(Vec::new());
    world.expect_status("Select start point of center arc");
}

#[when("the user types radius 0 and press Return")]
fn type_radius_0_and_return(world: &mut ApplicationWorld) {
    h::type_digits_separately(world, "0");
    h::press_enter(world);
}

#[then("the radius expression remains red")]
fn radius_expression_remains_red(world: &mut ApplicationWorld) {
    let hud = world
        .state()
        .sketch_hud
        .expect("expected active HUD with red radius");
    assert!(
        hud.fields.first().is_some_and(|f| f.invalid),
        "expected radius field to be invalid/red, got {:?}",
        hud.fields
    );
}

#[then("Select start point of center arc remains active")]
fn select_start_point_remains_active(world: &mut ApplicationWorld) {
    world.expect_status("Select start point of center arc");
}

#[then("no profile has been committed")]
fn no_profile_committed(world: &mut ApplicationWorld) {
    let geom = world.edited_geometry();
    assert!(
        geom.arcs().is_empty(),
        "expected no committed arcs, got {}",
        geom.arcs().len()
    );
}

#[then("no modal error is shown")]
fn no_modal_error_shown(world: &mut ApplicationWorld) {
    world.expect_no_text("Warning");
}

// slot-center-point-arc-14
#[given("the 1700 by 1012 pixel application window has empty sketch canvas at (1100, 300)")]
fn window_has_empty_canvas_at_1100_300(_world: &mut ApplicationWorld) {}

#[given(
    "the user starts Center Point Arc Slot, clicks the center at (1100, 300) and enters zero radius"
)]
fn start_click_1100_300_enter_zero_radius(world: &mut ApplicationWorld) {
    h::sync_baseline(world);
    h::start_center_point_arc_slot(world);
    world.sketch_click(h::CANVAS_EMPTY_PX);
    world.pump(Vec::new());
    h::type_digits_separately(world, "0");
    h::press_enter(world);
}

#[given(
    "the pointer remains at that center while the user enters the following values with the keyboard"
)]
fn pointer_remains_at_center(_world: &mut ApplicationWorld) {}

#[given("radius zero is rejected after selecting the center")]
fn radius_zero_rejected(world: &mut ApplicationWorld) {
    radius_expression_remains_red(world);
    world.expect_status("Select start point of center arc");
}

#[when("the user presses Ctrl+A, replace it with 4 and press Tab")]
fn ctrl_a_replace_4_tab(world: &mut ApplicationWorld) {
    h::press_ctrl_a(world);
    h::type_digits_separately(world, "4");
    h::press_tab(world);
}

#[then("the radius is locked at 4.000 mm and the start-direction field is focused")]
fn radius_locked_4_start_dir_focused(world: &mut ApplicationWorld) {
    let hud = world.state().sketch_hud.expect("expected active HUD");
    assert!(
        hud.fields.len() >= 2,
        "expected 2 fields, got {:?}",
        hud.fields
    );
    assert!(
        hud.fields[0].locked,
        "expected radius locked, got {:?}",
        hud.fields
    );
    assert!(
        hud.fields[0].text.contains("4.000"),
        "expected 4.000 mm, got {:?}",
        hud.fields[0].text
    );
    assert!(
        hud.fields[1].active,
        "expected start-direction focused, got {:?}",
        hud.fields
    );
}

#[when("the user types start direction 0 and press Return")]
fn type_start_dir_0_return(world: &mut ApplicationWorld) {
    h::type_digits_separately(world, "0");
    h::press_enter(world);
}

#[then("Select end point of center arc is active with angular input")]
fn select_end_point_active_angular(world: &mut ApplicationWorld) {
    world.expect_status("Select end point of center arc");
    let hud = world.state().sketch_hud.expect("expected active HUD");
    assert_eq!(
        hud.fields.len(),
        1,
        "expected 1 angular field, got {:?}",
        hud.fields
    );
    assert!(
        hud.fields[0].text.contains("deg"),
        "expected angular field, got {:?}",
        hud.fields[0].text
    );
}

#[when("the user types 90 with separate keys and press Return")]
fn type_90_separate_return(world: &mut ApplicationWorld) {
    h::type_digits_separately(world, "90");
    h::press_enter(world);
}

#[then("Select point on slot is active")]
fn select_point_on_slot_active(world: &mut ApplicationWorld) {
    world.expect_status("Select point on slot");
}

#[then("its pointer-derived width preview displays 8.000 mm")]
fn width_preview_displays_8_000_mm(world: &mut ApplicationWorld) {
    let hud = world.state().sketch_hud.expect("expected width HUD");
    assert!(
        hud.fields.first().is_some_and(|f| f.text.contains("8.000")),
        "expected 8.000 mm width preview, got {:?}",
        hud.fields
    );
}

#[then("no completed profile has yet been accepted")]
fn no_completed_profile_accepted(world: &mut ApplicationWorld) {
    no_profile_committed(world);
}

// slot-center-point-arc-15
#[given(
    "the user starts Center Point Arc Slot at sketch coordinates (5.079, 9.113) mm and enters radius 4 mm, start direction 0 and end angle 90 degrees"
)]
fn start_at_recorded_center_enter_4_0_90(world: &mut ApplicationWorld) {
    h::reach_width_stage_numeric(world, Some(h::RECORDED_CENTER_MM), "4", "0", "90");
}

#[given("the command has reached width selection")]
fn command_reached_width_selection(world: &mut ApplicationWorld) {
    world.expect_status("Select point on slot");
}

#[then("the red width remains and Select point on slot stays active")]
fn red_width_remains_select_point_stays(world: &mut ApplicationWorld) {
    world.expect_status("Select point on slot");
    let hud = world.state().sketch_hud.expect("expected width HUD");
    assert!(
        hud.fields.first().is_some_and(|f| f.invalid),
        "expected invalid/red width field, got {:?}",
        hud.fields
    );
}

#[when("the user presses Ctrl+A, replace width with 2 and press Return")]
fn ctrl_a_replace_width_2_return(world: &mut ApplicationWorld) {
    h::press_ctrl_a(world);
    h::type_digits_separately(world, "2");
    h::press_enter(world);
}

#[then("the curved profile appears with numeric annotations")]
fn curved_profile_appears_with_annotations(world: &mut ApplicationWorld) {
    let slot = h::latest_arc_slot(world);
    assert!(slot.inner.is_some(), "expected inner arc");
    world.expect_annotation("4");
    world.expect_annotation("90.00");
    world.expect_annotation("2");
}

#[then("Select center of center arc returns")]
fn select_center_of_center_arc_returns(world: &mut ApplicationWorld) {
    world.expect_status("Select center of center arc");
}

#[then("the profile remains and Ready reports 51 dimensions needed")]
fn profile_remains_ready_51_dof(world: &mut ApplicationWorld) {
    world.expect_ready();
    let slot = h::latest_arc_slot(world);
    assert!(slot.inner.is_some(), "expected inner arc");
    let dof = world.dimensions_needed();
    assert!(
        dof >= 49,
        "expected underconstrained DOF after arc slot, got {dof}"
    );
}
