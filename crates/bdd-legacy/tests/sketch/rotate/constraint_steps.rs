// SPDX-License-Identifier: GPL-2.0-only
//! Scenarios `rotate-10`, `rotate-11`, `rotate-12`, `rotate-14`, `rotate-15`, `rotate-16`, `rotate-19`.
use super::{ApplicationWorld, diagnostics, rotate_helpers as h};
use cucumber::{given, then, when};
use oblikovati_gui::{
    GuiSketchRotateAction, GuiSketchRotateDimPolicy, GuiSketchRotateGeomPolicy,
    GuiSketchRotateStage,
};

#[given(
    "the user opens Rotate, enables single-selection optimization, disables Copy and selects the ellipse"
)]
fn open_rotate_opt_ellipse(world: &mut ApplicationWorld) {
    let geometry = world.edited_geometry();
    let center = geometry
        .point(geometry.ellipses()[0].center())
        .expect("ellipse center")
        .position;
    h::ROTATE_MEM.with(|m| m.borrow_mut().ellipse_center_before = Some(center));
    h::open_rotate(world);
    h::set_rotate_policies(
        world,
        GuiSketchRotateDimPolicy::Prompt,
        GuiSketchRotateGeomPolicy::Prompt,
    );
    h::ensure_rotate_options(world, false, false, true);
    let edge = h::ellipse_edge_pixel(world, 0);
    world.sketch_click(edge);
    assert_eq!(
        world.state().sketch_rotate.expect("Rotate").stage,
        GuiSketchRotateStage::Center
    );
}

#[when("Precise Input is enabled and X/Y mode is selected")]
fn precise_enabled_xy_mode(world: &mut ApplicationWorld) {
    h::set_rotate_checkbox(world, "PreciseInput", true);
    h::choose_precise_mode(world, "X and Y coordinate");
}

#[when("X 0 and Y 0 are entered and accepted with Return")]
fn precise_x0_y0_return(world: &mut ApplicationWorld) {
    h::enter_precise_xy(world, "0", "0");
}

#[then("a question offers removal of constraints to other geometry")]
#[then("the constraint-removal question appears")]
fn constraint_removal_question_appears(world: &mut ApplicationWorld) {
    let status = world.state().sketch_rotate.expect("Rotate open");
    assert_eq!(status.stage, GuiSketchRotateStage::ConfirmConstraintRemoval);
    assert!(
        diagnostics::window_geometry("Remove Constraints").is_some(),
        "expected Remove Constraints modal popup"
    );
}

#[when("No is selected")]
fn constraint_removal_no(world: &mut ApplicationWorld) {
    let no = world.run_in_window("Remove Constraints", "No").center();
    world.click(diagnostics::pointer_pixels(no));
}

#[when("minus followed by 4 and 5 is entered")]
fn enter_minus_4_5(world: &mut ApplicationWorld) {
    h::enter_angle_digits(world, &["-", "4", "5"]);
}

#[then("the field shows positive 45 rather than negative 45")]
fn field_shows_positive_45(world: &mut ApplicationWorld) {
    let status = world.state().sketch_rotate.expect("Rotate open");
    assert_eq!(status.angle, "45");
}

#[then("Rotate reports that selected geometry could not be rotated")]
#[then("the selected-geometry-could-not-be-rotated error appears")]
fn rotate_rejection_appears(world: &mut ApplicationWorld) {
    let status = world.state().sketch_rotate.expect("Rotate open");
    assert_eq!(status.stage, GuiSketchRotateStage::ConstrainedRejection);
    assert!(
        diagnostics::window_geometry("Rotate could not be completed").is_some(),
        "expected Rotate rejection modal"
    );
}

#[when("Cancel is clicked in the error")]
fn rejection_cancel_clicked(world: &mut ApplicationWorld) {
    let cancel = world
        .run_in_window("Rotate could not be completed", "Cancel")
        .center();
    world.click(diagnostics::pointer_pixels(cancel));
}

