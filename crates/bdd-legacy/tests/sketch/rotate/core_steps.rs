// SPDX-License-Identifier: GPL-2.0-only
//! Scenarios `rotate-01` through `rotate-09` (circle, validation, cancel, undo/redo, copy, ellipse).
use super::{ApplicationWorld, diagnostics, rotate_helpers as h};
use crate::work_sketch::HeadSketchWork;
use cucumber::{given, then, when};
use oblikovati_gui::GuiSketchRotateStage;

#[given("the circle is selected in Rotate with the sketch origin as center")]
fn circle_selected_origin_center(world: &mut ApplicationWorld) {
    let geometry = world.edited_geometry();
    let center = geometry
        .point(geometry.circles()[0].center)
        .expect("circle center")
        .position;
    h::ROTATE_MEM.with(|m| m.borrow_mut().circle_center_before = Some(center));
    h::open_rotate(world);
    h::ensure_rotate_options(world, false, false, false);
    let edge = h::circle_edge_pixel(world, 0);
    world.sketch_click(edge);
    h::click_rotate_center_point(world);
    let origin = h::origin_pixel(world);
    world.sketch_click(origin);
    assert_eq!(
        world.state().sketch_rotate.expect("Rotate").stage,
        GuiSketchRotateStage::Angle
    );
}

#[when("angle digits 9 and 0 are entered separately")]
fn enter_angle_9_0(world: &mut ApplicationWorld) {
    h::enter_angle_digits(world, &["9", "0"]);
}

#[then("a rotated preview is visible")]
fn rotated_preview_visible(world: &mut ApplicationWorld) {
    assert!(
        world.app().owner.sketch_preview().is_some(),
        "expected a visible rotated preview"
    );
}

#[when("Apply is clicked with Copy unchecked")]
fn apply_with_copy_unchecked(world: &mut ApplicationWorld) {
    h::set_rotate_checkbox(world, "Copy", false);
    h::click_rotate_apply(world);
}

#[then("the circle is visibly displaced from its prior position")]
fn circle_displaced(world: &mut ApplicationWorld) {
    let before = h::ROTATE_MEM.with(|m| m.borrow().circle_center_before.expect("before"));
    let geometry = world.edited_geometry();
    let after = geometry
        .point(geometry.circles()[0].center)
        .expect("circle center")
        .position;
    let dist = ((after[0] - before[0]).powi(2) + (after[1] - before[1]).powi(2)).sqrt();
    assert!(
        dist > 0.1,
        "expected displaced circle: {before:?} -> {after:?}"
    );
    h::ROTATE_MEM.with(|m| m.borrow_mut().circle_center_after = Some(after));
}

#[then("Angle clears while Rotate stays open")]
fn angle_clears_rotate_open(world: &mut ApplicationWorld) {
    let status = world
        .state()
        .sketch_rotate
        .expect("Rotate should stay open");
    assert!(
        status.angle.is_empty(),
        "expected blank Angle, got {:?}",
        status.angle
    );
    assert!(!status.apply_enabled, "expected Apply disabled after Apply");
}

#[then("Rotate closes")]
fn rotate_closes(world: &mut ApplicationWorld) {
    assert!(
        world.state().sketch_rotate.is_none(),
        "expected Rotate closed"
    );
}

#[given("the standalone line is selected in Rotate with Copy off and the sketch origin as center")]
fn standalone_line_selected_origin(world: &mut ApplicationWorld) {
    let before = h::all_line_endpoints(world);
    h::ROTATE_MEM.with(|m| m.borrow_mut().line_points_before = before);
    h::open_rotate(world);
    h::ensure_rotate_options(world, false, false, false);
    let mid = h::line_midpoint_pixel(world, 0);
    world.sketch_click(mid);
    h::click_rotate_center_point(world);
    let origin = h::origin_pixel(world);
    world.sketch_click(origin);
}

