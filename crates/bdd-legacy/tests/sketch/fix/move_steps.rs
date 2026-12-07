// SPDX-License-Identifier: GPL-2.0-only
//! Move-with-Fix scenarios (fix-05, fix-06, fix-09) on the native window.
use super::fix_fixtures::{
    FIX_SCRATCH, close_measure_if_open, expect_no_fix_glyph, invoke_fix, measure_standalone_point,
    standalone_point_pixel, standalone_point_pos,
};
use super::horizontal_fixtures::{
    line_fraction_pixel, sketch_pixel, synthetic_click, synthetic_hover,
};
use super::*;
use cucumber::{then, when};
use oblikovati_gui::GuiSketchMoveStage;
use oblikovati_model::{
    application_prompts::{ApplicationPrompt, PromptFrequency},
    sketch::PlanarConstraint,
};
use oblikovati_viewport::ViewportEvent;

fn invoke_move(world: &mut ApplicationWorld) {
    super::equal_fixtures::click_ribbon_command(world, "Modify", "Move");
    assert!(
        world.state().sketch_move.is_some(),
        "expected Move tool to open"
    );
    if !world.state().sketch_move.unwrap().optimize_single {
        let opt = diagnostics::pointer_pixels(
            world
                .run_in_window("Move", "Optimize for Single Selection")
                .center(),
        );
        world.click(opt);
    }
    if world.state().sketch_move.unwrap().copy {
        let copy = diagnostics::pointer_pixels(world.run_in_window("Move", "Copy").center());
        world.click(copy);
    }
}

fn click_move_done(world: &mut ApplicationWorld) {
    world.pump(vec![ViewportEvent::Focus(true)]);
    let done = diagnostics::pointer_pixels(world.run_in_window("Move", "Done").center());
    synthetic_click(world, done);
    if world.state().sketch_move.is_some() {
        synthetic_click(world, done);
    }
    assert!(
        world.state().sketch_move.is_none(),
        "expected Move tool to close"
    );
}

fn move_dialog_clear_of(world: &mut ApplicationWorld, pixel: [i32; 2]) {
    let Some((pos, size)) = diagnostics::window_geometry("Move") else {
        return;
    };
    let px = [pixel[0] as f32, pixel[1] as f32];
    if px[0] >= pos[0] - 8.0
        && px[0] <= pos[0] + size[0] + 8.0
        && px[1] >= pos[1] - 8.0
        && px[1] <= pos[1] + size[1] + 8.0
    {
        let from = diagnostics::pointer_pixels([pos[0] + size[0] * 0.5, pos[1] + 12.0]);
        let to = [360, 260];
        world.drag(from, to);
        world.pump(Vec::new());
    }
}

// fix-05
#[when("Move is used with the fixed point and a base point")]
fn move_fixed_point_and_base(world: &mut ApplicationWorld) {
    invoke_move(world);
    let point_px = standalone_point_pixel(world);
    move_dialog_clear_of(world, point_px);
    synthetic_click(world, point_px);
    let move_state = world.state().sketch_move.unwrap();
    assert_eq!(
        move_state.stage,
        GuiSketchMoveStage::Base,
        "point_px={point_px:?}, move_win={:?}, move_state={move_state:?}",
        diagnostics::window_geometry("Move")
    );
    let base_px = sketch_pixel(world, [0.0, 0.0]);
    synthetic_click(world, base_px);
}

#[then("The MCAD Software asks whether constraints should be removed")]
#[then("a question offers Yes and No for constraint removal")]
fn asks_whether_constraints_removed(world: &mut ApplicationWorld) {
    assert_eq!(
        world.state().sketch_move.unwrap().stage,
        GuiSketchMoveStage::ConfirmConstraintRemoval
    );
    assert!(diagnostics::window_geometry("Remove Constraints").is_some());
    let text = world.window_text("Remove Constraints");
    assert!(text.contains("Yes"), "expected Yes button in {text:?}");
    assert!(text.contains("No"), "expected No button in {text:?}");
}

#[when("No is chosen and a distinct destination is specified")]
fn choose_no_and_distinct_destination(world: &mut ApplicationWorld) {
    let no = diagnostics::pointer_pixels(world.run_in_window("Remove Constraints", "No").center());
    synthetic_click(world, no);
    assert_eq!(
        world.state().sketch_move.unwrap().stage,
        GuiSketchMoveStage::Target
    );
    let dest_px = sketch_pixel(world, [1.5, 1.0]);
    synthetic_hover(world, dest_px);
    synthetic_click(world, dest_px);
}

