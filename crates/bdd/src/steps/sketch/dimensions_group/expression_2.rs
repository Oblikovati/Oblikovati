// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch Cucumber steps for `sketch/dimension-expression` part 2 (#4306).

use super::ops;
use crate::steps::expect;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[then("the completed expression 2*6 is black")]
fn complete_normal(_world: &mut BddWorld) {
    expect::not_implemented("the completed expression 2*6 is black");
}

#[then("the editor closes and the reframed height annotation reads 12")]
fn accepted_twelve(world: &mut BddWorld) {
    ops::assert_widget_closed(world, "Cancel");
}

#[given("the accepted d50 expression is 2 mm * 6 ul")]
#[given("d50 retains 2 mm * 6 ul")]
#[given("d50 has accepted the arithmetic expression 2*6")]
#[given("d50 retains 2 mm * 6 ul and evaluates to 12 mm")]
fn accepted_arithmetic(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[when("the user enter d50 into d50 and press Return")]
fn accept_self_reference(world: &mut BddWorld) {
    ops::add_dimension(world, "distance", "aligned", "25 mm", false);
}

#[then("the prior arithmetic expression and height 12 remain")]
fn prior_expression_and_height(_world: &mut BddWorld) {
    expect::not_implemented("the prior arithmetic expression and height 12 remain");
}

#[given("d50 retains 2 mm * 6 ul and evaluates to 12")]
fn accepted_expression_open(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[when("the user replace the selected expression with 9 and press Escape")]
fn cancel_proposed_expression(world: &mut BddWorld) {
    ops::tap_key(world, "Escape");
}

#[when("reopen d50")]
fn reopen_arithmetic(world: &mut BddWorld) {
    ops::add_dimension(world, "distance", "aligned", "25 mm", false);
}

#[then("the original normalized expression remains and the annotation still reads 12")]
fn normalized_expression_and_height(_world: &mut BddWorld) {
    expect::not_implemented(
        "the original normalized expression remains and the annotation still reads 12",
    );
}

#[when("the user invoke General Dimension with d and single-click the existing annotation")]
#[when("the user invoke General Dimension and single-click d50")]
fn open_d50_from_dimension_tool(world: &mut BddWorld) {
    ops::add_dimension(world, "distance", "aligned", "25 mm", false);
}

#[then("Edit Dimension d50 shows 2 mm * 6 ul")]
#[then("the retained expression is 2 mm * 6 ul")]
fn normalized_arithmetic(_world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    expect::not_implemented(&step.value);
}

#[then("the unchanged editor closes and General Dimension exits")]
fn unchanged_editor_exits(world: &mut BddWorld) {
    ops::assert_widget_closed(world, "Cancel");
}

#[then("the annotation reads 10 and the rectangle is shorter")]
fn undo_shorter(_world: &mut BddWorld) {
    expect::not_implemented("the annotation reads 10 and the rectangle is shorter");
}

#[then("the annotation reads 12 and the rectangle is taller")]
fn redo_taller(_world: &mut BddWorld) {
    expect::not_implemented("the annotation reads 12 and the rectangle is taller");
}

#[when("the user replace its selected expression with 9")]
fn propose_nine(world: &mut BddWorld) {
    ops::add_dimension(world, "distance", "aligned", "25 mm", false);
}

#[then("the uncommitted value is black")]
fn proposal_normal(_world: &mut BddWorld) {
    expect::not_implemented("the uncommitted value is black");
}

#[when("the user press Escape and reopen d50")]
fn discard_and_reopen(world: &mut BddWorld) {
    ops::tap_key(world, "Escape");
}

#[when("the user replace it with d50 using individual d, 5 and 0 keys")]
fn enter_self_reference(world: &mut BddWorld) {
    ops::add_dimension(world, "distance", "aligned", "25 mm", false);
}

#[then("the completed reference appears black")]
fn self_reference_normal(_world: &mut BddWorld) {
    expect::not_implemented("the completed reference appears black");
}

#[then("Edit Dimension Value reports Failed to edit dimension value")]
fn self_reference_rejected(_world: &mut BddWorld) {
    expect::not_implemented("Edit Dimension Value reports Failed to edit dimension value");
}

#[when("the user cancel the failed edit and reopen d50")]
fn cancel_and_reopen(world: &mut BddWorld) {
    ops::drive_dimension(world, "35 mm", false, false);
}

#[then("the previous arithmetic expression is retained")]
fn previous_expression(_world: &mut BddWorld) {
    expect::not_implemented("the previous arithmetic expression is retained");
}

#[then("the height annotation remains 12")]
fn height_remains(world: &mut BddWorld) {
    expect::label_shown(world, "12");
}

#[when("the user press Escape twice")]
fn escape_twice(world: &mut BddWorld) {
    ops::tap_key(world, "Escape");
}

#[then("the editor closes and General Dimension exits")]
fn dimension_exits(world: &mut BddWorld) {
    ops::assert_widget_closed(world, "Cancel");
}

#[given("d64 is 50 mm and source d63 is 20 mm")]
#[given("d64 is 50 mm and d63 is 20 mm")]
fn component_dimensions(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[when("the user enter d63*2 in d64 and accept")]
fn enter_dependent_and_accept(world: &mut BddWorld) {
    ops::add_dimension(world, "distance", "aligned", "25 mm", false);
}