#[when("angle digits 3, 6 and 0 are entered separately")]
fn enter_angle_3_6_0(world: &mut ApplicationWorld) {
    h::enter_angle_digits(world, &["3", "6", "0"]);
}

#[then("360 is red and Apply is disabled")]
#[then("the final 360 text is red and Apply is disabled")]
fn angle_360_red_apply_disabled(world: &mut ApplicationWorld) {
    let status = world.state().sketch_rotate.expect("Rotate open");
    assert_eq!(status.angle, "360");
    assert!(status.angle_invalid, "expected 360 marked invalid/red");
    assert!(!status.apply_enabled, "expected Apply disabled for 360");
}

#[then("clicking disabled Apply leaves the dialog in place without a popup")]
fn clicking_disabled_apply_noop(world: &mut ApplicationWorld) {
    h::click_rotate_apply(world);
    let status = world.state().sketch_rotate.expect("Rotate still open");
    assert_eq!(status.stage, GuiSketchRotateStage::Angle);
    assert_eq!(status.angle, "360");
    assert!(diagnostics::window_geometry("Rotate could not be completed").is_none());
}

#[when("the entire field is replaced with 0")]
#[when("the user replace the entire Angle field with 0")]
fn replace_angle_with_0(world: &mut ApplicationWorld) {
    h::replace_angle_field(world, "0");
}

#[then("Apply becomes enabled")]
#[then("the value is normal and Apply is enabled")]
fn apply_becomes_enabled(world: &mut ApplicationWorld) {
    if super::super::diagnostics::window_geometry("Geometry Properties").is_some() {
        assert!(
            world.run_is_enabled("Apply"),
            "expected Geometry Properties Apply enabled"
        );
        return;
    }
    let status = world.state().sketch_rotate.expect("Rotate open");
    assert!(!status.angle_invalid, "expected valid Angle");
    assert!(status.apply_enabled, "expected Apply enabled");
}

#[then("applying zero clears Angle without visible line displacement")]
fn apply_zero_no_displacement(world: &mut ApplicationWorld) {
    h::click_rotate_apply(world);
    let status = world.state().sketch_rotate.expect("Rotate stays open");
    assert!(status.angle.is_empty());
    let before = h::ROTATE_MEM.with(|m| m.borrow().line_points_before.clone());
    assert_eq!(h::all_line_endpoints(world), before);
}

#[given(
    "the user has applied a 90-degree copy of the diagonal about the sketch origin and closed Rotate"
)]
fn applied_90_copy_diagonal(world: &mut ApplicationWorld) {
    h::open_rotate(world);
    h::ensure_rotate_options(world, true, false, false);
    let mid = h::line_midpoint_pixel(world, 0);
    world.sketch_click(mid);
    h::click_rotate_center_point(world);
    let origin = h::origin_pixel(world);
    world.sketch_click(origin);
    h::enter_angle_digits(world, &["9", "0"]);
    h::click_rotate_apply(world);
    h::click_rotate_done(world);
    let after = h::all_line_endpoints(world);
    assert_eq!(after.len(), 2, "expected source + 90-degree copy");
    h::ROTATE_MEM.with(|m| m.borrow_mut().line_points_before = after);
}

#[given("Rotate is reopened with the source diagonal and origin center selected")]
fn rotate_reopened_source_diagonal(world: &mut ApplicationWorld) {
    h::open_rotate(world);
    let mid = h::line_midpoint_pixel(world, 0);
    world.sketch_click(mid);
    h::click_rotate_center_point(world);
    let origin = h::origin_pixel(world);
    world.sketch_click(origin);
}

#[when("angle digits 4 and 5 are entered without clicking Apply")]
fn enter_angle_4_5(world: &mut ApplicationWorld) {
    h::enter_angle_digits(world, &["4", "5"]);
}

#[then("a changed rotation preview appears")]
#[then("a distinct purple rotation preview appears")]
fn changed_rotation_preview_appears(world: &mut ApplicationWorld) {
    assert!(world.app().owner.sketch_preview().is_some());
}