#[then("The MCAD Software reports that the selected geometry could not be moved")]
fn reports_geometry_could_not_be_moved(world: &mut ApplicationWorld) {
    assert_eq!(
        world.state().sketch_move.unwrap().stage,
        GuiSketchMoveStage::ConstrainedRejection
    );
    assert!(diagnostics::window_geometry("Move could not be completed").is_some());
    world.expect_text("The selected geometry could not be moved.");
}

#[when("the failure is canceled, Move is closed, and the point is measured")]
fn cancel_failure_close_move_measure_point(world: &mut ApplicationWorld) {
    let cancel = diagnostics::pointer_pixels(
        world
            .run_in_window("Move could not be completed", "Cancel")
            .center(),
    );
    synthetic_click(world, cancel);
    assert!(diagnostics::window_geometry("Move could not be completed").is_none());
    click_move_done(world);
    let _ = measure_standalone_point(world);
}

#[then("the point is still at X 0.000, Y 2.862, Z -85.283 mm")]
fn point_still_at_original_coordinates(world: &mut ApplicationWorld) {
    world.expect_measure("Position X 0.000 Y 2.862 Z -85.283 mm");
    close_measure_if_open(world);
}

// fix-06
#[when("Move is applied to the point with a distinct destination")]
fn move_free_point_distinct_destination(world: &mut ApplicationWorld) {
    invoke_move(world);
    let point_px = standalone_point_pixel(world);
    move_dialog_clear_of(world, point_px);
    synthetic_click(world, point_px);
    let base_px = sketch_pixel(world, [0.0, 0.0]);
    synthetic_click(world, base_px);
    let dest_px = sketch_pixel(world, [1.5, 1.0]);
    synthetic_click(world, dest_px);
    click_move_done(world);
    let moved = standalone_point_pos(world);
    FIX_SCRATCH.with(|cell| cell.borrow_mut().moved_point = Some(moved));
    let _ = measure_standalone_point(world);
}

#[then("the point visibly moves and Measure records changed coordinates")]
fn point_moves_and_measure_records_change(world: &mut ApplicationWorld) {
    let initial = FIX_SCRATCH.with(|cell| cell.borrow().initial_point.unwrap());
    let moved = FIX_SCRATCH.with(|cell| cell.borrow().moved_point.unwrap());
    assert!(
        (moved[0] - initial[0]).hypot(moved[1] - initial[1]) > 0.5,
        "expected moved point to differ from initial {initial:?}, got {moved:?}"
    );
    let text = world.window_text("Measure");
    assert!(
        !text.contains("Position X 0.000 Y 2.862 Z -85.283 mm"),
        "expected changed coordinates in Measure, got {text:?}"
    );
    close_measure_if_open(world);
}

#[when("that Move is undone and Fix is applied")]
fn undo_move_and_apply_fix(world: &mut ApplicationWorld) {
    world.undo();
    world.pump(Vec::new());
    invoke_fix(world);
    let point_px = standalone_point_pixel(world);
    synthetic_click(world, point_px);
    world.escape();
    world.pump(Vec::new());
}

#[when("Move is attempted with constraint removal declined")]
fn attempt_move_decline_removal(world: &mut ApplicationWorld) {
    move_fixed_point_and_base(world);
    asks_whether_constraints_removed(world);
    choose_no_and_distinct_destination(world);
}

#[then("a movement failure is reported and Measure retains the original point coordinates")]
fn movement_failure_and_original_coordinates(world: &mut ApplicationWorld) {
    reports_geometry_could_not_be_moved(world);
    cancel_failure_close_move_measure_point(world);
    point_still_at_original_coordinates(world);
}

// fix-09
#[when("Move selects the fixed line and its base point")]
fn move_selects_fixed_line_and_base(world: &mut ApplicationWorld) {
    invoke_move(world);
    let line_id = world.edited_geometry().lines()[0].id;
    let line_px = line_fraction_pixel(world, line_id, 0.25);
    synthetic_click(world, line_px);
    assert_eq!(
        world.state().sketch_move.unwrap().stage,
        GuiSketchMoveStage::Base
    );
    let base_px = line_fraction_pixel(world, line_id, 0.5);
    synthetic_click(world, base_px);
}

