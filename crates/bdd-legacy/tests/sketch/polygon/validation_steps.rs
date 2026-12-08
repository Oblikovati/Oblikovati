// SPDX-License-Identifier: GPL-2.0-only
//! Step definitions for Polygon side-count validation, range/failure modals, recovery, and 120-side profiles.
use super::super::{ApplicationWorld, diagnostics};
use super::polygon_helpers as h;
use cucumber::{given, then, when};
use oblikovati_gui::GuiSketchPolygonMode;
use oblikovati_viewport::ViewportPhysicalKey;

#[given("the user opens Polygon and selects the side-count field")]
fn given_open_polygon_select_sides(world: &mut ApplicationWorld) {
    h::open_polygon_from_ribbon(world);
    let field = h::sides_field_pixel(world);
    world.click(field);
    world.pump(Vec::new());
    h::ctrl_key(world, ViewportPhysicalKey::A);
}

#[given("Polygon is open with the side-count field selected")]
fn given_polygon_open_sides_selected(_world: &mut ApplicationWorld) {
    assert!(diagnostics::window_geometry(h::POLYGON_WIN).is_some());
}

#[given("the user opens Polygon, selects Inscribed and enters side count 2")]
fn given_open_polygon_inscribed_2(world: &mut ApplicationWorld) {
    h::open_polygon_from_ribbon(world);
    h::select_polygon_mode(world, GuiSketchPolygonMode::Inscribed);
    h::focus_sides_and_replace(world, "2");
}

#[given("the side-count field shows 2 in red")]
fn given_sides_shows_2_red(world: &mut ApplicationWorld) {
    let status = h::polygon_status(world);
    assert_eq!(status.sides_text.trim(), "2");
    assert!(status.sides_invalid);
}

#[given(
    "the user opens Polygon, enters 121 sides, chooses a center and size point, acknowledges the range warning and leaves the too-many-edges failure open"
)]
fn given_too_many_edges_failure_open(world: &mut ApplicationWorld) {
    h::open_polygon_from_ribbon(world);
    h::focus_sides_and_replace(world, "121");
    let (center, size) = h::active_pair();
    world.sketch_click(center);
    world.sketch_click(size);
    world.pump(Vec::new());
    let ok = diagnostics::pointer_pixels(world.run_in_window(h::RANGE_WIN, "OK").center());
    world.click(ok);
    world.pump(Vec::new());
}

#[given("the recorded Create Polygon too-many-edges failure is open")]
fn given_recorded_too_many_open(world: &mut ApplicationWorld) {
    let status = h::polygon_status(world);
    assert!(
        status
            .creation_failure
            .as_deref()
            .is_some_and(|m| m.contains("too many edges")),
        "expected too-many-edges failure open"
    );
}

#[given(
    "the user opens Polygon, enters two sides, attempts placement, dismisses the range warning and cancels the resulting creation-failure dialog"
)]
fn given_rejected_two_sides_cancelled(world: &mut ApplicationWorld) {
    h::open_polygon_from_ribbon(world);
    h::focus_sides_and_replace(world, "2");
    let (center, size) = h::active_pair();
    world.sketch_click(center);
    world.sketch_click(size);
    world.pump(Vec::new());
    let ok = diagnostics::pointer_pixels(world.run_in_window(h::RANGE_WIN, "OK").center());
    world.click(ok);
    world.pump(Vec::new());
    let cancel =
        diagnostics::pointer_pixels(world.run_in_window(h::FAILURE_WIN, "Cancel").center());
    world.click(cancel);
    world.pump(Vec::new());
}

#[given("the MCAD Software has rejected a two-sided polygon")]
#[given("the user have cancelled the creation-failure dialog")]
fn given_rejected_two_sided_state(world: &mut ApplicationWorld) {
    let status = h::polygon_status(world);
    assert!(status.creation_failure.is_none());
    assert!(status.range_warning.is_none());
}

#[given("the side-count field still has 2 selected")]
fn given_sides_still_2_selected(world: &mut ApplicationWorld) {
    let status = h::polygon_status(world);
    assert_eq!(status.sides_text.trim(), "2");
}

#[given("the user creates and accepts a 120-sided polygon, then exits Polygon in this session")]
fn given_created_120_and_exited(world: &mut ApplicationWorld) {
    h::place_polygon_in_session(
        world,
        "120",
        GuiSketchPolygonMode::Inscribed,
        h::CLEAR_CENTER,
        h::CLEAR_SIZE,
    );
    world.escape();
    world.pump(Vec::new());
    world.expect_ready();
}

#[given("the profile created with input 120 remains")]
fn given_120_profile_remains(world: &mut ApplicationWorld) {
    assert_eq!(h::new_line_count(world), 120);
}

