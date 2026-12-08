// SPDX-License-Identifier: GPL-2.0-only
//! Scenarios `rotate-17`, `rotate-18`, `rotate-20`, `rotate-21`, `rotate-22`, `rotate-23`.
use super::{ApplicationWorld, diagnostics, rotate_helpers as h};
use crate::work_sketch::HeadSketchWork;
use cucumber::{given, then, when};
use oblikovati_gui::{GuiSketchRotateDimPolicy, GuiSketchRotateGeomPolicy, GuiSketchRotateStage};

#[given("the user opens Rotate with Copy, Precise Input and optimization off")]
fn open_rotate_all_off(world: &mut ApplicationWorld) {
    let before = h::all_line_endpoints(world);
    h::ROTATE_MEM.with(|m| m.borrow_mut().line_points_before = before);
    h::open_rotate(world);
    h::set_rotate_policies(
        world,
        GuiSketchRotateDimPolicy::Prompt,
        GuiSketchRotateGeomPolicy::Prompt,
    );
    h::ensure_rotate_options(world, false, false, false);
}

#[when("the diagonal and horizontal line are selected by separate ordinary clicks")]
fn select_diagonal_and_horizontal(world: &mut ApplicationWorld) {
    let p0 = h::line_midpoint_pixel(world, 0);
    let p1 = h::line_midpoint_pixel(world, 1);
    world.sketch_click(p0);
    world.sketch_click(p1);
}

#[then("both remain highlighted while Select is active")]
fn both_highlighted_select_active(world: &mut ApplicationWorld) {
    let status = world.state().sketch_rotate.expect("Rotate open");
    assert_eq!(status.stage, GuiSketchRotateStage::Geometry);
    assert_eq!(status.selection_count, 2);
}

#[when(
    "the diagonal's lower endpoint is supplied as the common center and the constraint prompt is answered Yes"
)]
fn diag_lower_center_and_yes(world: &mut ApplicationWorld) {
    h::click_rotate_center_point(world);
    let [lower, _] = h::line_endpoints(world, 0);
    let px = h::sketch_pixel(world, lower);
    world.sketch_click(px);
    let yes = world.run_in_window("Remove Constraints", "Yes").center();
    world.click(diagnostics::pointer_pixels(yes));
}

#[when("keys 9 and 0 and slash are entered separately")]
fn enter_9_0_slash(world: &mut ApplicationWorld) {
    h::enter_angle_digits(world, &["9", "0", "/"]);
}

#[then("90/ is red and Apply is disabled")]
fn expr_90_slash_red_disabled(world: &mut ApplicationWorld) {
    let status = world.state().sketch_rotate.expect("Rotate open");
    assert_eq!(status.angle, "90/");
    assert!(status.angle_invalid);
    assert!(!status.apply_enabled);
}

#[when("2 is appended")]
fn append_2(world: &mut ApplicationWorld) {
    h::enter_angle_digits(world, &["2"]);
}

#[then("90/2 is valid and Apply is enabled with a changed paired-source preview")]
fn expr_90_2_valid_preview(world: &mut ApplicationWorld) {
    let status = world.state().sketch_rotate.expect("Rotate open");
    assert_eq!(status.angle, "90/2");
    assert!(!status.angle_invalid);
    assert!(status.apply_enabled);
    assert!(world.app().owner.sketch_preview().is_some());
}

#[given(
    "the user selects both lines, chooses the diagonal's lower endpoint as center and answers Yes to the constraint prompt"
)]
fn setup_select_both_center_yes(world: &mut ApplicationWorld) {
    select_diagonal_and_horizontal(world);
    diag_lower_center_and_yes(world);
}

#[given("the user enters 90/2 in Angle, leaving a valid two-source preview")]
fn setup_enter_90_over_2(world: &mut ApplicationWorld) {
    h::enter_angle_digits(world, &["9", "0", "/", "2"]);
    expr_90_2_valid_preview(world);
}

#[when("Apply then Done are clicked")]
fn apply_then_done(world: &mut ApplicationWorld) {
    h::click_rotate_apply(world);
    let after = h::all_line_endpoints(world);
    h::ROTATE_MEM.with(|m| m.borrow_mut().line_points_after = after);
    h::click_rotate_done(world);
}

#[then("the vertical and rising-diagonal result remains")]
fn vertical_and_rising_diagonal(world: &mut ApplicationWorld) {
    let lines = h::all_line_endpoints(world);
    let [d0, d1] = lines[0];
    let [h0, h1] = lines[1];
    assert!(
        (d1[0] - d0[0]).abs() < 1e-4,
        "expected vertical first line: {d0:?} -> {d1:?}"
    );
    assert!(
        h1[1] > h0[1] + 5.0,
        "expected rising diagonal second line: {h0:?} -> {h1:?}"
    );
}

