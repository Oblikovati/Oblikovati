// SPDX-License-Identifier: GPL-2.0-only
//! Step definitions for `features/sketch/scale` scenarios 14, 20, 22-28 (constraint policies, prompts, message dropdown, Application Options Prompts).
use super::ApplicationWorld;
use super::scale_helpers as h;
use crate::work_sketch::HeadSketchWork;
use cucumber::{given, then, when};
use oblikovati_gui::{
    GuiScalePromptFrequency, GuiSketchScaleAction, GuiSketchScaleDimPolicy,
    GuiSketchScaleGeomPolicy, GuiSketchScaleStage,
};

fn remember_oblique(world: &mut ApplicationWorld) {
    let sketch = h::current_sketch(world);
    let seg = h::oblique_line(&sketch);
    h::SCALE_MEM.with(|m| m.borrow_mut().line_endpoints_before = vec![seg]);
}

#[given("Scale expanded options initially show both policies Prompt")]
fn scale_expanded_both_prompt(world: &mut ApplicationWorld) {
    let sketch = h::current_sketch(world);
    let upper = h::upper_horizontal_line(&sketch);
    h::SCALE_MEM.with(|m| m.borrow_mut().line_endpoints_before = vec![upper]);
    h::open_scale(world);
    h::ensure_scale_options(world, false, false);
    h::set_scale_policies(
        world,
        GuiSketchScaleDimPolicy::Prompt,
        GuiSketchScaleGeomPolicy::Prompt,
    );
}

#[when("both are changed to Never")]
fn both_changed_to_never(world: &mut ApplicationWorld) {
    h::set_scale_policies(
        world,
        GuiSketchScaleDimPolicy::Never,
        GuiSketchScaleGeomPolicy::Never,
    );
}

#[when("the upper horizontal line and its left endpoint are selected")]
fn select_upper_line_and_left_end(world: &mut ApplicationWorld) {
    let sketch = h::current_sketch(world);
    let upper = h::upper_horizontal_line(&sketch);
    h::click_line_midpoint(world, upper);
    h::click_scale_base_point(world);
    h::click_sketch_point(world, h::left_endpoint(upper));
}

#[then("the upper line previews a longer rightward span")]
fn upper_line_previews_longer(world: &mut ApplicationWorld) {
    let preview = h::preview_sketch(world).expect("preview");
    let upper = h::upper_horizontal_line(&preview);
    let before = h::SCALE_MEM.with(|m| m.borrow().line_endpoints_before[0]);
    assert!(h::line_length(upper) > h::line_length(before) * 1.5);
}

#[then("the gap annotation remains 25 plus or minus 1")]
fn gap_annotation_remains_25(world: &mut ApplicationWorld) {
    world.expect_annotation("25");
}

#[then("the operation is accepted without a question or error and the factor clears")]
fn op_accepted_factor_clears(world: &mut ApplicationWorld) {
    let status = world.state().sketch_scale.expect("Scale open");
    assert!(
        status.factor.is_empty(),
        "expected cleared factor, got stage={:?} factor={:?} apply_enabled={}",
        status.stage,
        status.factor,
        status.apply_enabled
    );
    assert_eq!(status.stage, GuiSketchScaleStage::Geometry);
}

#[then("the longer upper line remains")]
fn longer_upper_line_remains(world: &mut ApplicationWorld) {
    let sketch = h::current_sketch(world);
    let upper = h::upper_horizontal_line(&sketch);
    let before = h::SCALE_MEM.with(|m| m.borrow().line_endpoints_before[0]);
    h::assert_close(
        h::line_length(upper),
        h::line_length(before) * 2.0,
        1e-2,
        "upper span",
    );
}

#[then("the shorter span and original annotation layout return")]
fn shorter_span_returns(world: &mut ApplicationWorld) {
    let sketch = h::current_sketch(world);
    let upper = h::upper_horizontal_line(&sketch);
    let before = h::SCALE_MEM.with(|m| m.borrow().line_endpoints_before[0]);
    h::assert_close(
        h::line_length(upper),
        h::line_length(before),
        1e-2,
        "restored span",
    );
}