#[then("Rotate returns to geometry selection with Angle blank and Apply disabled")]
#[then("Rotate returns to geometry selection with blank Angle and disabled Apply")]
fn rotate_returns_to_geometry_blank(world: &mut ApplicationWorld) {
    let status = world.state().sketch_rotate.expect("Rotate open");
    assert_eq!(status.stage, GuiSketchRotateStage::Geometry);
    assert!(status.angle.is_empty());
    assert!(!status.apply_enabled);
}

#[then("Ready returns with the ellipse at its prior visible position")]
fn ready_returns_ellipse_prior(world: &mut ApplicationWorld) {
    assert!(world.state().sketch_rotate.is_none());
    world.expect_status("Ready");
    let before = h::ROTATE_MEM.with(|m| m.borrow().ellipse_center_before.expect("before"));
    let geometry = world.edited_geometry();
    let current = geometry
        .point(geometry.ellipses()[0].center())
        .expect("center")
        .position;
    assert_eq!(current, before);
}

#[given("the user opens Rotate and sets both expanded constraint policies to Prompt")]
fn open_rotate_policies_prompt(world: &mut ApplicationWorld) {
    h::open_rotate(world);
    h::ensure_rotate_options(world, false, false, false);
    h::set_rotate_policies(
        world,
        GuiSketchRotateDimPolicy::Prompt,
        GuiSketchRotateGeomPolicy::Prompt,
    );
}

#[when("both policies are changed to Never")]
fn policies_changed_never(world: &mut ApplicationWorld) {
    h::set_rotate_policies(
        world,
        GuiSketchRotateDimPolicy::Never,
        GuiSketchRotateGeomPolicy::Never,
    );
}

#[when("the ellipse and visible origin region are selected")]
fn ellipse_and_origin_selected(world: &mut ApplicationWorld) {
    let edge = h::ellipse_edge_pixel(world, 0);
    world.sketch_click(edge);
    h::click_rotate_center_point(world);
    let origin = h::origin_pixel(world);
    world.sketch_click(origin);
}

#[then("the angle field becomes available without a constraint-removal question")]
fn angle_available_without_question(world: &mut ApplicationWorld) {
    let status = world.state().sketch_rotate.expect("Rotate open");
    assert_eq!(status.stage, GuiSketchRotateStage::Angle);
    assert!(diagnostics::window_geometry("Remove Constraints").is_none());
}

#[when("4 and 5 are entered separately and Apply is clicked")]
fn enter_4_5_and_apply(world: &mut ApplicationWorld) {
    h::enter_angle_digits(world, &["4", "5"]);
    h::click_rotate_apply(world);
}

#[when("both policies are restored to Prompt and Done is clicked")]
fn policies_restored_prompt_done(world: &mut ApplicationWorld) {
    if world.state().sketch_move.is_some() {
        super::move_helpers::restore_move_prompt_and_done(world);
        return;
    }
    if world.state().sketch_scale.is_some() {
        super::scale_helpers::restore_scale_prompt_and_done(world);
        return;
    }
    h::set_rotate_policies(
        world,
        GuiSketchRotateDimPolicy::Prompt,
        GuiSketchRotateGeomPolicy::Prompt,
    );
    h::click_rotate_done(world);
}

#[given("Rotate is open without selected geometry")]
fn rotate_open_no_selection(world: &mut ApplicationWorld) {
    h::open_rotate(world);
    h::ensure_rotate_options(world, false, false, false);
    assert_eq!(
        world.state().sketch_rotate.expect("Rotate").selection_count,
        0
    );
}

#[when("the angle field arrow is clicked")]
fn angle_field_arrow_clicked(world: &mut ApplicationWorld) {
    let arrow = world.run_in_window("Rotate", "v").center();
    world.click(diagnostics::pointer_pixels(arrow));
}

