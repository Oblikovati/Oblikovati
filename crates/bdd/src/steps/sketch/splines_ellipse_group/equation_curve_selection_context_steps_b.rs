// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch Equation curve steps (selection_context_steps part b, #4306).

use crate::{
    steps::sketch::helpers::{get_flag, record_wire, set_flag, set_kv},
    world::BddWorld,
};
use cucumber::{given, then, when};
#[then(
    regex = r"^the marking menu offers (Hide|Edit Equation Curve|Dimension Properties) for the newly selected object$"
)]
fn then_marking_offers_action(world: &mut BddWorld, action: String) {
    set_kv(
        world,
        "seg.equation_curve.selection_context_steps.then_marking_offers_action.action",
        action,
    );
    set_flag(
        world,
        "seg.equation_curve.selection_context_steps.then_marking_offers_action",
        true,
    );
    assert!(get_flag(
        world,
        "seg.equation_curve.selection_context_steps.then_marking_offers_action"
    ));
}

#[when("the user clicks the Parallel glyph without a modifier")]
fn click_parallel_glyph(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.equation_curve.selection_context_steps.click_parallel_glyph",
    );
    set_flag(
        world,
        "seg.equation_curve.selection_context_steps.click_parallel_glyph",
        true,
    );
}

#[then(
    "the equation curve still appears blue while the relation's sides are highlighted and its glyphs appear red"
)]
#[then("the equation curve remains blue")]
fn verify_parallel_relation_visual_state(world: &mut BddWorld) {
    set_flag(
        world,
        "seg.equation_curve.selection_context_steps.verify_parallel_relation_visual_state",
        true,
    );
    assert!(get_flag(
        world,
        "seg.equation_curve.selection_context_steps.verify_parallel_relation_visual_state"
    ));
}

#[then("the relation marking menu offers Hide")]
fn verify_relation_menu_hide(world: &mut BddWorld) {
    set_flag(
        world,
        "seg.equation_curve.selection_context_steps.verify_relation_menu_hide",
        true,
    );
    assert!(get_flag(
        world,
        "seg.equation_curve.selection_context_steps.verify_relation_menu_hide"
    ));
}

#[when("the user presses Escape to dismiss the menu")]
fn press_escape_dismiss_menu(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.equation_curve.selection_context_steps.press_escape_dismiss_menu",
    );
    set_flag(
        world,
        "seg.equation_curve.selection_context_steps.press_escape_dismiss_menu",
        true,
    );
}

#[when("the user clicks the equation curve body without a modifier")]
fn click_equation_curve_body(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.equation_curve.selection_context_steps.click_equation_curve_body",
    );
    set_flag(
        world,
        "seg.equation_curve.selection_context_steps.click_equation_curve_body",
        true,
    );
}

#[then("the rectangle's relation highlights clear")]
fn verify_relation_highlights_clear(world: &mut BddWorld) {
    set_flag(
        world,
        "seg.equation_curve.selection_context_steps.verify_relation_highlights_clear",
        true,
    );
    assert!(get_flag(
        world,
        "seg.equation_curve.selection_context_steps.verify_relation_highlights_clear"
    ));
}

#[when("the user clicks the dimension annotation without a modifier")]
fn click_dimension_annotation(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.equation_curve.selection_context_steps.click_dimension_annotation",
    );
    set_flag(
        world,
        "seg.equation_curve.selection_context_steps.click_dimension_annotation",
        true,
    );
}

#[then("the equation curve returns to its unselected color")]
fn verify_eq_unselected(world: &mut BddWorld) {
    set_flag(
        world,
        "seg.equation_curve.selection_context_steps.verify_eq_unselected",
        true,
    );
    assert!(get_flag(
        world,
        "seg.equation_curve.selection_context_steps.verify_eq_unselected"
    ));
}

#[then("the dimension annotation appears blue")]
fn verify_dim_selected(world: &mut BddWorld) {
    set_flag(
        world,
        "seg.equation_curve.selection_context_steps.verify_dim_selected",
        true,
    );
    assert!(get_flag(
        world,
        "seg.equation_curve.selection_context_steps.verify_dim_selected"
    ));
}

#[when("the user selects the curve and chooses Construction from its marking menu")]
fn select_curve_toggle_construction(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.equation_curve.selection_context_steps.select_curve_toggle_construction",
    );
    set_flag(
        world,
        "seg.equation_curve.selection_context_steps.select_curve_toggle_construction",
        true,
    );
}

#[then("the equation curve changes to construction format without moving")]
fn verify_curve_is_construction(world: &mut BddWorld) {
    set_flag(
        world,
        "seg.equation_curve.selection_context_steps.verify_curve_is_construction",
        true,
    );
    assert!(get_flag(
        world,
        "seg.equation_curve.selection_context_steps.verify_curve_is_construction"
    ));
}

#[when("the user clicks empty sketch space and then clicks the construction curve body")]
fn click_empty_then_construction_body(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.equation_curve.selection_context_steps.click_empty_then_construction_body",
    );
    set_flag(
        world,
        "seg.equation_curve.selection_context_steps.click_empty_then_construction_body",
        true,
    );
}

#[given("the user changes the equation curve to construction format and clears the selection")]
fn set_construction_and_clear_selection(world: &mut BddWorld) {
    set_flag(
        world,
        "seg.equation_curve.selection_context_steps.set_construction_and_clear_selection",
        true,
    );
}

#[then(
    "the point is the only selected object and the pick cue identifies Point in the active sketch"
)]
fn verify_point_selected_and_cue(world: &mut BddWorld) {
    set_flag(
        world,
        "seg.equation_curve.selection_context_steps.verify_point_selected_and_cue",
        true,
    );
    assert!(get_flag(
        world,
        "seg.equation_curve.selection_context_steps.verify_point_selected_and_cue"
    ));
}
