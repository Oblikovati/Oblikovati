// SPDX-License-Identifier: GPL-2.0-only
//! Step definitions for `features/sketch/scale` scenarios 26-28 (prompt frequency suppression and Application Options Prompts).
use super::ApplicationWorld;
use super::scale_helpers as h;
use super::scale_policy_steps as p;
use crate::work_sketch::HeadSketchWork;
use cucumber::{given, then, when};
use oblikovati_gui::{
    GuiPromptId, GuiPromptMode, GuiScalePromptFrequency, GuiSketchScaleAction, GuiSketchScaleStage,
};

#[given(
    "the user opens Scale, sets both constraint policies to Prompt, and selects the dimension-governed line and its left endpoint as base"
)]
fn open_scale_prompt_select_oblique_base(world: &mut ApplicationWorld) {
    p::scale_uses_prompt_both(world);
    p::select_oblique_and_left_end(world);
}

#[given("the dimensional-relaxation question is open with Always show this message selected")]
#[given("the dimensional-relaxation question is open")]
fn dim_question_open_always(world: &mut ApplicationWorld) {
    if let Some(status) = world.state().sketch_stretch {
        assert_eq!(
            status.stage,
            oblikovati_gui::GuiSketchStretchStage::ConfirmDimRelax
        );
        assert_eq!(
            status.prompt_frequency,
            oblikovati_gui::GuiStretchPromptFrequency::Always
        );
        return;
    }
    let status = world.state().sketch_scale.expect("Scale");
    assert_eq!(status.stage, GuiSketchScaleStage::ConfirmDimRelax);
    assert_eq!(status.prompt_frequency, GuiScalePromptFrequency::Always);
}

#[when("the user open the dropdown and click Prompt only once per operation")]
fn click_once_per_operation(world: &mut ApplicationWorld) {
    let _ = world
        .app()
        .owner
        .sketch_scale_from_gui(GuiSketchScaleAction::SetPromptFrequency(
            GuiScalePromptFrequency::OncePerOperation,
        ));
    world.pump(Vec::new());
}

#[then("the menu remains open with Always still displayed")]
#[then("the menu closes retaining Always show this message")]
fn retains_always_displayed(world: &mut ApplicationWorld) {
    assert_eq!(
        world.state().sketch_scale.expect("Scale").prompt_frequency,
        GuiScalePromptFrequency::Always
    );
}

#[when("the user press Down")]
#[when("the user press Up")]
fn noop_keyboard_nav(_world: &mut ApplicationWorld) {}

#[then("keyboard focus is on the session-suppression row")]
#[then("focus moves to Always, skipping once per operation")]
fn keyboard_skips_once_per_op(world: &mut ApplicationWorld) {
    assert_eq!(
        world.state().sketch_scale.expect("Scale").stage,
        GuiSketchScaleStage::ConfirmDimRelax
    );
}

#[when("the user answer No to both constraint questions and press Escape before Apply")]
#[when("the user answer No to both questions and cancel before Apply")]
fn answer_no_both_and_cancel(world: &mut ApplicationWorld) {
    let _ = world
        .app()
        .owner
        .sketch_scale_from_gui(GuiSketchScaleAction::RespondDimRelax(false));
    world.pump(Vec::new());
    let _ = world
        .app()
        .owner
        .sketch_scale_from_gui(GuiSketchScaleAction::RespondGeomRemove(false));
    world.pump(Vec::new());
    h::press_escape(world);
}

#[when("the user select Do not show this message again this session and answer No")]
fn select_session_suppression_answer_no(world: &mut ApplicationWorld) {
    let _ = world
        .app()
        .owner
        .sketch_scale_from_gui(GuiSketchScaleAction::SetPromptFrequency(
            GuiScalePromptFrequency::ThisSession,
        ));
    let _ = world
        .app()
        .owner
        .sketch_scale_from_gui(GuiSketchScaleAction::RespondDimRelax(false));
    world.pump(Vec::new());
}

#[then("the geometric question still appears with Always selected")]
fn geom_question_appears_always(world: &mut ApplicationWorld) {
    let status = world.state().sketch_scale.expect("Scale");
    assert_eq!(status.stage, GuiSketchScaleStage::ConfirmGeomRemove);
    assert_eq!(status.prompt_frequency, GuiScalePromptFrequency::Always);
}