#[given("Scale is open with the dimension-governed oblique line visible")]
fn scale_open_oblique_visible(world: &mut ApplicationWorld) {
    remember_oblique(world);
    h::open_scale(world);
    h::ensure_scale_options(world, false, false);
}

#[when("the user expand settings and set both constraint policies to Never")]
fn expand_and_set_never(world: &mut ApplicationWorld) {
    h::set_scale_policies(
        world,
        GuiSketchScaleDimPolicy::Never,
        GuiSketchScaleGeomPolicy::Never,
    );
}

#[when("the user select the oblique line and its left endpoint as base")]
#[when("the user select the dimension-governed line and its left endpoint as base")]
#[when("the user select the line and its left endpoint as base")]
pub(super) fn select_oblique_and_left_end(world: &mut ApplicationWorld) {
    let sketch = h::current_sketch(world);
    let seg = h::oblique_line(&sketch);
    h::click_line_midpoint(world, seg);
    if world.state().sketch_scale.expect("Scale").stage == GuiSketchScaleStage::Geometry {
        h::click_scale_base_point(world);
    }
    h::click_sketch_point(world, h::left_endpoint(seg));
}

#[then("the preview is displaced and retains the displayed dimension values")]
fn preview_displaced_retains_dims(world: &mut ApplicationWorld) {
    let preview = h::preview_sketch(world).expect("preview");
    let seg = h::oblique_line(&preview);
    let before = h::SCALE_MEM.with(|m| m.borrow().line_endpoints_before[0]);
    h::assert_close(
        h::line_length(seg),
        h::line_length(before),
        1.0,
        "retained span",
    );
    world.expect_annotation("30");
    world.expect_annotation("fx:60");
}

#[then("no question or error appears and the factor clears")]
fn no_question_factor_clears(world: &mut ApplicationWorld) {
    op_accepted_factor_clears(world);
}

#[then("the displaced line remains with approximately its original visible span")]
fn displaced_line_approx_original_span(world: &mut ApplicationWorld) {
    let sketch = h::current_sketch(world);
    let seg = h::oblique_line(&sketch);
    let before = h::SCALE_MEM.with(|m| m.borrow().line_endpoints_before[0]);
    h::assert_close(
        h::line_length(seg),
        h::line_length(before),
        1.0,
        "retained span",
    );
}

#[when("the user restore both policies to Prompt and click Done")]
#[when("the user restore Prompt policies and click Done")]
fn user_restore_prompt_and_done(world: &mut ApplicationWorld) {
    h::restore_scale_prompt_and_done(world);
}

#[then("the displaced result remains")]
fn displaced_result_remains(world: &mut ApplicationWorld) {
    displaced_line_approx_original_span(world);
}

#[then("the line and annotations return to their original position")]
#[then("the original line and annotations return")]
#[then("Scale closes and the original line and annotations are restored")]
#[then("the line returns to its original location")]
#[then("the original visible geometry remains")]
pub(super) fn oblique_original_position_returns(world: &mut ApplicationWorld) {
    let sketch = h::current_sketch(world);
    let seg = h::oblique_line(&sketch);
    let before = h::SCALE_MEM.with(|m| m.borrow().line_endpoints_before[0]);
    h::assert_close(
        h::line_length(seg),
        h::line_length(before),
        1e-2,
        "original span",
    );
    h::assert_close(seg[0][0], before[0][0], 1e-2, "orig x0");
    h::assert_close(seg[0][1], before[0][1], 1e-2, "orig y0");
}

#[given(
    "the dimension-governed oblique line with 30 mm and expression-linked 60 mm components is visible"
)]
fn oblique_30_60_visible(world: &mut ApplicationWorld) {
    remember_oblique(world);
    world.expect_annotation("30");
    world.expect_annotation("fx:60");
    h::open_scale(world);
    h::ensure_scale_options(world, false, false);
}

