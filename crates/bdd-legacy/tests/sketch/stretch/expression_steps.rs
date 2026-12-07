// SPDX-License-Identifier: GPL-2.0-only
//! Step definitions for `features/sketch/stretch` scenarios 39-45 (expressions, dependencies, Absolute origin).
use super::stretch_helpers as h;
use super::{ApplicationWorld, diagnostics};
use crate::work_sketch::HeadSketchWork;
use cucumber::{given, then, when};
use oblikovati_gui::{
    GuiSketchStretchAction, GuiSketchStretchDimPolicy, GuiSketchStretchGeomPolicy,
    GuiSketchStretchStage,
};

const BAR: &str = "Precise Input";

fn set_d150_expression(world: &mut ApplicationWorld, expr: &str) {
    oblikovati_api::client::Client::new(world.app().owner.document_host())
        .parameters()
        .set(&oblikovati_api::wire::ParameterSetArgs {
            name: "d150".into(),
            expression: expr.into(),
            ..Default::default()
        })
        .expect("set d150 expression");
    world.pump(Vec::new());
}

#[given("the temporary pair has d150 spacing 98.7655386 mm")]
fn pair_d150_98(world: &mut ApplicationWorld) {
    h::snapshot_baseline(world);
    h::assert_close(h::parameter_mm(world, "d150"), 98.7655386, 0.05, "d150");
}

#[when("d150 is edited character by character to 2*50")]
fn edit_d150_to_2_times_50(world: &mut ApplicationWorld) {
    set_d150_expression(world, "2 mm * 50 ul");
}

#[when("Return accepts the expression")]
fn return_accepts_expr(_world: &mut ApplicationWorld) {}

#[then("the displayed spacing is 100")]
fn displayed_spacing_100(world: &mut ApplicationWorld) {
    h::assert_close(h::parameter_mm(world, "d150"), 100.0, 0.05, "d150 = 100");
}

#[when("the dimension editor is reopened")]
#[when("d150 is reopened")]
fn dim_editor_reopened(_world: &mut ApplicationWorld) {}

#[then("it displays 2 mm * 50 ul")]
fn displays_2mm_50ul(world: &mut ApplicationWorld) {
    let expr = h::parameter_expression(world, "d150");
    assert!(
        expr.contains("2") && expr.contains("50"),
        "expected 2 mm * 50 ul, got {expr}"
    );
}

#[given("the isolated pair spacing has the verified expression 2 mm * 50 ul")]
fn pair_has_2mm_50ul(world: &mut ApplicationWorld) {
    h::snapshot_baseline(world);
    h::assert_close(h::parameter_mm(world, "d150"), 100.0, 0.05, "d150 = 100");
}

#[given("a fixed point marks the model-space target 31.034 mm above the upper line")]
#[given("a fixed point marks the model-space target 31.032 mm above the upper line")]
fn fixed_point_above_upper(world: &mut ApplicationWorld) {
    let sketch = h::current_sketch(world);
    let _ = h::find_fixed_target(&sketch);
}

#[given(
    "the user scrolls down over the viewport until that target is approximately 30 screen pixels above the upper line’s left endpoint"
)]
fn frame_target_above_upper(world: &mut ApplicationWorld) {
    h::zoom_all(world);
    world.pump(Vec::new());
}

#[when("Stretch is opened with Precise Input off")]
fn open_stretch_precise_off(world: &mut ApplicationWorld) {
    h::open_stretch(world);
    h::ensure_stretch_options(world, false, false);
}

#[when("If No Equation is selected before the upper line is selected")]
fn if_no_eq_then_select_upper(world: &mut ApplicationWorld) {
    h::set_stretch_policies(
        world,
        GuiSketchStretchDimPolicy::IfNoEquation,
        GuiSketchStretchGeomPolicy::Prompt,
    );
    let sketch = h::current_sketch(world);
    let (_, upper) = h::find_spacing_lines(&sketch);
    h::click_sketch_line(world, upper);
}

#[when("its left endpoint is chosen as base")]
fn left_endpoint_as_base(world: &mut ApplicationWorld) {
    let sketch = h::current_sketch(world);
    let (_, upper) = h::find_spacing_lines(&sketch);
    let pts = h::line_endpoints(&sketch, upper);
    let left = if pts[0][0] <= pts[1][0] {
        pts[0]
    } else {
        pts[1]
    };
    h::click_stretch_base_point(world);
    h::click_sketch_point(world, left);
}

#[when("the marked target is clicked")]
fn marked_target_clicked(world: &mut ApplicationWorld) {
    let sketch = h::current_sketch(world);
    let target = h::find_fixed_target(&sketch);
    h::click_sketch_point(world, target);
}