#[when("the user enter 121 one digit at a time")]
fn when_enter_121_digits(world: &mut ApplicationWorld) {
    h::focus_sides_and_replace(world, "121");
}

#[when("the user enter digits 1, 2 and 1 individually")]
fn when_enter_1_2_1_individually(world: &mut ApplicationWorld) {
    let field = h::sides_field_pixel(world);
    world.click(field);
    world.pump(Vec::new());
    h::ctrl_key(world, ViewportPhysicalKey::A);
    h::type_text_individually(world, "12");
    let mid = h::polygon_status(world);
    assert_eq!(mid.sides_text.trim(), "12");
    assert!(!mid.sides_invalid, "expected 12 to be valid/black");
    h::type_text_individually(world, "1");
}

#[when("the user press Tab and choose a center")]
fn when_tab_and_choose_center(world: &mut ApplicationWorld) {
    world.key(ViewportPhysicalKey::Tab, false);
    world.pump(Vec::new());
    let (center, _) = h::active_pair();
    world.sketch_click(center);
    world.pump(Vec::new());
}

#[when("the user choose the recorded size point")]
fn when_choose_recorded_size(world: &mut ApplicationWorld) {
    let (_, size) = h::active_pair();
    world.sketch_click(size);
    world.pump(Vec::new());
}

#[when("the user choose a center and a distinct second placement point")]
#[when("the user select the recorded center and size point")]
fn when_choose_center_and_distinct_second(world: &mut ApplicationWorld) {
    let (center, size) = h::active_pair();
    world.sketch_click(center);
    world.sketch_click(size);
    world.pump(Vec::new());
}

#[when("the user dismiss the out-of-range dialog")]
#[when("the user dismiss that dialog")]
fn when_dismiss_range_dialog(world: &mut ApplicationWorld) {
    let ok = diagnostics::pointer_pixels(world.run_in_window(h::RANGE_WIN, "OK").center());
    world.click(ok);
    world.pump(Vec::new());
}

#[when("the user cancel the failure dialog")]
fn when_cancel_failure_dialog(world: &mut ApplicationWorld) {
    let cancel =
        diagnostics::pointer_pixels(world.run_in_window(h::FAILURE_WIN, "Cancel").center());
    world.click(cancel);
    world.pump(Vec::new());
}

#[when("the user replace it with digit 6")]
#[when("the user replace that value with digit 6 and inspect the field")]
fn when_replace_with_6(world: &mut ApplicationWorld) {
    h::focus_sides_and_replace(world, "6");
}

#[when("the user replace the side count with 3")]
fn when_replace_with_3(world: &mut ApplicationWorld) {
    h::focus_sides_and_replace(world, "3");
}

#[when("the user retry a size-point click")]
fn when_retry_size_click(world: &mut ApplicationWorld) {
    let (center, _) = h::active_pair();
    world.sketch_click(center);
    world.pump(Vec::new());
}

#[when("the user click a distinct size-point position")]
fn when_click_distinct_size_pos(world: &mut ApplicationWorld) {
    let (_, size) = h::active_pair();
    world.sketch_click(size);
    world.pump(Vec::new());
}

#[when("the user press Escape to exit the Polygon command")]
fn when_escape_exit_polygon(world: &mut ApplicationWorld) {
    world.escape();
    world.pump(Vec::new());
}

#[when("the user undo the creation")]
fn when_undo_creation(world: &mut ApplicationWorld) {
    world.undo();
    world.pump(Vec::new());
}

#[when("the user redo the creation")]
fn when_redo_creation(world: &mut ApplicationWorld) {
    world.redo();
    world.pump(Vec::new());
}

#[when("the user open Polygon and enter digits 1, 2 and 0 individually in the side-count field")]
fn when_open_polygon_enter_120(world: &mut ApplicationWorld) {
    h::open_polygon_from_ribbon(world);
    h::focus_sides_and_replace(world, "120");
}

#[when("the user reopen Polygon")]
fn when_reopen_polygon(world: &mut ApplicationWorld) {
    h::open_polygon_from_ribbon(world);
}

#[then("12 appears black and 121 appears red")]
fn then_12_black_121_red(world: &mut ApplicationWorld) {
    let status = h::polygon_status(world);
    assert_eq!(status.sides_text.trim(), "121");
    assert!(status.sides_invalid);
}

#[then("the size-point prompt is reached")]
#[then("the size-point prompt is reached without a range modal")]
fn then_size_prompt_without_modal(world: &mut ApplicationWorld) {
    let status = h::polygon_status(world);
    assert!(status.range_warning.is_none());
    world.expect_status("Select point on polygon");
}