#[then("both prior source positions return together")]
#[then("the previous visible fixture is restored")]
fn both_prior_sources_return(world: &mut ApplicationWorld) {
    let before = h::ROTATE_MEM.with(|m| m.borrow().line_points_before.clone());
    assert_eq!(h::all_line_endpoints(world), before);
}

#[then("both rotated positions return together")]
fn both_rotated_positions_return(world: &mut ApplicationWorld) {
    let after = h::ROTATE_MEM.with(|m| m.borrow().line_points_after.clone());
    assert_eq!(h::all_line_endpoints(world), after);
}

#[given("the connected rectangle has perpendicular relations")]
fn connected_rect_has_perp(world: &mut ApplicationWorld) {
    let before = h::all_line_endpoints(world);
    assert_eq!(before.len(), 4);
    assert_eq!(world.edited_geometry().constraints().len(), 3);
    h::ROTATE_MEM.with(|m| m.borrow_mut().line_points_before = before);
}

#[given("Rotate has Copy, Precise Input and optimization off")]
fn rotate_options_all_off(world: &mut ApplicationWorld) {
    h::open_rotate(world);
    h::ensure_rotate_options(world, false, false, false);
}

#[when("both constraint policies are set to Always")]
fn policies_set_always(world: &mut ApplicationWorld) {
    h::set_rotate_policies(
        world,
        GuiSketchRotateDimPolicy::Always,
        GuiSketchRotateGeomPolicy::Always,
    );
}

#[when("the rectangle upper edge and its left-endpoint center are selected")]
#[when("the same edge and center are selected")]
fn rect_upper_edge_and_left_center(world: &mut ApplicationWorld) {
    let mid = h::line_midpoint_pixel(world, 2);
    world.sketch_click(mid);
    h::click_rotate_center_point(world);
    let [_, left] = h::line_endpoints(world, 2);
    let px = h::sketch_pixel(world, left);
    world.sketch_click(px);
}

#[then("Angle entry becomes available without a question")]
fn angle_available_no_question(world: &mut ApplicationWorld) {
    let status = world.state().sketch_rotate.expect("Rotate open");
    assert_eq!(status.stage, GuiSketchRotateStage::Angle);
    assert!(diagnostics::window_geometry("Remove Constraints").is_none());
}

#[when("individual keys enter 15 and Apply then Done are clicked")]
fn enter_15_apply_done(world: &mut ApplicationWorld) {
    h::enter_angle_digits(world, &["1", "5"]);
    h::click_rotate_apply(world);
    h::click_rotate_done(world);
}

#[then(
    "the upper edge remains visibly sloping while the other rectangle sides keep their prior positions"
)]
fn upper_edge_sloping_others_unchanged(world: &mut ApplicationWorld) {
    let before = h::ROTATE_MEM.with(|m| m.borrow().line_points_before.clone());
    let after = h::all_line_endpoints(world);
    assert_eq!(after[0], before[0], "bottom edge changed");
    assert_eq!(after[1], before[1], "right edge changed");
    assert_eq!(after[3], before[3], "left edge changed");
    let [u0, u1] = after[2];
    assert!(
        (u0[1] - u1[1]).abs() > 0.1,
        "expected sloping upper edge, got {u0:?} -> {u1:?}"
    );
}

#[then("the upper edge returns to its horizontal position")]
fn upper_edge_returns_horizontal(world: &mut ApplicationWorld) {
    let [u0, u1] = h::line_endpoints(world, 2);
    assert!(
        (u0[1] - u1[1]).abs() < 1e-6,
        "expected horizontal upper edge, got {u0:?} -> {u1:?}"
    );
}

#[given(
    "the user applies a 15-degree rotation to the upper edge under both Always policies, closes Rotate and undoes the rotation"
)]
fn setup_always_15_undo(world: &mut ApplicationWorld) {
    connected_rect_has_perp(world);
    rotate_options_all_off(world);
    policies_set_always(world);
    rect_upper_edge_and_left_center(world);
    enter_15_apply_done(world);
    world.undo();
}

#[given("reopened Rotate retains both Always policies")]
fn reopened_retains_always(world: &mut ApplicationWorld) {
    h::open_rotate(world);
    let status = world.state().sketch_rotate.expect("Rotate open");
    assert_eq!(status.dim_policy, GuiSketchRotateDimPolicy::Always);
    assert_eq!(status.geom_policy, GuiSketchRotateGeomPolicy::Always);
}

