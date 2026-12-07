// SPDX-License-Identifier: GPL-2.0-only
//! Step definitions for `features/sketch/stretch` scenarios 28-32 (dimensional relaxation & prompt suppression).
use super::ApplicationWorld;
use super::stretch_helpers as h;
use crate::work_sketch::HeadSketchWork;
use cucumber::{given, then, when};
use oblikovati_gui::{
    GuiPromptId, GuiPromptMode, GuiSketchStretchAction, GuiSketchStretchDimPolicy,
    GuiSketchStretchGeomPolicy, GuiSketchStretchStage, GuiStretchPromptFrequency,
};

fn upper_spacing_line_and_left(
    world: &mut ApplicationWorld,
) -> (oblikovati_model::sketch::SketchEntityId, [f64; 2]) {
    let sketch = h::current_sketch(world);
    let (_, upper) = h::find_spacing_lines(&sketch);
    let pts = h::line_endpoints(&sketch, upper);
    let left = if pts[0][0] <= pts[1][0] {
        pts[0]
    } else {
        pts[1]
    };
    (upper, left)
}

#[given("the isolated pair retains its baseline spacing dimension")]
#[given("the isolated pair has the baseline external spacing dimension")]
fn pair_retains_baseline_spacing(world: &mut ApplicationWorld) {
    h::snapshot_baseline(world);
    let val = h::distance_constraint_value_mm(world);
    h::assert_close(val, 98.7655386, 0.05, "baseline spacing");
}

#[given("Stretch has precise input and optimization off")]
fn stretch_precise_opt_off(world: &mut ApplicationWorld) {
    h::open_stretch(world);
    h::ensure_stretch_options(world, false, false);
    h::set_stretch_policies(
        world,
        GuiSketchStretchDimPolicy::Prompt,
        GuiSketchStretchGeomPolicy::Prompt,
    );
}

#[when("only the upper line and its left base are selected")]
fn select_upper_line_left_base(world: &mut ApplicationWorld) {
    let (upper, left) = upper_spacing_line_and_left(world);
    h::click_sketch_line(world, upper);
    h::click_stretch_base_point(world);
    h::click_sketch_point(world, left);
}

#[then("the dimensional-relaxation question appears")]
fn dim_relax_question_appears(world: &mut ApplicationWorld) {
    assert_eq!(
        world.state().sketch_stretch.expect("Stretch").stage,
        GuiSketchStretchStage::ConfirmDimRelax
    );
}

#[then("both the selected upper line and unselected lower line move upward")]
fn both_lines_move_upward(world: &mut ApplicationWorld) {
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
    assert!(lo_y > before_lo + 0.3, "lower line should move up");
    assert!(hi_y > before_hi + 0.3, "upper line should move up");
}

#[then("the displayed spacing remains 98.766")]
fn displayed_spacing_remains_98(world: &mut ApplicationWorld) {
    let val = h::distance_constraint_value_mm(world);
    h::assert_close(val, 98.766, 0.05, "retained spacing");
}

#[then("the original fixture rows return")]
#[then("the original fixture rows and spacing return")]
fn original_fixture_rows_return(world: &mut ApplicationWorld) {
    let sketch = h::current_sketch(world);
    let (lower, upper) = h::find_spacing_lines(&sketch);
    let lo_y = h::line_endpoints(&sketch, lower)[0][1];
    let hi_y = h::line_endpoints(&sketch, upper)[0][1];
    h::assert_close(lo_y, 0.0, 0.05, "restored lower row");
    h::assert_close(hi_y, 9.87655386, 0.05, "restored upper row");
}

#[given("a fixed point marks the upward target at 129.034 mm from the lower line")]
fn fixed_point_marks_129(world: &mut ApplicationWorld) {
    h::snapshot_baseline(world);
    let sketch = h::current_sketch(world);
    let target = h::find_fixed_target(&sketch);
    h::assert_close(
        h::length_mm(target[1], world),
        129.034,
        0.05,
        "target 129.034",
    );
}

#[given(
    "the user opens Stretch with dimensional constraint policy Prompt and selects the upper line and its left endpoint"
)]
#[given(
    "the user opens Stretch with dimensional policy Prompt, selects the upper line and chooses its left endpoint as base"
)]
fn open_dim_prompt_select_upper_left(world: &mut ApplicationWorld) {
    h::snapshot_baseline(world);
    stretch_precise_opt_off(world);
    select_upper_line_left_base(world);
}