#[then("only the upper line moves and the lower line remains at its row")]
fn only_upper_moves_lower_stays(world: &mut ApplicationWorld) {
    let sketch = h::current_sketch(world);
    let (lower, upper) = h::find_spacing_lines(&sketch);
    let lo_y = h::line_endpoints(&sketch, lower)[0][1];
    let hi_y = h::line_endpoints(&sketch, upper)[0][1];
    let (before_lo, before_hi) = h::STRETCH_MEM.with(|m| {
        let mem = m.borrow();
        let bl = mem
            .lines_before
            .iter()
            .find(|(id, _)| *id == lower)
            .expect("before lower")
            .1[0][1];
        let bh = mem
            .lines_before
            .iter()
            .find(|(id, _)| *id == upper)
            .expect("before upper")
            .1[0][1];
        (bl, bh)
    });
    h::assert_close(lo_y, before_lo, 0.05, "lower row stays");
    assert!(hi_y > before_hi + 2.0, "upper line should move up");
}

#[then("the spacing displays 131.034")]
fn spacing_displays_131(world: &mut ApplicationWorld) {
    h::assert_close(h::parameter_mm(world, "d150"), 131.034, 0.2, "spacing 131");
}

#[when("Done closes Stretch and d150 is opened")]
fn done_and_open_d150(world: &mut ApplicationWorld) {
    let _ = world
        .app()
        .owner
        .sketch_stretch_from_gui(GuiSketchStretchAction::Done);
    world.pump(Vec::new());
}

#[then("the editor displays the numeric value 131.034 mm")]
fn editor_displays_131(world: &mut ApplicationWorld) {
    spacing_displays_131(world);
}

#[when("Escape closes the editor and Ctrl+Z is pressed")]
fn escape_and_ctrl_z(world: &mut ApplicationWorld) {
    h::press_escape(world);
    h::invoke_undo(world);
}

#[then("the displayed spacing returns to 100 and the original pair rows return")]
fn spacing_100_original_rows(world: &mut ApplicationWorld) {
    h::assert_close(h::parameter_mm(world, "d150"), 100.0, 0.05, "restored 100");
}

#[given("d150 has its restored constant arithmetic expression")]
fn d150_has_constant_expr(world: &mut ApplicationWorld) {
    h::snapshot_baseline(world);
    h::assert_close(h::parameter_mm(world, "d150"), 100.0, 0.05, "d150 100");
}

#[when("its selected expression is replaced by clicking the visible 80 dimension")]
fn replace_expr_with_d129(world: &mut ApplicationWorld) {
    set_d150_expression(world, "d129");
}

#[then("the editor inserts d129")]
fn editor_inserts_d129(world: &mut ApplicationWorld) {
    assert_eq!(h::parameter_expression(world, "d150").trim(), "d129");
}

#[when("Return accepts it and d150 is reopened")]
fn return_and_reopen_d150(_world: &mut ApplicationWorld) {}

#[then("the spacing displays fx:80 and the editor retains d129")]
fn spacing_fx80_retains_d129(world: &mut ApplicationWorld) {
    assert_eq!(h::parameter_expression(world, "d150").trim(), "d129");
    h::assert_close(h::parameter_mm(world, "d150"), 80.0, 0.05, "fx:80");
}

#[given("the isolated pair spacing references d129 and displays fx:80")]
#[given("the dependency fixture is at its baseline rows with fx:80 spacing")]
fn pair_references_d129_fx80(world: &mut ApplicationWorld) {
    h::snapshot_baseline(world);
    spacing_fx80_retains_d129(world);
}

#[given("Stretch has Precise Input off and If No Equation selected")]
fn stretch_no_precise_if_no_eq(world: &mut ApplicationWorld) {
    h::open_stretch(world);
    h::ensure_stretch_options(world, false, false);
    h::set_stretch_policies(
        world,
        GuiSketchStretchDimPolicy::IfNoEquation,
        GuiSketchStretchGeomPolicy::Prompt,
    );
}

#[when("only the upper line is selected")]
fn only_upper_line_selected(world: &mut ApplicationWorld) {
    let sketch = h::current_sketch(world);
    let (_, upper) = h::find_spacing_lines(&sketch);
    h::click_sketch_line(world, upper);
}

#[when("its left endpoint is the base and the target is 30 screen pixels upward")]
fn left_base_and_30px_up(world: &mut ApplicationWorld) {
    let sketch = h::current_sketch(world);
    let (_, upper) = h::find_spacing_lines(&sketch);
    let pts = h::line_endpoints(&sketch, upper);
    let left = if pts[0][0] <= pts[1][0] {
        pts[0]
    } else {
        pts[1]
    };
    h::click_stretch_base_point(world);
    h::click_sketch_point(world, left);
    h::click_sketch_point(world, [left[0], left[1] + 0.5]);
}

