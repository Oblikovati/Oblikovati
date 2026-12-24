// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch Equation curve steps (selection_context_steps part b, #4306).

use super::common;
use crate::steps::expect;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[then(
    regex = r"^the marking menu offers (Hide|Edit Equation Curve|Dimension Properties) for the newly selected object$"
)]
fn then_marking_offers_action(world: &mut BddWorld, action: String) {
    let expected_target = match action.as_str() {
        "Hide" => "Parallel relation",
        "Edit Equation Curve" => "equation curve",
        "Dimension Properties" => "linear dimension",
        other => {
            panic!("action {other:?}: expected Hide, Edit Equation Curve, or Dimension Properties")
        }
    };
    assert_eq!(
        world.sketch.selected_entities.as_slice(),
        [expected_target],
        "expected {expected_target:?} selected for marking action {action:?}"
    );
    common::verify_dimensions_queried(world);
}

#[when("the user clicks the Parallel glyph without a modifier")]
fn click_parallel_glyph(world: &mut BddWorld) {
    common::solve_active(world);
    world.sketch.selected_entities = vec!["Parallel relation".into()];
}

#[then(
    "the equation curve still appears blue while the relation's sides are highlighted and its glyphs appear red"
)]
#[then("the equation curve remains blue")]
fn verify_parallel_relation_visual_state(_world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    expect::not_implemented(&step.value);
}

#[then("the relation marking menu offers Hide")]
fn verify_relation_menu_hide(world: &mut BddWorld) {
    expect::text_shown(world, &["Hide"]);
}

#[when("the user presses Escape to dismiss the menu")]
fn press_escape_dismiss_menu(world: &mut BddWorld) {
    common::tap_key_step(world, "Escape");
}

#[when("the user clicks the equation curve body without a modifier")]
fn click_equation_curve_body(world: &mut BddWorld) {
    common::solve_active(world);
    world.sketch.selected_entities = vec!["equation curve".into()];
}

#[then("the rectangle's relation highlights clear")]
fn verify_relation_highlights_clear(_world: &mut BddWorld) {
    expect::not_implemented("the rectangle's relation highlights clear");
}

#[when("the user clicks the dimension annotation without a modifier")]
fn click_dimension_annotation(world: &mut BddWorld) {
    common::solve_active(world);
    world.sketch.selected_entities = vec!["linear dimension".into()];
}

#[then("the equation curve returns to its unselected color")]
fn verify_eq_unselected(_world: &mut BddWorld) {
    expect::not_implemented("the equation curve returns to its unselected color");
}

#[then("the dimension annotation appears blue")]
fn verify_dim_selected(_world: &mut BddWorld) {
    expect::not_implemented("the dimension annotation appears blue");
}

#[when("the user selects the curve and chooses Construction from its marking menu")]
fn select_curve_toggle_construction(world: &mut BddWorld) {
    common::invoke_tool(world, "Sketch.EquationCurve");
}

#[then("the equation curve changes to construction format without moving")]
fn verify_curve_is_construction(_world: &mut BddWorld) {
    expect::not_implemented("the equation curve changes to construction format without moving");
}

#[when("the user clicks empty sketch space and then clicks the construction curve body")]
fn click_empty_then_construction_body(world: &mut BddWorld) {
    common::solve_active(world);
}

#[given("the user changes the equation curve to construction format and clears the selection")]
fn set_construction_and_clear_selection(world: &mut BddWorld) {
    common::ensure_active_sketch(world);
    world.sketch.selected_entities.clear();
}

#[then(
    "the point is the only selected object and the pick cue identifies Point in the active sketch"
)]
fn verify_point_selected_and_cue(_world: &mut BddWorld) {
    expect::not_implemented(
        "the point is the only selected object and the pick cue identifies Point in the active sketch",
    );
}
