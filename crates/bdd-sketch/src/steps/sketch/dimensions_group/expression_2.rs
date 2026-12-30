// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch Cucumber steps for `sketch/dimension-expression` part 2 (#4306, #4430).

use super::{annotation, expression_tool, line_tool, round_tool};
use crate::steps::expect;
use crate::world::BddWorld;
use cucumber::{given, then, when};

/// The fixtures keep the formula of the height d50 in this form.
const HEIGHT: &str = "2 mm * 6 ul";

#[then("the completed expression 2*6 is black")]
fn complete_normal(world: &mut BddWorld) {
    expect::field_value(world, "Value", "2*6");
    expect::normal_text(world, "Value");
}

#[then("the editor closes and the reframed height annotation reads 12")]
fn accepted_twelve(world: &mut BddWorld) {
    round_tool::editor_closed(world);
    expression_tool::rectangle_is_high(world, "12");
}

#[given("the accepted d50 expression is 2 mm * 6 ul")]
#[given("d50 retains 2 mm * 6 ul")]
#[given("d50 has accepted the arithmetic expression 2*6")]
#[given("d50 retains 2 mm * 6 ul and evaluates to 12 mm")]
#[given("d50 retains 2 mm * 6 ul and evaluates to 12")]
fn accepted_arithmetic(world: &mut BddWorld) {
    expression_tool::rectangle_is_high(world, "12");
    expression_tool::open(world, "12");
    round_tool::editor_holds(world, "d50", HEIGHT);
    round_tool::leave(world);
}

#[when("the user enter d50 into d50 and press Return")]
fn accept_self_reference(world: &mut BddWorld) {
    expression_tool::open(world, "12");
    expression_tool::try_to_accept(world, "d50");
}

#[then("the prior arithmetic expression and height 12 remain")]
#[then("the original normalized expression remains and the annotation still reads 12")]
fn prior_expression_and_height(world: &mut BddWorld) {
    round_tool::editor_holds(world, "d50", HEIGHT);
    expression_tool::rectangle_is_high(world, "12");
}

#[when("the user replace the selected expression with 9 and press Escape")]
fn cancel_proposed_expression(world: &mut BddWorld) {
    expression_tool::open(world, "12");
    round_tool::type_keys(world, "9");
    annotation::escape(world, 1);
    round_tool::editor_closed(world);
}

#[when("reopen d50")]
#[when("the user invoke General Dimension with d and single-click the existing annotation")]
#[when("the user invoke General Dimension and single-click d50")]
fn open_d50_from_dimension_tool(world: &mut BddWorld) {
    expression_tool::open(world, "12");
}

#[then("Edit Dimension d50 shows 2 mm * 6 ul")]
#[then("the retained expression is 2 mm * 6 ul")]
#[then("the previous arithmetic expression is retained")]
fn normalized_arithmetic(world: &mut BddWorld) {
    round_tool::editor_holds(world, "d50", HEIGHT);
}

#[then("the unchanged editor closes and General Dimension exits")]
#[then("the editor closes and General Dimension exits")]
fn dimension_exits(world: &mut BddWorld) {
    round_tool::editor_closed(world);
    expect::status(world, &["Ready"]);
}

#[then("the annotation reads 10 and the rectangle is shorter")]
fn undo_shorter(world: &mut BddWorld) {
    expression_tool::rectangle_is_high(world, "10");
}

#[then("the annotation reads 12 and the rectangle is taller")]
fn redo_taller(world: &mut BddWorld) {
    expression_tool::rectangle_is_high(world, "12");
}

#[when("the user replace its selected expression with 9")]
fn propose_nine(world: &mut BddWorld) {
    round_tool::type_keys(world, "9");
}

#[then("the uncommitted value is black")]
fn proposal_normal(world: &mut BddWorld) {
    expect::field_value(world, "Value", "9");
    expect::normal_text(world, "Value");
    line_tool::is_long(world, 1, 12.0);
}

#[when("the user press Escape and reopen d50")]
fn discard_and_reopen(world: &mut BddWorld) {
    annotation::escape(world, 1);
    expression_tool::open(world, "12");
}

#[when("the user replace it with d50 using individual d, 5 and 0 keys")]
fn enter_self_reference(world: &mut BddWorld) {
    expression_tool::open(world, "12");
    round_tool::type_keys(world, "d50");
}

#[then("the completed reference appears black")]
fn self_reference_normal(world: &mut BddWorld) {
    expect::field_value(world, "Value", "d50");
    expect::normal_text(world, "Value");
}

#[then("Edit Dimension Value reports Failed to edit dimension value")]
fn self_reference_rejected(world: &mut BddWorld) {
    expression_tool::refused(world);
}

#[when("the user cancel the failed edit and reopen d50")]
fn cancel_and_reopen(world: &mut BddWorld) {
    expression_tool::cancel_and_reopen(world, "12");
}

#[then("the height annotation remains 12")]
fn height_remains(world: &mut BddWorld) {
    expression_tool::rectangle_is_high(world, "12");
}

#[when("the user press Escape twice")]
fn escape_twice(world: &mut BddWorld) {
    annotation::escape(world, 2);
}

#[given("d64 is 50 mm and source d63 is 20 mm")]
#[given("d64 is 50 mm and d63 is 20 mm")]
fn component_dimensions(world: &mut BddWorld) {
    annotation::shown(world, &["50", "20"]);
    line_tool::spans(world, 0, [20.0, 50.0]);
}

#[when("the user enter d63*2 in d64 and accept")]
fn enter_dependent_and_accept(world: &mut BddWorld) {
    expression_tool::set(world, "50", "d63*2");
}