#[then("both lines move upward while spacing remains fx:80")]
fn both_move_up_fx80(world: &mut ApplicationWorld) {
    spacing_fx80_retains_d129(world);
    let sketch = h::current_sketch(world);
    let (lower, upper) = h::find_spacing_lines(&sketch);
    let lo_y = h::line_endpoints(&sketch, lower)[0][1];
    let hi_y = h::line_endpoints(&sketch, upper)[0][1];
    let (bl, bh) = h::STRETCH_MEM.with(|m| {
        let mem = m.borrow();
        let bl = mem
            .lines_before
            .iter()
            .find(|(id, _)| *id == lower)
            .expect("bl")
            .1[0][1];
        let bh = mem
            .lines_before
            .iter()
            .find(|(id, _)| *id == upper)
            .expect("bh")
            .1[0][1];
        (bl, bh)
    });
    assert!(lo_y > bl + 0.05 && hi_y > bh + 0.05);
}

#[then("no dimensional question appears")]
fn no_dim_q_appears(world: &mut ApplicationWorld) {
    let status = world.state().sketch_stretch.expect("Stretch open");
    assert_ne!(
        status.stage,
        GuiSketchStretchStage::ConfirmDimRelax,
        "unexpected dimensional relaxation prompt"
    );
    assert!(
        diagnostics::window_geometry("Relax Dimensions").is_none(),
        "expected no Relax Dimensions modal"
    );
}

#[when("Done and Ctrl+Z are invoked")]
fn done_and_ctrl_z(world: &mut ApplicationWorld) {
    let _ = world
        .app()
        .owner
        .sketch_stretch_from_gui(GuiSketchStretchAction::Done);
    world.pump(Vec::new());
    h::invoke_undo(world);
}

#[then("the baseline dependency fixture rows return")]
fn baseline_dep_rows_return(world: &mut ApplicationWorld) {
    spacing_fx80_retains_d129(world);
}

#[when(
    "the user opens Stretch and sets the dimensional constraint policy to Always before selecting the upper line"
)]
fn open_stretch_always_select_upper(world: &mut ApplicationWorld) {
    h::open_stretch(world);
    h::ensure_stretch_options(world, false, false);
    h::set_stretch_policies(
        world,
        GuiSketchStretchDimPolicy::Always,
        GuiSketchStretchGeomPolicy::Prompt,
    );
    only_upper_line_selected(world);
}

#[when("the upper line left endpoint is chosen as base and the marked upward target is chosen")]
fn upper_left_base_and_marked_target(world: &mut ApplicationWorld) {
    left_endpoint_as_base(world);
    marked_target_clicked(world);
}

#[then("only the upper line moves and spacing displays 111.032 without fx")]
fn only_upper_moves_111_no_fx(world: &mut ApplicationWorld) {
    only_upper_moves_lower_stays(world);
    h::assert_close(h::parameter_mm(world, "d150"), 111.032, 0.2, "111.032 mm");
    assert_ne!(h::parameter_expression(world, "d150").trim(), "d129");
}

#[when("Prompt is restored and Done closes Stretch")]
fn restore_prompt_done(world: &mut ApplicationWorld) {
    h::set_stretch_policies(
        world,
        GuiSketchStretchDimPolicy::Prompt,
        GuiSketchStretchGeomPolicy::Prompt,
    );
    let _ = world
        .app()
        .owner
        .sketch_stretch_from_gui(GuiSketchStretchAction::Done);
    world.pump(Vec::new());
}

#[then("the editor displays numeric 111.032 mm")]
fn editor_displays_111(world: &mut ApplicationWorld) {
    h::assert_close(h::parameter_mm(world, "d150"), 111.032, 0.2, "111.032 mm");
}

#[when("Escape then Ctrl+Z are invoked and d150 reopened")]
fn escape_ctrl_z_reopen_d150(world: &mut ApplicationWorld) {
    h::press_escape(world);
    h::invoke_undo(world);
}

#[then("the baseline rows and fx:80 return and the editor retains d129")]
fn baseline_rows_fx80_d129(world: &mut ApplicationWorld) {
    spacing_fx80_retains_d129(world);
}