#[when("only dimensional relaxation is set to If No Equation")]
fn dim_policy_if_no_equation(world: &mut ApplicationWorld) {
    h::set_rotate_policies(
        world,
        GuiSketchRotateDimPolicy::IfNoEquation,
        GuiSketchRotateGeomPolicy::Always,
    );
}

#[when("individual keys enter 15 and Apply is clicked")]
fn enter_15_and_apply(world: &mut ApplicationWorld) {
    h::enter_angle_digits(world, &["1", "5"]);
    h::click_rotate_apply(world);
}

#[then("Rotate returns to geometry selection without a question or error")]
fn rotate_returns_geom_no_question_error(world: &mut ApplicationWorld) {
    let status = world.state().sketch_rotate.expect("Rotate open");
    assert_eq!(status.stage, GuiSketchRotateStage::Geometry);
    assert!(diagnostics::window_geometry("Remove Constraints").is_none());
    assert!(diagnostics::window_geometry("Rotate could not be completed").is_none());
}

#[then("the upper edge has the sloping result")]
fn upper_edge_has_sloping_result(world: &mut ApplicationWorld) {
    let [u0, u1] = h::line_endpoints(world, 2);
    assert!((u0[1] - u1[1]).abs() > 0.1);
}

#[then("no equation-linked conditional contrast is claimed")]
fn no_equation_contrast_claimed(world: &mut ApplicationWorld) {
    let status = world.state().sketch_rotate.expect("Rotate open");
    assert_eq!(status.dim_policy, GuiSketchRotateDimPolicy::IfNoEquation);
    assert_eq!(status.geom_policy, GuiSketchRotateGeomPolicy::Always);
    assert_eq!(status.stage, GuiSketchRotateStage::Geometry);
}

#[given("the diagonal is selected in Rotate and the command is requesting a center")]
fn diagonal_selected_requesting_center(world: &mut ApplicationWorld) {
    h::open_rotate(world);
    h::ensure_rotate_options(world, false, false, false);
    let mid = h::line_midpoint_pixel(world, 0);
    world.sketch_click(mid);
    h::click_rotate_center_point(world);
}

#[when("Precise Input is enabled and Absolute selected and Reset to Origin clicked")]
fn precise_enabled_abs_reset_origin(world: &mut ApplicationWorld) {
    h::set_rotate_checkbox(world, "PreciseInput", true);
    h::set_reference_mode(world, "Absolute");
    let reset = world
        .run_in_window("Precise Input", "ResettoOrigin")
        .center();
    world.click(diagnostics::pointer_pixels(reset));
}

#[when("individual keys replace X and Y with zero and Return is pressed")]
fn replace_xy_zero_return(world: &mut ApplicationWorld) {
    h::enter_precise_xy(world, "0", "0");
}

#[then("the toolbar retains X 0 and Y 0 while Angle remains blank and Apply disabled")]
fn toolbar_retains_x0_y0_angle_blank(world: &mut ApplicationWorld) {
    let toolbar = world.window_text("Precise Input");
    assert!(toolbar.contains('0'), "expected 0 in toolbar: {toolbar:?}");
    let status = world.state().sketch_rotate.expect("Rotate open");
    assert!(status.angle.is_empty());
    assert!(!status.apply_enabled);
}

#[when("the toolbar settings menu is opened")]
fn open_toolbar_settings_menu(world: &mut ApplicationWorld) {
    let button = world.run_in_window("Precise Input", "...").center();
    world.click(diagnostics::pointer_pixels(button));
}

#[then("Pin Mini-Toolbar Position and Auto Fade and Close are listed")]
fn toolbar_menu_items_listed(world: &mut ApplicationWorld) {
    for item in ["PinMini-ToolbarPosition", "AutoFade", "Close"] {
        assert!(
            world.frame.runs.iter().any(|r| r.text == item),
            "expected {item} in toolbar settings menu"
        );
    }
}

#[when("Close is chosen")]
fn toolbar_close_chosen(world: &mut ApplicationWorld) {
    world.click_text("Close");
}

#[then("the toolbar disappears and Angle entry with enabled Apply is exposed")]
fn toolbar_gone_angle_exposed(world: &mut ApplicationWorld) {
    assert!(diagnostics::window_geometry("Precise Input").is_none());
    let status = world.state().sketch_rotate.expect("Rotate open");
    assert_eq!(status.stage, GuiSketchRotateStage::Angle);
    assert!(status.apply_enabled);
}

