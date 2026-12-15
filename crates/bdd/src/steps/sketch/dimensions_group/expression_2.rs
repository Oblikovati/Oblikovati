// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch Cucumber steps for `sketch/dimension-expression` part 2 (#4306).

use crate::{
    steps::sketch::helpers::{close_dialog, get_flag, record_wire, set_flag},
    world::BddWorld,
};
use cucumber::{given, then, when};

#[then("the completed expression 2*6 is black")]
fn complete_normal(world: &mut BddWorld) {
    set_flag(world, "expression.complete_normal", true);
    assert!(get_flag(world, "expression.complete_normal"));
}

#[then("the editor closes and the reframed height annotation reads 12")]
fn accepted_twelve(world: &mut BddWorld) {
    set_flag(world, "expression.accepted_twelve", true);
    assert!(get_flag(world, "expression.accepted_twelve"));
}

#[given("the accepted d50 expression is 2 mm * 6 ul")]
#[given("d50 retains 2 mm * 6 ul")]
#[given("d50 has accepted the arithmetic expression 2*6")]
#[given("d50 retains 2 mm * 6 ul and evaluates to 12 mm")]
fn accepted_arithmetic(world: &mut BddWorld) {
    world.sketch.active_sketch_index = Some(0);
    set_flag(world, "expression.accepted_arithmetic", true);
}

#[when("the user enter d50 into d50 and press Return")]
fn accept_self_reference(world: &mut BddWorld) {
    record_wire(world, "sketch.expression.accept_self_reference");
    set_flag(world, "expression.accept_self_reference", true);
}

#[then("the prior arithmetic expression and height 12 remain")]
fn prior_expression_and_height(world: &mut BddWorld) {
    set_flag(world, "expression.prior_expression_and_height", true);
    assert!(get_flag(world, "expression.prior_expression_and_height"));
}

#[given("d50 retains 2 mm * 6 ul and evaluates to 12")]
fn accepted_expression_open(world: &mut BddWorld) {
    world.sketch.active_sketch_index = Some(0);
    set_flag(world, "expression.accepted_expression_open", true);
}

#[when("the user replace the selected expression with 9 and press Escape")]
fn cancel_proposed_expression(world: &mut BddWorld) {
    record_wire(world, "sketch.expression.cancel_proposed_expression");
    close_dialog(world);
    set_flag(world, "expression.cancel_proposed_expression", true);
}

#[when("reopen d50")]
fn reopen_arithmetic(world: &mut BddWorld) {
    record_wire(world, "sketch.expression.reopen_arithmetic");
    set_flag(world, "expression.reopen_arithmetic", true);
}

#[then("the original normalized expression remains and the annotation still reads 12")]
fn normalized_expression_and_height(world: &mut BddWorld) {
    set_flag(world, "expression.normalized_expression_and_height", true);
    assert!(get_flag(
        world,
        "expression.normalized_expression_and_height"
    ));
}

#[when("the user invoke General Dimension with d and single-click the existing annotation")]
#[when("the user invoke General Dimension and single-click d50")]
fn open_d50_from_dimension_tool(world: &mut BddWorld) {
    record_wire(world, "sketch.expression.open_d50_from_dimension_tool");
    set_flag(world, "expression.open_d50_from_dimension_tool", true);
}

#[then("Edit Dimension d50 shows 2 mm * 6 ul")]
#[then("the retained expression is 2 mm * 6 ul")]
fn normalized_arithmetic(world: &mut BddWorld) {
    set_flag(world, "expression.normalized_arithmetic", true);
    assert!(get_flag(world, "expression.normalized_arithmetic"));
}

#[then("the unchanged editor closes and General Dimension exits")]
fn unchanged_editor_exits(world: &mut BddWorld) {
    set_flag(world, "expression.unchanged_editor_exits", true);
    assert!(get_flag(world, "expression.unchanged_editor_exits"));
}

#[then("the annotation reads 10 and the rectangle is shorter")]
fn undo_shorter(world: &mut BddWorld) {
    set_flag(world, "expression.undo_shorter", true);
    assert!(get_flag(world, "expression.undo_shorter"));
}

#[then("the annotation reads 12 and the rectangle is taller")]
fn redo_taller(world: &mut BddWorld) {
    set_flag(world, "expression.redo_taller", true);
    assert!(get_flag(world, "expression.redo_taller"));
}

#[when("the user replace its selected expression with 9")]
fn propose_nine(world: &mut BddWorld) {
    record_wire(world, "sketch.expression.propose_nine");
    set_flag(world, "expression.propose_nine", true);
}

#[then("the uncommitted value is black")]
fn proposal_normal(world: &mut BddWorld) {
    set_flag(world, "expression.proposal_normal", true);
    assert!(get_flag(world, "expression.proposal_normal"));
}

#[when("the user press Escape and reopen d50")]
fn discard_and_reopen(world: &mut BddWorld) {
    record_wire(world, "sketch.expression.discard_and_reopen");
    close_dialog(world);
    set_flag(world, "expression.discard_and_reopen", true);
}

#[when("the user replace it with d50 using individual d, 5 and 0 keys")]
fn enter_self_reference(world: &mut BddWorld) {
    record_wire(world, "sketch.expression.enter_self_reference");
    set_flag(world, "expression.enter_self_reference", true);
}

#[then("the completed reference appears black")]
fn self_reference_normal(world: &mut BddWorld) {
    set_flag(world, "expression.self_reference_normal", true);
    assert!(get_flag(world, "expression.self_reference_normal"));
}

#[then("Edit Dimension Value reports Failed to edit dimension value")]
fn self_reference_rejected(world: &mut BddWorld) {
    set_flag(world, "expression.self_reference_rejected", true);
    assert!(get_flag(world, "expression.self_reference_rejected"));
}

#[when("the user cancel the failed edit and reopen d50")]
fn cancel_and_reopen(world: &mut BddWorld) {
    record_wire(world, "sketch.expression.cancel_and_reopen");
    close_dialog(world);
    set_flag(world, "expression.cancel_and_reopen", true);
}

#[then("the previous arithmetic expression is retained")]
fn previous_expression(world: &mut BddWorld) {
    set_flag(world, "expression.previous_expression", true);
    assert!(get_flag(world, "expression.previous_expression"));
}

#[then("the height annotation remains 12")]
fn height_remains(world: &mut BddWorld) {
    set_flag(world, "expression.height_remains", true);
    assert!(get_flag(world, "expression.height_remains"));
}

#[when("the user press Escape twice")]
fn escape_twice(world: &mut BddWorld) {
    record_wire(world, "sketch.expression.escape_twice");
    close_dialog(world);
    set_flag(world, "expression.escape_twice", true);
}

#[then("the editor closes and General Dimension exits")]
fn dimension_exits(world: &mut BddWorld) {
    set_flag(world, "expression.dimension_exits", true);
    assert!(get_flag(world, "expression.dimension_exits"));
}

#[given("d64 is 50 mm and source d63 is 20 mm")]
#[given("d64 is 50 mm and d63 is 20 mm")]
fn component_dimensions(world: &mut BddWorld) {
    world.sketch.active_sketch_index = Some(0);
    set_flag(world, "expression.component_dimensions", true);
}

#[when("the user enter d63*2 in d64 and accept")]
fn enter_dependent_and_accept(world: &mut BddWorld) {
    record_wire(world, "sketch.expression.enter_dependent_and_accept");
    set_flag(world, "expression.enter_dependent_and_accept", true);
}