#[then("the preview disappears and the source and earlier copy retain their visible positions")]
fn preview_disappears_source_and_copy_retained(world: &mut ApplicationWorld) {
    assert!(world.app().owner.sketch_preview().is_none());
    let expected = h::ROTATE_MEM.with(|m| m.borrow().line_points_before.clone());
    assert_eq!(h::all_line_endpoints(world), expected);
}

#[given(
    "the user rotated the circle 90 degrees about the sketch origin with Copy off, applied the change and clicked Done"
)]
fn rotated_circle_90_done(world: &mut ApplicationWorld) {
    circle_selected_origin_center(world);
    enter_angle_9_0(world);
    apply_with_copy_unchecked(world);
    circle_displaced(world);
    h::click_rotate_done(world);
}

#[then("the circle returns to its previous visible position")]
fn circle_returns_previous(world: &mut ApplicationWorld) {
    let before = h::ROTATE_MEM.with(|m| m.borrow().circle_center_before.expect("before"));
    let geometry = world.edited_geometry();
    let current = geometry
        .point(geometry.circles()[0].center)
        .expect("center")
        .position;
    assert!((current[0] - before[0]).abs() < 1e-6 && (current[1] - before[1]).abs() < 1e-6);
}

#[then("the circle returns to its rotated visible position")]
fn circle_returns_rotated(world: &mut ApplicationWorld) {
    let after = h::ROTATE_MEM.with(|m| m.borrow().circle_center_after.expect("after"));
    let geometry = world.edited_geometry();
    let current = geometry
        .point(geometry.circles()[0].center)
        .expect("center")
        .position;
    assert!((current[0] - after[0]).abs() < 1e-6 && (current[1] - after[1]).abs() < 1e-6);
}

#[given("the sketch contains an unselected circle")]
fn sketch_has_unselected_circle(world: &mut ApplicationWorld) {
    assert_eq!(world.edited_geometry().circles().len(), 1);
}

#[when("Rotate is opened with no geometry selected")]
fn rotate_opened_no_geometry(world: &mut ApplicationWorld) {
    h::open_rotate(world);
    h::ensure_rotate_options(world, false, false, false);
}

#[then("Precise Input, Copy and Optimize for Single Selection are unchecked")]
fn rotate_three_checkboxes_unchecked(world: &mut ApplicationWorld) {
    for label in ["Copy", "PreciseInput", "OptimizeforSingleSelection"] {
        let run = world.run_in_window("Rotate", label);
        assert!(!world.checked_run(run), "expected {label} unchecked");
    }
}

#[then("Angle is blank and Apply is disabled before the required selections")]
#[then("Angle is blank and Apply is disabled")]
fn angle_blank_apply_disabled(world: &mut ApplicationWorld) {
    let status = world.state().sketch_rotate.expect("Rotate open");
    assert!(status.angle.is_empty());
    assert!(!status.apply_enabled);
}

#[when("geometry and a center are selected")]
fn geometry_and_center_selected(world: &mut ApplicationWorld) {
    let edge = h::circle_edge_pixel(world, 0);
    world.sketch_click(edge);
    h::click_rotate_center_point(world);
    let origin = h::origin_pixel(world);
    world.sketch_click(origin);
}

#[then("Angle shows selected zero and Apply becomes available")]
#[then("Angle shows selected zero and Apply is enabled")]
fn angle_shows_selected_zero_apply_enabled(world: &mut ApplicationWorld) {
    let status = world.state().sketch_rotate.expect("Rotate open");
    assert!(
        status.angle.starts_with('0'),
        "expected zero, got {:?}",
        status.angle
    );
    assert!(status.apply_enabled);
}

#[given("the standalone diagonal line is visible")]
fn standalone_diagonal_visible(world: &mut ApplicationWorld) {
    let before = h::all_line_endpoints(world);
    assert_eq!(before.len(), 1);
    h::ROTATE_MEM.with(|m| m.borrow_mut().line_points_before = before);
}