#[when("the frequency dropdown is expanded")]
fn expand_move_frequency_dropdown(world: &mut ApplicationWorld) {
    let combo = diagnostics::pointer_pixels(
        world
            .run_in_window("Remove Constraints", "Alwaysshowthismessage")
            .center(),
    );
    synthetic_click(world, combo);
}

#[then("four choices are visible with Always show this message selected")]
fn move_frequency_four_choices_visible(world: &mut ApplicationWorld) {
    world.expect_text("Always show this message");
    world.expect_text("Show once per operation");
    world.expect_text("Suppress for this session");
    world.expect_text("Suppress permanently");
}

#[then("Always is selected in the recorded state")]
fn move_frequency_always_selected(world: &mut ApplicationWorld) {
    assert_eq!(
        world
            .state()
            .prompts
            .frequency(ApplicationPrompt::RemoveSketchConstraintsOnMove),
        PromptFrequency::AlwaysShow
    );
}

#[when("the dropdown is closed without changing the selection")]
fn close_move_frequency_dropdown(world: &mut ApplicationWorld) {
    let choice = diagnostics::pointer_pixels(world.run("Alwaysshowthismessage").center());
    synthetic_click(world, choice);
    assert_eq!(
        world
            .state()
            .prompts
            .frequency(ApplicationPrompt::RemoveSketchConstraintsOnMove),
        PromptFrequency::AlwaysShow
    );
}

#[when("Yes is chosen")]
fn choose_yes_for_constraint_removal(world: &mut ApplicationWorld) {
    let yes =
        diagnostics::pointer_pixels(world.run_in_window("Remove Constraints", "Yes").center());
    synthetic_click(world, yes);
}

#[then(
    "the question closes, the visible lock disappears, and a movement preview follows the pointer"
)]
fn question_closes_lock_disappears_preview_follows(world: &mut ApplicationWorld) {
    assert!(diagnostics::window_geometry("Remove Constraints").is_none());
    assert_eq!(
        world.state().sketch_move.unwrap().stage,
        GuiSketchMoveStage::Target
    );
    expect_no_fix_glyph(world);
    let hover_px = sketch_pixel(world, [0.5, -0.5]);
    synthetic_hover(world, hover_px);
    assert!(
        world.app().owner.sketch_preview().is_some(),
        "expected Move preview to follow pointer"
    );
}

#[when("a distinct destination is selected")]
fn select_distinct_destination_for_line(world: &mut ApplicationWorld) {
    let dest_px = sketch_pixel(world, [0.5, -0.5]);
    synthetic_click(world, dest_px);
}

#[then("the line moves without its lock and Move resets to geometry selection")]
fn line_moves_without_lock_and_resets(world: &mut ApplicationWorld) {
    assert_eq!(
        world.state().sketch_move.unwrap().stage,
        GuiSketchMoveStage::Geometry
    );
    let current = world.edited_geometry();
    let before = &world.observed_sketch.as_ref().unwrap().geometry;
    assert_ne!(current.points(), before.points());
    assert!(current.constraints().is_empty());
    expect_no_fix_glyph(world);
}

#[when("Done, Undo, and Redo are used")]
fn done_undo_and_redo_used(world: &mut ApplicationWorld) {
    click_move_done(world);
    world.expect_ready();
    world.undo();
    world.pump(Vec::new());
    FIX_SCRATCH.with(|cell| cell.borrow_mut().last_geometry = Some(world.edited_geometry()));
    world.redo();
    world.pump(Vec::new());
}

#[then(
    "Ready returns and history restores the original fixed line followed by the moved unfixed line"
)]
fn ready_and_history_restores_fixed_then_moved(world: &mut ApplicationWorld) {
    assert!(world.state().sketch_at_ready);
    let before = world.observed_sketch.as_ref().unwrap().geometry.clone();
    let undone = FIX_SCRATCH
        .with(|cell| cell.borrow().last_geometry.clone())
        .expect("expected undone geometry");
    assert!(
        undone.same_recipe(&before),
        "expected Undo to restore original fixed line"
    );
    assert!(
        undone
            .constraints()
            .iter()
            .any(|c| matches!(c.relation, PlanarConstraint::Ground { .. }))
    );
    let redone = world.edited_geometry();
    assert_ne!(redone.points(), before.points());
    assert!(redone.constraints().is_empty());
    expect_no_fix_glyph(world);
}