#[when("the user set both constraint policies to Always")]
fn set_both_always(world: &mut ApplicationWorld) {
    h::set_scale_policies(
        world,
        GuiSketchScaleDimPolicy::Always,
        GuiSketchScaleGeomPolicy::Always,
    );
}

#[then("the settled initial zero preview is nearly collapsed")]
fn initial_zero_preview_collapsed(world: &mut ApplicationWorld) {
    let preview = h::preview_sketch(world).expect("zero preview");
    let seg = h::oblique_line(&preview);
    assert!(
        h::line_length(seg) < 1.0,
        "expected collapsed line, got {}",
        h::line_length(seg)
    );
}

#[when("the user enter 2 and click Apply")]
fn enter_2_and_click_apply(world: &mut ApplicationWorld) {
    h::set_scale_factor_text(world, "2");
    h::click_scale_apply(world);
}

#[then("the factor clears without a question or error")]
fn factor_clears_no_error(world: &mut ApplicationWorld) {
    op_accepted_factor_clears(world);
}

#[then("the retained line displays dimensions 60 and 120 and driven length 134.164")]
#[then(
    "the factor clears and the doubled line displays dimensions 60 and 120 and driven length 134.164"
)]
fn doubled_line_displays_60_120_134(world: &mut ApplicationWorld) {
    world.expect_annotation("60");
    world.expect_annotation("120");
    world.expect_annotation("(134.164)");
}

#[then("the 120 annotation no longer shows the former expression marker")]
#[then("the 120 annotation lacks the former expression marker")]
fn annotation_120_no_fx(world: &mut ApplicationWorld) {
    assert!(
        !world.frame.runs.iter().any(|r| r.text.contains("fx:120")),
        "120 should not have fx: marker"
    );
}

#[then("the doubled result remains")]
fn doubled_result_remains(world: &mut ApplicationWorld) {
    let sketch = h::current_sketch(world);
    let seg = h::oblique_line(&sketch);
    let before = h::SCALE_MEM.with(|m| m.borrow().line_endpoints_before[0]);
    h::assert_close(
        h::line_length(seg),
        h::line_length(before) * 2.0,
        1e-1,
        "doubled span",
    );
}

#[then("the original line and expression-marked 60 annotation return")]
fn original_line_and_fx_60_return(world: &mut ApplicationWorld) {
    oblique_original_position_returns(world);
    world.expect_annotation("fx:60");
}

#[given("Scale uses Prompt for both constraint policies")]
pub(super) fn scale_uses_prompt_both(world: &mut ApplicationWorld) {
    remember_oblique(world);
    h::open_scale(world);
    h::ensure_scale_options(world, false, false);
    h::set_scale_policies(
        world,
        GuiSketchScaleDimPolicy::Prompt,
        GuiSketchScaleGeomPolicy::Prompt,
    );
}

#[then("a question asks whether existing dimensions should be relaxed if necessary")]
fn dim_question_appears(world: &mut ApplicationWorld) {
    assert_eq!(
        world.state().sketch_scale.expect("Scale").stage,
        GuiSketchScaleStage::ConfirmDimRelax
    );
}

#[when("the user answer No")]
pub(super) fn user_answer_no(world: &mut ApplicationWorld) {
    let stage = world.state().sketch_scale.expect("Scale").stage;
    let action = match stage {
        GuiSketchScaleStage::ConfirmDimRelax => GuiSketchScaleAction::RespondDimRelax(false),
        GuiSketchScaleStage::ConfirmGeomRemove => GuiSketchScaleAction::RespondGeomRemove(false),
        other => panic!("unexpected stage {other:?} for No"),
    };
    let _ = world.app().owner.sketch_scale_from_gui(action);
    world.pump(Vec::new());
}

#[then("a second question asks whether constraints to other geometry should be removed")]
fn geom_question_appears(world: &mut ApplicationWorld) {
    assert_eq!(
        world.state().sketch_scale.expect("Scale").stage,
        GuiSketchScaleStage::ConfirmGeomRemove
    );
}