#[when("the user open Rotate, select that line and choose the origin region as center")]
fn open_rotate_select_line_origin(world: &mut ApplicationWorld) {
    h::open_rotate(world);
    h::ensure_rotate_options(world, false, false, false);
    let mid = h::line_midpoint_pixel(world, 0);
    world.sketch_click(mid);
    h::click_rotate_center_point(world);
    let origin = h::origin_pixel(world);
    world.sketch_click(origin);
}

#[when("enter 9 followed by 0 into Angle")]
fn enter_9_0_into_angle(world: &mut ApplicationWorld) {
    h::enter_angle_digits(world, &["9", "0"]);
}

#[then("the dialog previews the rotated line")]
fn dialog_previews_rotated_line(world: &mut ApplicationWorld) {
    assert!(world.app().owner.sketch_preview().is_some());
}

#[when("the user enable Copy and click Apply")]
fn enable_copy_and_apply(world: &mut ApplicationWorld) {
    h::set_rotate_checkbox(world, "Copy", true);
    h::click_rotate_apply(world);
}

#[then("Angle clears and Apply is disabled while Rotate remains open")]
fn angle_clears_apply_disabled_open(world: &mut ApplicationWorld) {
    angle_clears_rotate_open(world);
}

#[then(
    "the source diagonal remains and a new interrupted blue line appears above-left of the origin"
)]
fn source_remains_new_above_left(world: &mut ApplicationWorld) {
    let lines = h::all_line_endpoints(world);
    assert_eq!(lines.len(), 2, "expected 2 lines after Copy rotate");
    let copied = lines[1];
    assert!(
        copied[1][0] < 0.0 && copied[1][1] > 0.0,
        "expected copied line above-left of origin, got {copied:?}"
    );
}

#[when("the user press Escape before Apply")]
fn user_press_escape(world: &mut ApplicationWorld) {
    h::send_escape(world);
}

#[then("Rotate closes and both source and copied result remain")]
fn rotate_closes_source_and_copy_remain(world: &mut ApplicationWorld) {
    assert!(world.state().sketch_rotate.is_none());
    assert_eq!(h::all_line_endpoints(world).len(), 2);
}

#[when("the user undo and inspect the settled state")]
fn user_undo_inspect(world: &mut ApplicationWorld) {
    world.undo();
}

#[then("the new line disappears and the source remains")]
fn new_line_disappears_source_remains(world: &mut ApplicationWorld) {
    assert_eq!(h::all_line_endpoints(world).len(), 1);
}

#[when("the user immediately redo and inspect the settled state")]
fn user_redo_inspect(world: &mut ApplicationWorld) {
    world.redo();
}

#[then("the copied line returns")]
fn copied_line_returns(world: &mut ApplicationWorld) {
    assert_eq!(h::all_line_endpoints(world).len(), 2);
}

#[given(
    "the user has enabled Precise Input, applied a 90-degree copy of the diagonal about the sketch origin and closed Rotate"
)]
fn enabled_precise_applied_90_copy(world: &mut ApplicationWorld) {
    h::open_rotate(world);
    h::ensure_rotate_options(world, true, true, false);
    let mid = h::line_midpoint_pixel(world, 0);
    world.sketch_click(mid);
    h::click_rotate_center_point(world);
    let origin = h::origin_pixel(world);
    world.sketch_click(origin);
    h::enter_angle_digits(world, &["9", "0"]);
    h::click_rotate_apply(world);
    h::click_rotate_done(world);
    h::ROTATE_MEM.with(|m| m.borrow_mut().line_points_before = h::all_line_endpoints(world));
}

#[given("the source line and committed copy are visible")]
#[given("the source and copied line are visible")]
fn source_and_copy_visible(world: &mut ApplicationWorld) {
    assert_eq!(h::all_line_endpoints(world).len(), 2);
}