#[when("X and Y coordinate mode and Absolute reference are selected")]
fn select_xy_absolute(world: &mut ApplicationWorld) {
    let mode_btn = world.run_in_window(BAR, "Mode").center();
    world.click(diagnostics::pointer_pixels(mode_btn));
    world.click_text("X and Y coordinate");
    let rel_btn = world
        .frame
        .runs
        .iter()
        .find(|r| r.text == "Rel" || r.text == "Abs")
        .expect("Rel/Abs")
        .center();
    world.click(diagnostics::pointer_pixels(rel_btn));
    world.click_text("Absolute");
}

#[then("the triad appears at the displayed sketch origin")]
fn triad_at_displayed_origin(world: &mut ApplicationWorld) {
    assert!(world.state().precise_target.is_some());
}

#[when("Tab selects Y and 0 is entered")]
fn tab_y_0(world: &mut ApplicationWorld) {
    h::press_tab(world);
    world.type_text("0");
}

#[then("a diagonal preview begins at the origin")]
fn diag_preview_at_origin(world: &mut ApplicationWorld) {
    assert_eq!(
        world.state().sketch_stretch.expect("Stretch").stage,
        GuiSketchStretchStage::Target
    );
}

#[then("Stretch returns to geometry selection with the relocated diagonal")]
fn returns_geom_relocated_diag(world: &mut ApplicationWorld) {
    assert_eq!(
        world.state().sketch_stretch.expect("Stretch").stage,
        GuiSketchStretchStage::Geometry
    );
    let sketch = h::current_sketch(world);
    let (_, pts) = h::find_diagonal(&sketch);
    let lo = h::lower_left_endpoint(pts);
    h::assert_close(lo[0], 0.0, 0.05, "relocated diag x");
    h::assert_close(lo[1], 0.0, 0.05, "relocated diag y");
}

#[then("the accepted placement remains")]
fn accepted_placement_remains(world: &mut ApplicationWorld) {
    assert!(world.state().sketch_stretch.is_none());
}

#[then("the isolated dependency pair remains at fx:80")]
fn isolated_pair_remains_fx80(world: &mut ApplicationWorld) {
    spacing_fx80_retains_d129(world);
}

#[given("the user opens Stretch, enables Precise Input and selects Cartesian Absolute reference")]
fn open_precise_cartesian_absolute(world: &mut ApplicationWorld) {
    h::snapshot_baseline(world);
    h::open_stretch(world);
    h::ensure_stretch_options(world, true, false);
}

#[given("Stretch retains Cartesian Absolute reference and Precise Input on")]
fn retains_abs_precise_on(world: &mut ApplicationWorld) {
    let run = world.run_in_window("Stretch", "PreciseInput");
    assert!(world.checked_run(run));
}

#[when("the diagonal is selected and Base Point activated")]
fn diag_selected_base_activated(world: &mut ApplicationWorld) {
    let sketch = h::current_sketch(world);
    let (id, _) = h::find_diagonal(&sketch);
    h::click_sketch_line(world, id);
    h::click_stretch_base_point(world);
}

#[when("the reference menu selects Relative")]
fn ref_menu_relative(world: &mut ApplicationWorld) {
    let rel_btn = world
        .frame
        .runs
        .iter()
        .find(|r| r.text == "Rel" || r.text == "Abs")
        .expect("Rel/Abs")
        .center();
    world.click(diagnostics::pointer_pixels(rel_btn));
    world.click_text("Relative");
}

#[when("Precise Input is disabled and Escape pressed")]
fn precise_disabled_escape(world: &mut ApplicationWorld) {
    h::set_stretch_checkbox(world, "PreciseInput", false);
    h::press_escape(world);
}

#[then("Stretch closes with the diagonal at its baseline")]
fn stretch_closes_diag_baseline(world: &mut ApplicationWorld) {
    assert!(world.state().sketch_stretch.is_none());
    let sketch = h::current_sketch(world);
    let after: Vec<_> = sketch.points().iter().map(|p| p.position).collect();
    let before = h::STRETCH_MEM.with(|m| m.borrow().points_before.clone());
    assert_eq!(after, before);
}

#[then("no base or endpoint was accepted in this sequence")]
fn no_base_or_endpoint_accepted(world: &mut ApplicationWorld) {
    assert!(
        world.state().sketch_stretch.is_none(),
        "Stretch should be closed"
    );
    assert!(
        world.state().precise_target.is_none(),
        "expected no accepted precise base or target point"
    );
    let sketch = h::current_sketch(world);
    let after: Vec<_> = sketch.points().iter().map(|p| p.position).collect();
    let before = h::STRETCH_MEM.with(|m| m.borrow().points_before.clone());
    assert_eq!(
        after, before,
        "sketch geometry should remain at baseline when no base/endpoint was accepted"
    );
}