#[then("Precise Input remains checked in this reference")]
fn precise_input_remains_checked(world: &mut ApplicationWorld) {
    let precise = world.run_in_window("Rotate", "PreciseInput");
    assert!(world.checked_run(precise));
}

#[given("the user opens Rotate, selects the diagonal and requests a rotation center")]
fn setup_rotate_diagonal_center(world: &mut ApplicationWorld) {
    let before = h::all_line_endpoints(world);
    h::ROTATE_MEM.with(|m| m.borrow_mut().line_points_before = before);
    diagonal_selected_requesting_center(world);
}

#[given("the user enables Precise Input, selects Absolute and resets to the sketch origin")]
fn setup_precise_abs_reset(world: &mut ApplicationWorld) {
    precise_enabled_abs_reset_origin(world);
}

#[given("the user enters X 0 and Y 0, presses Return and closes the mini-toolbar")]
fn setup_xy_zero_close_toolbar(world: &mut ApplicationWorld) {
    replace_xy_zero_return(world);
    open_toolbar_settings_menu(world);
    toolbar_close_chosen(world);
}

#[given("Angle entry is exposed")]
fn angle_entry_exposed(world: &mut ApplicationWorld) {
    let status = world.state().sketch_rotate.expect("Rotate open");
    assert_eq!(status.stage, GuiSketchRotateStage::Angle);
    assert!(status.apply_enabled);
}

#[then("Angle clears and the displaced steeper line replaces the original diagonal position")]
fn angle_clears_steeper_diagonal(world: &mut ApplicationWorld) {
    let status = world.state().sketch_rotate.expect("Rotate open");
    assert!(status.angle.is_empty());
    let before = h::ROTATE_MEM.with(|m| m.borrow().line_points_before[0]);
    let after = h::line_endpoints(world, 0);
    let slope_before = (before[1][1] - before[0][1]) / (before[1][0] - before[0][0]);
    let slope_after = (after[1][1] - after[0][1]) / (after[1][0] - after[0][0]);
    assert!(
        slope_after > slope_before + 0.2,
        "expected steeper diagonal: before={slope_before:.3} after={slope_after:.3}"
    );
}

#[then("the horizontal reference remains")]
fn horizontal_reference_remains(world: &mut ApplicationWorld) {
    let before = h::ROTATE_MEM.with(|m| m.borrow().line_points_before[1]);
    assert_eq!(h::line_endpoints(world, 1), before);
}

#[then("the diagonal returns to its prior visible position")]
fn diagonal_returns_prior(world: &mut ApplicationWorld) {
    let before = h::ROTATE_MEM.with(|m| m.borrow().line_points_before[0]);
    assert_eq!(h::line_endpoints(world, 0), before);
}

#[given("Rotate is open with its three checkboxes unchecked")]
fn rotate_open_three_unchecked(world: &mut ApplicationWorld) {
    if !world.edited_geometry().ellipses().is_empty() {
        let geometry = world.edited_geometry();
        let center = geometry
            .point(geometry.ellipses()[0].center())
            .expect("ellipse center")
            .position;
        h::ROTATE_MEM.with(|m| m.borrow_mut().ellipse_center_before = Some(center));
    }
    h::open_rotate(world);
    h::ensure_rotate_options(world, false, false, false);
}

#[when("Optimize for Single Selection is enabled and the ellipse is selected")]
fn optimize_single_select_ellipse(world: &mut ApplicationWorld) {
    h::set_rotate_checkbox(world, "OptimizeforSingleSelection", true);
    let edge = h::ellipse_edge_pixel(world, 0);
    world.sketch_click(edge);
}

#[then("selection automatically advances to Center Point")]
fn advances_to_center_point(world: &mut ApplicationWorld) {
    let status = world.state().sketch_rotate.expect("Rotate open");
    assert_eq!(status.stage, GuiSketchRotateStage::Center);
    assert_eq!(status.selection_count, 1);
}

#[when("Escape is pressed before choosing a center")]
fn escape_before_center(world: &mut ApplicationWorld) {
    h::send_escape(world);
}

#[then("the ellipse remains in its previous visible location")]
fn ellipse_remains_previous(world: &mut ApplicationWorld) {
    let before = h::ROTATE_MEM.with(|m| m.borrow().ellipse_center_before.expect("before"));
    let geometry = world.edited_geometry();
    let current = geometry
        .point(geometry.ellipses()[0].center())
        .expect("center")
        .position;
    assert_eq!(current, before);
}