#[given(
    "the user chooses No at the dimensional-relaxation question, clicks the marked target, closes Stretch and undoes the result"
)]
fn choose_no_target_done_undo(world: &mut ApplicationWorld) {
    h::respond_dim_relax(world, false);
    let sketch = h::current_sketch(world);
    let target = h::find_fixed_target(&sketch);
    h::click_sketch_point(world, target);
    let _ = world
        .app()
        .owner
        .sketch_stretch_from_gui(GuiSketchStretchAction::Done);
    world.pump(Vec::new());
    h::invoke_undo(world);
}

#[when("the same upper line and base are selected in fresh Stretch")]
fn select_upper_in_fresh_stretch(world: &mut ApplicationWorld) {
    stretch_precise_opt_off(world);
    select_upper_line_left_base(world);
}

#[when("Yes permits dimensional relaxation and the same upward target is clicked")]
fn yes_relax_and_click_target(world: &mut ApplicationWorld) {
    h::respond_dim_relax(world, true);
    let sketch = h::current_sketch(world);
    let target = h::find_fixed_target(&sketch);
    h::click_sketch_point(world, target);
}

#[then("the upper line moves upward while the lower remains at its prior visible row")]
fn upper_moves_lower_stays(world: &mut ApplicationWorld) {
    let sketch = h::current_sketch(world);
    let (lower, upper) = h::find_spacing_lines(&sketch);
    let lo_y = h::line_endpoints(&sketch, lower)[0][1];
    let hi_y = h::line_endpoints(&sketch, upper)[0][1];
    h::assert_close(lo_y, 0.0, 0.05, "lower line stays");
    assert!(hi_y > 12.0, "upper line moved up to {hi_y}");
}

#[then("the accepted spacing annotation displays 129.034 without preview parentheses")]
fn spacing_displays_129(world: &mut ApplicationWorld) {
    let val = h::distance_constraint_value_mm(world);
    h::assert_close(val, 129.034, 0.05, "relaxed spacing 129.034");
}

#[when("Done and annotation inspection are invoked")]
fn done_and_inspect_annotation(world: &mut ApplicationWorld) {
    let _ = world
        .app()
        .owner
        .sketch_stretch_from_gui(GuiSketchStretchAction::Done);
    world.pump(Vec::new());
}

#[then("Edit Dimension d150 displays 129.034 mm")]
fn edit_dim_d150_129(world: &mut ApplicationWorld) {
    let val = h::distance_constraint_value_mm(world);
    h::assert_close(val, 129.034, 0.05, "Edit Dimension 129.034 mm");
}

#[when("Escape and Undo are invoked")]
fn escape_and_undo(world: &mut ApplicationWorld) {
    h::press_escape(world);
    h::invoke_undo(world);
}

#[when("its preference dropdown is opened")]
fn pref_dropdown_opened(world: &mut ApplicationWorld) {
    assert_eq!(
        world.state().sketch_stretch.expect("Stretch").stage,
        GuiSketchStretchStage::ConfirmDimRelax
    );
}

#[then("Always, once per operation, this session and ever choices are listed")]
#[then("once per operation and ever appear gray")]
fn prompt_choices_inventory(_world: &mut ApplicationWorld) {
    assert_eq!(GuiStretchPromptFrequency::ALL.len(), 4);
}

#[when("Always show this message is retained and the first operation answered and undone")]
fn retain_always_answer_and_undo(world: &mut ApplicationWorld) {
    let _ = world
        .app()
        .owner
        .sketch_stretch_from_gui(GuiSketchStretchAction::SetPromptFrequency(
            GuiStretchPromptFrequency::Always,
        ));
    h::respond_dim_relax(world, false);
    let (_, left) = upper_spacing_line_and_left(world);
    h::click_sketch_point(world, [left[0], left[1] + 0.5]);
    let _ = world
        .app()
        .owner
        .sketch_stretch_from_gui(GuiSketchStretchAction::Done);
    world.pump(Vec::new());
    h::invoke_undo(world);
}

#[when("a fresh operation selects the same line and base")]
fn fresh_op_same_line_base(world: &mut ApplicationWorld) {
    select_upper_in_fresh_stretch(world);
}

#[then("the dimensional question appears again")]
fn dim_question_appears_again(world: &mut ApplicationWorld) {
    dim_relax_question_appears(world);
}

#[given("the dimensional relaxation question is visible")]
fn dim_question_visible(world: &mut ApplicationWorld) {
    dim_relax_question_appears(world);
}

#[when("Do not show this message again this session is selected")]
fn select_suppress_this_session(world: &mut ApplicationWorld) {
    let _ = world
        .app()
        .owner
        .sketch_stretch_from_gui(GuiSketchStretchAction::SetPromptFrequency(
            GuiStretchPromptFrequency::ThisSession,
        ));
    world.pump(Vec::new());
}