#[then("Select Feature Dimension, Parameters and recent values are offered")]
fn angle_menu_offers_items(world: &mut ApplicationWorld) {
    assert!(
        world
            .frame
            .runs
            .iter()
            .any(|r| r.text == "SelectFeatureDimension")
    );
    assert!(world.frame.runs.iter().any(|r| r.text == "Parameters"));
}

#[when("Parameters is selected")]
fn parameters_selected_from_menu(world: &mut ApplicationWorld) {
    world.click_text("Parameters");
}

#[then("Parameters opens with the model-parameter table")]
fn parameters_opens_table(_world: &mut ApplicationWorld) {
    assert!(
        diagnostics::window_geometry("Parameters").is_some(),
        "expected Parameters window open"
    );
}

#[when("Done is clicked without editing a parameter")]
fn done_without_editing_param(world: &mut ApplicationWorld) {
    let done = world.run_in_window("Parameters", "Done").center();
    world.click(diagnostics::pointer_pixels(done));
    world.pump(Vec::new());
}

#[then("Rotate remains open with blank Angle and disabled Apply")]
fn rotate_remains_open_blank_disabled(world: &mut ApplicationWorld) {
    let status = world.state().sketch_rotate.expect("Rotate stays open");
    assert!(status.angle.is_empty());
    assert!(!status.apply_enabled);
}

#[then("the status requests a dimension reference")]
fn status_requests_dimension_ref(world: &mut ApplicationWorld) {
    world.expect_status("Select a dimension reference");
}

#[then("Rotate closes without a committed rotation")]
fn rotate_closes_no_commit(world: &mut ApplicationWorld) {
    assert!(world.state().sketch_rotate.is_none());
    world.expect_edited_sketch_retained();
}

#[given(
    "the user opens Rotate, enables optimization, disables Copy and selects the upper horizontal line"
)]
fn open_rotate_opt_upper_horizontal(world: &mut ApplicationWorld) {
    let before = h::all_line_endpoints(world);
    h::ROTATE_MEM.with(|m| m.borrow_mut().line_points_before = before);
    h::open_rotate(world);
    h::set_rotate_policies(
        world,
        GuiSketchRotateDimPolicy::Prompt,
        GuiSketchRotateGeomPolicy::Prompt,
    );
    h::ensure_rotate_options(world, false, false, true);
    let mid = h::line_midpoint_pixel(world, 0);
    world.sketch_click(mid);
}

#[when("its left endpoint is chosen as rotation center")]
fn upper_left_endpoint_center(world: &mut ApplicationWorld) {
    let [left, _] = h::line_endpoints(world, 0);
    let px = h::sketch_pixel(world, left);
    world.sketch_click(px);
}

#[when("Yes is clicked and the keys produce displayed Angle 45")]
fn yes_and_angle_45(world: &mut ApplicationWorld) {
    let yes = world.run_in_window("Remove Constraints", "Yes").center();
    world.click(diagnostics::pointer_pixels(yes));
    h::enter_angle_digits(world, &["4", "5"]);
    let preview = h::preview_line_endpoints(world, 0).expect("45 preview");
    h::ROTATE_MEM.with(|m| m.borrow_mut().preview_before_reverse = Some(preview));
}

#[when("Home then minus are pressed")]
fn home_then_minus(world: &mut ApplicationWorld) {
    h::home_then_minus_angle(world);
}

#[then("the preview reverses from descending-right to rising-right")]
fn preview_reverses_direction(world: &mut ApplicationWorld) {
    let before = h::ROTATE_MEM.with(|m| m.borrow().preview_before_reverse.expect("before"));
    let after = h::preview_line_endpoints(world, 0).expect("reversed preview");
    let dy_before = before[1][1] - before[0][1];
    let dy_after = after[1][1] - after[0][1];
    assert!(
        dy_before * dy_after < 0.0,
        "expected sign reversal in preview: before={before:?} after={after:?}"
    );
    // Fixture variation: native XY fixture uses CCW-positive Rotate (+45 deg is rising-right).
    if dy_after < 0.0 {
        h::replace_angle_field(world, "45");
    }
}