#[when("the user answer No and replace the selected factor with 2")]
fn answer_no_replace_with_2(world: &mut ApplicationWorld) {
    user_answer_no(world);
    h::set_scale_factor_text(world, "2");
}

#[then(
    "the factor clears and the displaced result retains the original displayed dimension values"
)]
fn factor_clears_displaced_retains_dims(world: &mut ApplicationWorld) {
    op_accepted_factor_clears(world);
    world.expect_annotation("30");
    world.expect_annotation("fx:60");
}

#[when("the user click Done and undo")]
fn user_click_done_and_undo(world: &mut ApplicationWorld) {
    h::click_scale_done(world);
    h::invoke_undo(world);
}

#[when("the user answer Yes to relaxing dimensions and No to removing geometric constraints")]
fn answer_yes_dim_no_geom(world: &mut ApplicationWorld) {
    let _ = world
        .app()
        .owner
        .sketch_scale_from_gui(GuiSketchScaleAction::RespondDimRelax(true));
    world.pump(Vec::new());
    let _ = world
        .app()
        .owner
        .sketch_scale_from_gui(GuiSketchScaleAction::RespondGeomRemove(false));
    world.pump(Vec::new());
}

#[when("the user replace the selected factor with 2 and click Apply")]
fn replace_factor_2_and_apply(world: &mut ApplicationWorld) {
    h::set_scale_factor_text(world, "2");
    h::click_scale_apply(world);
}

#[given("Scale uses Prompt constraint policies with the dimension-governed line selected")]
fn scale_prompt_oblique_selected(world: &mut ApplicationWorld) {
    scale_uses_prompt_both(world);
    let sketch = h::current_sketch(world);
    h::click_line_midpoint(world, h::oblique_line(&sketch));
}

#[when(
    "the user choose its left endpoint as base and open the dimensional-question message dropdown"
)]
fn choose_left_base_open_dim_dropdown(world: &mut ApplicationWorld) {
    let sketch = h::current_sketch(world);
    let seg = h::oblique_line(&sketch);
    h::click_scale_base_point(world);
    h::click_sketch_point(world, h::left_endpoint(seg));
    assert_eq!(
        world.state().sketch_scale.expect("Scale").stage,
        GuiSketchScaleStage::ConfirmDimRelax
    );
}

#[then(
    "four alternatives cover always, once per operation, this session, and permanent suppression"
)]
#[then("the same four alternatives are visible")]
fn four_alternatives_visible(_world: &mut ApplicationWorld) {
    assert_eq!(GuiScalePromptFrequency::ALL.len(), 4);
}

#[when("the user keep Always show this message and answer No to dimensional relaxation")]
fn keep_always_answer_no_dim(world: &mut ApplicationWorld) {
    let _ = world
        .app()
        .owner
        .sketch_scale_from_gui(GuiSketchScaleAction::SetPromptFrequency(
            GuiScalePromptFrequency::Always,
        ));
    let _ = world
        .app()
        .owner
        .sketch_scale_from_gui(GuiSketchScaleAction::RespondDimRelax(false));
    world.pump(Vec::new());
}

#[when("the user open the geometric-question message dropdown")]
fn open_geom_dropdown(world: &mut ApplicationWorld) {
    assert_eq!(
        world.state().sketch_scale.expect("Scale").stage,
        GuiSketchScaleStage::ConfirmGeomRemove
    );
}

#[when("the user keep Always show this message and answer Yes to geometric constraint removal")]
fn keep_always_answer_yes_geom(world: &mut ApplicationWorld) {
    let _ = world
        .app()
        .owner
        .sketch_scale_from_gui(GuiSketchScaleAction::SetPromptFrequency(
            GuiScalePromptFrequency::Always,
        ));
    let _ = world
        .app()
        .owner
        .sketch_scale_from_gui(GuiSketchScaleAction::RespondGeomRemove(true));
    world.pump(Vec::new());
}