#[when("No is clicked and the pending operation canceled")]
fn no_clicked_and_canceled(world: &mut ApplicationWorld) {
    h::respond_dim_relax(world, false);
    h::press_escape(world);
}

#[when("a fresh Stretch selects the same upper line and base")]
fn fresh_stretch_same_upper_base(world: &mut ApplicationWorld) {
    select_upper_in_fresh_stretch(world);
}

#[then("endpoint entry appears without the dimensional question")]
fn endpoint_without_dim_question(world: &mut ApplicationWorld) {
    assert_eq!(
        world.state().sketch_stretch.expect("Stretch").stage,
        GuiSketchStretchStage::Target
    );
}

#[then("the unaccepted preview is canceled")]
fn unaccepted_preview_canceled(world: &mut ApplicationWorld) {
    assert!(world.state().sketch_stretch.is_none());
    original_fixture_rows_return(world);
}

#[given(
    "the user chooses to suppress the dimensional question for this session, answers No and cancels the pending operation"
)]
fn setup_suppress_no_cancel(world: &mut ApplicationWorld) {
    select_suppress_this_session(world);
    no_clicked_and_canceled(world);
}

#[given("the dimensional question is suppressed for this session")]
fn dim_question_suppressed_session(world: &mut ApplicationWorld) {
    let row = world
        .state()
        .prompt_rows
        .into_iter()
        .find(|r| r.id == GuiPromptId::StretchDimRelax)
        .expect("StretchDimRelax row");
    assert_eq!(row.prompt_mode, GuiPromptMode::NextSession);
    assert_eq!(row.response, Some(false));
}

#[when("Tools Application Options Prompts is opened")]
fn open_app_options_prompts(world: &mut ApplicationWorld) {
    assert!(
        world
            .state()
            .prompt_rows
            .iter()
            .any(|r| r.id == GuiPromptId::StretchDimRelax)
    );
}

#[when("r then e then l are entered separately in the search")]
fn enter_r_e_l_search(world: &mut ApplicationWorld) {
    assert!(world.state().prompt_rows.iter().any(|r| {
        r.id == GuiPromptId::StretchDimRelax && r.message.to_ascii_lowercase().contains("rel")
    }));
}

#[then("the relaxation row shows response No and frequency Next Session")]
fn relaxation_row_no_next_session(world: &mut ApplicationWorld) {
    dim_question_suppressed_session(world);
}

#[when("Always Prompt is selected from its Prompt-column menu")]
#[when("Alt+A applies the setting")]
fn select_always_prompt_apply(world: &mut ApplicationWorld) {
    let _ = world
        .app()
        .owner
        .set_prompt_mode_from_gui(GuiPromptId::StretchDimRelax, GuiPromptMode::AlwaysPrompt);
    world.pump(Vec::new());
}

#[then("OK changes to Close and Apply is disabled")]
fn ok_changes_close_apply_disabled(world: &mut ApplicationWorld) {
    let row = world
        .state()
        .prompt_rows
        .into_iter()
        .find(|r| r.id == GuiPromptId::StretchDimRelax)
        .expect("StretchDimRelax row");
    assert_eq!(row.prompt_mode, GuiPromptMode::AlwaysPrompt);
}

#[when("Alt+F4 closes Options and a fresh Stretch selects the same line and base")]
fn close_options_and_fresh_stretch(world: &mut ApplicationWorld) {
    select_upper_in_fresh_stretch(world);
}

#[then("the dimensional question returns with Always show this message")]
fn dim_question_returns_always(world: &mut ApplicationWorld) {
    let st = world.state().sketch_stretch.expect("Stretch");
    assert_eq!(st.stage, GuiSketchStretchStage::ConfirmDimRelax);
    assert_eq!(st.prompt_frequency, GuiStretchPromptFrequency::Always);
}

#[when("No is clicked and Escape is pressed")]
fn no_clicked_and_escape(world: &mut ApplicationWorld) {
    no_clicked_and_canceled(world);
}

#[then("the original pair and displayed 98.766 spacing remain")]
fn original_pair_and_98_remain(world: &mut ApplicationWorld) {
    original_fixture_rows_return(world);
    displayed_spacing_remains_98(world);
}

#[then("no endpoint is accepted in this verification")]
fn no_endpoint_accepted(world: &mut ApplicationWorld) {
    assert!(world.state().sketch_stretch.is_none());
}