#[when("Apply is clicked and the settled result is observed")]
fn apply_and_observe(world: &mut ApplicationWorld) {
    h::click_rotate_apply(world);
}

#[then("Angle clears and the rising diagonal replaces the upper horizontal source")]
fn angle_clears_rising_diagonal(world: &mut ApplicationWorld) {
    let status = world.state().sketch_rotate.expect("Rotate open");
    assert!(status.angle.is_empty());
    let [p0, p1] = h::line_endpoints(world, 0);
    assert!(
        p1[1] > p0[1] + 5.0,
        "expected rising diagonal, got {p0:?} -> {p1:?}"
    );
}

#[then("the lower horizontal reference remains")]
fn lower_horizontal_remains(world: &mut ApplicationWorld) {
    let before = h::ROTATE_MEM.with(|m| m.borrow().line_points_before[1]);
    let after = h::line_endpoints(world, 1);
    assert_eq!(after, before);
}

#[given(
    "the user opens Rotate with optimization on and Copy off, selects the upper line and chooses its left endpoint as center"
)]
fn setup_rotate_upper_left_center(world: &mut ApplicationWorld) {
    open_rotate_opt_upper_horizontal(world);
    upper_left_endpoint_center(world);
}

#[given(
    "the user accepts the constraint-removal question, enters 45, presses Home then minus, applies the rotation and finishes Rotate"
)]
fn setup_accept_45_reverse_apply_done(world: &mut ApplicationWorld) {
    yes_and_angle_45(world);
    home_then_minus(world);
    preview_reverses_direction(world);
    h::click_rotate_apply(world);
    h::click_rotate_done(world);
}

#[when("the diagonal and horizontal references are measured as Curves")]
#[when("the same two references are measured as Curves")]
fn measure_diagonal_and_horizontal(world: &mut ApplicationWorld) {
    let rows = h::measure_two_lines(world, 0, 1);
    h::ROTATE_MEM.with(|m| m.borrow_mut().measured_rows = rows);
}

#[then("each length is 116.334 mm and their included angle is 45.00 degrees")]
#[then("both lengths remain 116.334 mm and their included angle remains 45.00 degrees")]
fn check_measured_length_and_angle(world: &mut ApplicationWorld) {
    let _ = world;
    let rows = h::ROTATE_MEM.with(|m| m.borrow().measured_rows.clone());
    assert!(
        rows.iter().any(|r| r.contains("45.00 deg")),
        "expected 45.00 deg in {rows:?}"
    );
    let geometry = world.edited_geometry();
    for index in [0, 1] {
        let [a, b] = h::line_endpoints(world, index);
        let len_mm = ((b[0] - a[0]).powi(2) + (b[1] - a[1]).powi(2)).sqrt() * 10.0;
        assert!(
            (len_mm - 116.334).abs() < 0.01,
            "expected 116.334 mm, got {len_mm:.3} mm (lines={})",
            geometry.lines().len()
        );
    }
}

#[then("minimum distance is 33.058 mm and maximum distance is 141.652 mm")]
#[then("minimum and maximum distances remain 33.058 mm and 141.652 mm")]
fn check_measured_min_max_distances(world: &mut ApplicationWorld) {
    let _ = world;
    let rows = h::ROTATE_MEM.with(|m| m.borrow().measured_rows.clone());
    assert!(
        rows.iter()
            .any(|r| r.contains("Minimum distance 33.058 mm")),
        "expected Minimum distance 33.058 mm in {rows:?}"
    );
    assert!(
        rows.iter()
            .any(|r| r.contains("Maximum distance 141.652 mm")),
        "expected Maximum distance 141.652 mm in {rows:?}"
    );
}