#[when("the user reopen Rotate")]
fn user_reopen_rotate(world: &mut ApplicationWorld) {
    h::open_rotate(world);
}

#[then("Copy is unchecked and Precise Input is checked")]
fn copy_unchecked_precise_checked(world: &mut ApplicationWorld) {
    let copy = world.run_in_window("Rotate", "Copy");
    let precise = world.run_in_window("Rotate", "PreciseInput");
    assert!(!world.checked_run(copy), "expected Copy reset to unchecked");
    assert!(world.checked_run(precise), "expected Precise Input checked");
}

#[when("the user select the original diagonal and recorded origin region as center")]
fn select_original_diagonal_origin(world: &mut ApplicationWorld) {
    let mid = h::line_midpoint_pixel(world, 0);
    world.sketch_click(mid);
    h::click_rotate_center_point(world);
    let origin = h::origin_pixel(world);
    world.sketch_click(origin);
}

#[when("enter 4 followed by 5 in Angle")]
fn enter_4_5_in_angle(world: &mut ApplicationWorld) {
    h::enter_angle_digits(world, &["4", "5"]);
}

#[then("Rotate and its coordinate toolbar close")]
fn rotate_and_toolbar_close(world: &mut ApplicationWorld) {
    assert!(world.state().sketch_rotate.is_none());
    assert!(diagnostics::window_geometry("Precise Input").is_none());
}

#[then("the preview disappears while the source and earlier copy remain at their prior locations")]
fn preview_disappears_prior_locations(world: &mut ApplicationWorld) {
    preview_disappears_source_and_copy_retained(world);
}

#[when("the user click the empty canvas location")]
fn click_empty_canvas(world: &mut ApplicationWorld) {
    let empty = h::sketch_pixel(world, [25.0, -25.0]);
    world.sketch_click(empty);
}

#[then("the candidate selector clears")]
fn candidate_selector_clears(world: &mut ApplicationWorld) {
    world.expect_status("Ready");
}

#[when("the user open Rotate with Copy unchecked and select the line and recorded origin region")]
fn open_rotate_copy_off_select_line(world: &mut ApplicationWorld) {
    h::open_rotate(world);
    h::ensure_rotate_options(world, false, false, false);
    select_original_diagonal_origin(world);
}

#[when("enter Angle digits 3, 6 and 0 separately")]
fn enter_angle_360_user(world: &mut ApplicationWorld) {
    h::enter_angle_digits(world, &["3", "6", "0"]);
}

#[when("the user click disabled Apply")]
fn click_disabled_apply_user(world: &mut ApplicationWorld) {
    h::click_rotate_apply(world);
}

#[then("Rotate stays open with the red value and no validation popup")]
fn rotate_stays_open_red_no_popup(world: &mut ApplicationWorld) {
    let status = world.state().sketch_rotate.expect("Rotate open");
    assert!(status.angle_invalid);
    assert!(diagnostics::window_geometry("Rotate could not be completed").is_none());
}

#[then("Angle clears and Apply becomes disabled without visible line displacement")]
fn angle_clears_apply_disabled_no_move(world: &mut ApplicationWorld) {
    let status = world.state().sketch_rotate.expect("Rotate open");
    assert!(status.angle.is_empty());
    assert!(!status.apply_enabled);
    let expected = h::ROTATE_MEM.with(|m| m.borrow().line_points_before.clone());
    assert_eq!(h::all_line_endpoints(world), expected);
}

#[then("Rotate closes and Ready returns")]
fn rotate_closes_ready_returns(world: &mut ApplicationWorld) {
    assert!(world.state().sketch_rotate.is_none());
    world.expect_status("Ready");
}

#[then("the source and earlier copied line remain in their recorded locations")]
fn source_and_copy_recorded(world: &mut ApplicationWorld) {
    let expected = h::ROTATE_MEM.with(|m| m.borrow().line_points_before.clone());
    assert_eq!(h::all_line_endpoints(world), expected);
}