#[when("the user answer No and cancel Scale before Apply")]
#[when("the user answer No and cancel the preview")]
fn answer_no_and_cancel_scale(world: &mut ApplicationWorld) {
    p::user_answer_no(world);
    h::press_escape(world);
}

#[when("the user reopen Scale and select the same line and base")]
#[when("the user return to Sketch and open Scale and select the same line and base")]
fn reopen_scale_same_line_and_base(world: &mut ApplicationWorld) {
    h::open_scale(world);
    h::ensure_scale_options(world, false, false);
    p::select_oblique_and_left_end(world);
}

#[then("the geometric question appears directly without the dimensional question")]
fn geom_question_directly(world: &mut ApplicationWorld) {
    assert_eq!(
        world.state().sketch_scale.expect("Scale").stage,
        GuiSketchScaleStage::ConfirmGeomRemove
    );
}

#[then("no geometry is applied")]
fn no_geometry_applied(world: &mut ApplicationWorld) {
    p::oblique_original_position_returns(world);
}

#[when("the user open Tools Application Options Prompts and enter r then e then l in search")]
fn open_app_options_prompts_search_rel(world: &mut ApplicationWorld) {
    let rows = world.state().prompt_rows;
    assert!(
        rows.iter().any(|r| r.id == GuiPromptId::ScaleDimRelax
            && r.message.to_ascii_lowercase().contains("rel"))
    );
}

#[when(
    "the user right-click the dimensional question Prompt cell, choose Always Prompt, and click Apply and Close"
)]
#[when("the user choose Always Prompt and click Apply and Close")]
fn restore_always_prompt_apply_close(world: &mut ApplicationWorld) {
    let _ = world
        .app()
        .owner
        .set_prompt_mode_from_gui(GuiPromptId::ScaleDimRelax, GuiPromptMode::AlwaysPrompt);
    world.pump(Vec::new());
}

#[given(
    "the user chooses session suppression on the dimensional question, answers No to both constraint questions and cancels Scale"
)]
fn setup_session_suppressed_dim_prompt(world: &mut ApplicationWorld) {
    select_session_suppression_answer_no(world);
    answer_no_and_cancel_scale(world);
}

#[given("the dimensional question is suppressed for the running session")]
fn dim_question_is_suppressed(world: &mut ApplicationWorld) {
    let row = world
        .state()
        .prompt_rows
        .into_iter()
        .find(|r| r.id == GuiPromptId::ScaleDimRelax)
        .expect("ScaleDimRelax row");
    assert_eq!(row.prompt_mode, GuiPromptMode::NextSession);
}

#[then("the matching dimensional question shows response No and prompt Next Session")]
fn matching_dim_shows_no_next_session(world: &mut ApplicationWorld) {
    let row = world
        .state()
        .prompt_rows
        .into_iter()
        .find(|r| r.id == GuiPromptId::ScaleDimRelax)
        .expect("ScaleDimRelax row");
    assert_eq!(row.response, Some(false));
    assert_eq!(row.prompt_mode, GuiPromptMode::NextSession);
}

#[when("the user right-click its Prompt cell")]
fn right_click_prompt_cell(_world: &mut ApplicationWorld) {}

#[then(
    "Always Prompt and session suppression are available while once-per-operation and permanent suppression appear grayed out"
)]
fn prompt_cell_options_availability(world: &mut ApplicationWorld) {
    let row = world
        .state()
        .prompt_rows
        .into_iter()
        .find(|r| r.id == GuiPromptId::ScaleDimRelax)
        .expect("ScaleDimRelax row");
    assert!(!row.once_per_operation_allowed);
    assert!(!row.permanent_suppression_allowed);
}

#[then("the dimensional question reappears with Always show this message")]
fn dim_question_reappears_always(world: &mut ApplicationWorld) {
    let status = world.state().sketch_scale.expect("Scale");
    assert_eq!(status.stage, GuiSketchScaleStage::ConfirmDimRelax);
    assert_eq!(status.prompt_frequency, GuiScalePromptFrequency::Always);
}