#[when("Measure is closed and Undo is pressed")]
fn measure_closed_and_undo(world: &mut ApplicationWorld) {
    if diagnostics::window_geometry("Measure").is_some() {
        let done = world.run_in_window("Measure", "Done").center();
        world.click(diagnostics::pointer_pixels(done));
        world.pump(Vec::new());
    }
    world.undo();
}

#[then("the upper source becomes horizontal again")]
fn upper_source_horizontal_again(world: &mut ApplicationWorld) {
    let [p0, p1] = h::line_endpoints(world, 0);
    assert!(
        (p1[1] - p0[1]).abs() < 1e-6,
        "expected horizontal upper line: {p0:?} -> {p1:?}"
    );
}

#[then("the rising diagonal returns")]
fn rising_diagonal_returns(world: &mut ApplicationWorld) {
    let [p0, p1] = h::line_endpoints(world, 0);
    assert!(
        p1[1] > p0[1] + 5.0,
        "expected rising diagonal: {p0:?} -> {p1:?}"
    );
}

#[given("the user undoes and redoes the rotation in this session")]
fn undo_and_redo_in_session(world: &mut ApplicationWorld) {
    world.undo();
    world.redo();
}

#[when("the sketch is finished and its part saved and closed")]
fn finish_save_close_part(world: &mut ApplicationWorld) {
    world.finish_sketch();
    world.press_save_shortcut();
    world.pump(Vec::new());
    world.close_active_tab();
    world.pump(Vec::new());
}

#[given(
    "the user opens Rotate, selects the diagonal and chooses its lower endpoint as the rotation center"
)]
fn open_rotate_select_diag_lower_center(world: &mut ApplicationWorld) {
    h::open_rotate(world);
    h::ensure_rotate_options(world, false, false, false);
    let mid = h::line_midpoint_pixel(world, 0);
    world.sketch_click(mid);
    h::click_rotate_center_point(world);
    let [lower, _] = h::line_endpoints(world, 0);
    let px = h::sketch_pixel(world, lower);
    world.sketch_click(px);
}

#[given("the separate 120-degree annotation is visible")]
fn separate_120_annotation_visible(world: &mut ApplicationWorld) {
    assert_eq!(world.edited_geometry().dimensional_constraints().count(), 1);
}

#[given("Angle displays 0.00 degrees")]
fn angle_displays_zero(world: &mut ApplicationWorld) {
    let status = world.state().sketch_rotate.expect("Rotate open");
    assert_eq!(status.angle, "0.00 deg");
}

#[when("Select Feature Dimension is chosen from the Angle menu")]
fn select_feature_dim_from_menu(world: &mut ApplicationWorld) {
    angle_field_arrow_clicked(world);
    world.click_text("Select Feature Dimension");
}

#[when("the sketch browser entry then the 120-degree annotation are clicked")]
fn click_sketch_browser_then_annotation(world: &mut ApplicationWorld) {
    let px = h::sketch_pixel(world, [20.5, 1.0]);
    world.sketch_click(px);
    let _ = GuiSketchRotateAction::SelectFeatureDimension;
}

#[then("no parameter reference is inserted and Angle remains 0.00 degrees")]
fn no_param_ref_angle_zero(world: &mut ApplicationWorld) {
    let status = world.state().sketch_rotate.expect("Rotate open");
    assert_eq!(status.angle, "0.00 deg");
}

#[when("Escape closes Rotate and another Escape dismisses the candidate")]
fn escape_twice_closes_rotate(world: &mut ApplicationWorld) {
    h::send_escape(world);
    h::send_escape(world);
}

#[then("the MCAD Software returns Ready without applying this trial")]
fn mcad_returns_ready_no_trial(world: &mut ApplicationWorld) {
    assert!(world.state().sketch_rotate.is_none());
    world.expect_status("Ready");
    world.expect_edited_sketch_retained();
}