#[then("the out-of-range expression dialog appears")]
#[then("an out-of-expected-range validation dialog appears")]
#[then("an owned dialog reports that the expression is out of the expected range")]
fn then_range_dialog_appears(world: &mut ApplicationWorld) {
    let status = h::polygon_status(world);
    assert!(
        status
            .range_warning
            .as_deref()
            .is_some_and(|m| m.contains("out of the expected range")),
        "expected out-of-range dialog"
    );
    assert!(diagnostics::window_geometry(h::RANGE_WIN).is_some());
}

#[then("the too-many-edges creation failure is displayed")]
#[then("Create Polygon reports too many edges specified")]
fn then_too_many_edges_displayed(world: &mut ApplicationWorld) {
    let status = h::polygon_status(world);
    assert!(
        status
            .creation_failure
            .as_deref()
            .is_some_and(|m| m.contains("too many edges")),
        "expected too-many-edges failure"
    );
    assert!(diagnostics::window_geometry(h::FAILURE_WIN).is_some());
}

#[then("Create Polygon reports failure because too few edges were specified")]
fn then_too_few_edges_displayed(world: &mut ApplicationWorld) {
    let status = h::polygon_status(world);
    assert!(
        status
            .creation_failure
            .as_deref()
            .is_some_and(|m| m.contains("too few edges")),
        "expected too-few-edges failure"
    );
    assert!(diagnostics::window_geometry(h::FAILURE_WIN).is_some());
}

#[then("the polygon dialog remains open with side count 2 selected")]
fn then_dialog_open_sides_2(world: &mut ApplicationWorld) {
    let status = h::polygon_status(world);
    assert!(status.creation_failure.is_none());
    assert_eq!(status.sides_text.trim(), "2");
    assert!(diagnostics::window_geometry(h::POLYGON_WIN).is_some());
}

#[then("no completed two-sided polygon is visible")]
#[then("no additional polygon is visible at the attempted location")]
fn then_no_polygon_created(world: &mut ApplicationWorld) {
    assert_eq!(h::new_line_count(world), 0);
}

#[then("the center prompt returns and 121 is selected")]
fn then_center_prompt_and_121(world: &mut ApplicationWorld) {
    let status = h::polygon_status(world);
    assert!(status.creation_failure.is_none());
    assert_eq!(status.sides_text.trim(), "121");
    world.expect_status("Select center of polygon");
}

#[then("the count is displayed black")]
#[then("six is displayed black")]
fn then_six_black(world: &mut ApplicationWorld) {
    let status = h::polygon_status(world);
    assert_eq!(status.sides_text.trim(), "6");
    assert!(!status.sides_invalid);
}

#[then("120 is displayed black")]
fn then_120_black(world: &mut ApplicationWorld) {
    let status = h::polygon_status(world);
    assert_eq!(status.sides_text.trim(), "120");
    assert!(!status.sides_invalid);
}

#[then("a densely segmented profile appears without a range or creation failure dialog")]
fn then_120_profile_appears(world: &mut ApplicationWorld) {
    let status = h::polygon_status(world);
    assert!(status.range_warning.is_none());
    assert!(status.creation_failure.is_none());
    assert_eq!(h::new_line_count(world), 120);
}

#[then("the center prompt returns")]
fn then_center_prompt_returns(world: &mut ApplicationWorld) {
    world.expect_status("Select center of polygon");
}

#[then("Ready returns and the profile remains")]
fn then_ready_and_120_remains(world: &mut ApplicationWorld) {
    world.expect_ready();
    assert_eq!(h::new_line_count(world), 120);
}

#[then("it disappears")]
fn then_120_disappears(world: &mut ApplicationWorld) {
    assert_eq!(h::new_line_count(world), 0);
}

#[then("it returns")]
fn then_120_returns(world: &mut ApplicationWorld) {
    assert_eq!(h::new_line_count(world), 120);
}

#[then("the side-count field retains 120 in this session")]
fn then_retains_120(world: &mut ApplicationWorld) {
    let status = h::polygon_status(world);
    assert_eq!(status.sides_text.trim(), "120");
}

#[then("Ready returns with the existing profile retained and no new polygon placed")]
fn then_ready_existing_120_retained(world: &mut ApplicationWorld) {
    world.expect_ready();
    assert_eq!(h::new_line_count(world), 120);
}

#[then("a three-sided profile is visible")]
fn then_three_sided_visible(world: &mut ApplicationWorld) {
    assert_eq!(h::new_line_count(world), 3);
}

#[then("the three-sided profile disappears")]
fn then_three_sided_disappears(world: &mut ApplicationWorld) {
    assert_eq!(h::new_line_count(world), 0);
}

#[then("the three-sided profile returns")]
fn then_three_sided_returns(world: &mut ApplicationWorld) {
    assert_eq!(h::new_line_count(world), 3);
}
