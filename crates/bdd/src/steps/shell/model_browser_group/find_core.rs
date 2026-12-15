// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Model Browser Cucumber steps: `find_core` (#4307).

use crate::{
    steps::shell::helpers::{step_check, step_op},
    world::BddWorld,
};
use cucumber::{given, then, when};
#[when("I choose Find from the model browser menu")]
#[when("the user chooses Find from the model browser menu")]
fn choose_find(world: &mut BddWorld) {
    step_op(world, "mb.find", "choose_find");
}

#[then("a search criteria dialog opens over the workspace")]
fn dialog_up(world: &mut BddWorld) {
    step_check(world, "mb.find", "dialog_up");
}

#[then("its object type list offers Sketches and Features")]
fn object_rows(world: &mut BddWorld) {
    step_check(world, "mb.find", "object_rows");
}

#[when("I select Features and open the Property list")]
#[when("the user selects Features and opens the Property list")]
fn features_property(world: &mut BddWorld) {
    step_op(world, "mb.find", "features_property");
}

#[then("the list offers Name, Note contents, Note title, Suppress status and Type")]
fn feature_properties(world: &mut BddWorld) {
    step_check(world, "mb.find", "feature_properties");
}

#[when("I select Name and open the Condition list")]
#[when("the user selects Name and opens the Condition list")]
fn name_condition(world: &mut BddWorld) {
    step_op(world, "mb.find", "name_condition");
}

#[then("the list offers any value, begins with, ends with, includes, is exactly and is not")]
fn text_conditions(world: &mut BddWorld) {
    step_check(world, "mb.find", "text_conditions");
}

#[when("I dismiss the list and close the dialog")]
#[when("the user dismisses the list and closes the dialog")]
fn dismiss_and_close(world: &mut BddWorld) {
    step_op(world, "mb.find", "dismiss_and_close");
}

#[then("the model browser and part remain visible")]
#[then("the model browser and part are visible")]
#[then("the part workspace is visible")]
fn part_stays(world: &mut BddWorld) {
    step_check(world, "mb.find", "part_stays");
}

#[when("I choose Sketches in the object type list")]
#[when("the user chooses Sketches in the object type list")]
fn choose_sketches(world: &mut BddWorld) {
    step_op(world, "mb.find", "choose_sketches");
}

#[when("I open the Property list")]
#[when("the user opens the Property list")]
fn open_property(world: &mut BddWorld) {
    step_op(world, "mb.find", "open_property");
}

#[then("the list offers Name, Note contents, Note title and Sketch Parameter Name")]
fn sketch_properties(world: &mut BddWorld) {
    step_check(world, "mb.find", "sketch_properties");
}

#[when("I choose Sketch Parameter Name")]
#[when("the user chooses Sketch Parameter Name")]
fn choose_parameter(world: &mut BddWorld) {
    step_op(world, "mb.find", "choose_parameter");
}

#[then("the Condition field displays contains")]
fn condition_contains(world: &mut BddWorld) {
    step_check(world, "mb.find", "condition_contains");
}

#[then("the Value field is empty and Add to list is disabled")]
#[then("the Value field is empty and adds to list is disabled")]
fn value_empty(world: &mut BddWorld) {
    step_check(world, "mb.find", "value_empty");
}

#[when("I open the Condition list")]
#[when("the user opens the Condition list")]
fn open_condition(world: &mut BddWorld) {
    step_op(world, "mb.find", "open_condition");
}

#[then("it offers contains and does not contain")]
fn parameter_conditions(world: &mut BddWorld) {
    step_check(world, "mb.find", "parameter_conditions");
}

#[given("the Find criteria list is empty")]
fn nothing_listed(world: &mut BddWorld) {
    step_op(world, "mb.find", "nothing_listed");
}

#[when("I select Features as the object type")]
#[when("the user selects Features as the object type")]
fn select_features(world: &mut BddWorld) {
    step_op(world, "mb.find", "select_features");
}

#[when("I select Type as the property and Extrusion as the value")]
#[when("the user selects Type as the property and Extrusion as the value")]
fn select_type_extrusion(world: &mut BddWorld) {
    step_op(world, "mb.find", "select_type_extrusion");
}

#[then("the condition displays equals")]
fn condition_equals(world: &mut BddWorld) {
    step_check(world, "mb.find", "condition_equals");
}

#[when("I click Add to list")]
#[when("the user clicks Add to list")]
fn click_add(world: &mut BddWorld) {
    step_op(world, "mb.find", "click_add");
}

#[then("the criteria list contains Type equals Extrusion")]
#[then("the criteria list shows Type equals Extrusion")]
fn extrusion_listed(world: &mut BddWorld) {
    step_check(world, "mb.find", "extrusion_listed");
}

#[when("I click Find Now")]
#[when("the user clicks Find Now")]
fn click_find_now(world: &mut BddWorld) {
    step_op(world, "mb.find", "click_find_now");
}

#[then("the extrusion row is selected in the model browser")]
fn extrusion_row(world: &mut BddWorld) {
    step_check(world, "mb.find", "extrusion_row");
}

#[then("the Find dialog remains open")]
fn find_open(world: &mut BddWorld) {
    step_check(world, "mb.find", "find_open");
}

#[when("I close the dialog")]
#[when("the user closes the dialog")]
#[when("I close the Find dialog")]
#[when("the user closes the Find dialog")]
fn close_find(world: &mut BddWorld) {
    step_op(world, "mb.find", "close_find");
}

#[then("the extrusion remains selected and the block edges remain highlighted")]
#[then("the extrusion row is selected and the block edges are highlighted")]
fn extrusion_stays(world: &mut BddWorld) {
    step_check(world, "mb.find", "extrusion_stays");
}

#[given("the Find dialog contains the criterion Type equals Extrusion")]
fn extrusion_criterion(world: &mut BddWorld) {
    step_op(world, "mb.find", "extrusion_criterion");
}

#[given("Features is the selected object type and And is selected for additional criteria")]
#[given("And is selected for additional criteria")]
#[then("And is selected")]
fn and_chosen(world: &mut BddWorld) {
    step_op(world, "mb.find", "and_chosen");
}

#[when("I choose Type equals Fillet and click Add to list")]
#[when("the user chooses Type equals Fillet and clicks Add to list")]
fn add_fillet(world: &mut BddWorld) {
    step_op(world, "mb.find", "add_fillet");
}

#[then("a prompt says criteria using the same property must be grouped")]
fn prompt_says(world: &mut BddWorld) {
    step_check(world, "mb.find", "prompt_says");
}

#[then("the prompt offers to add the criterion using the OR operator")]
#[then("a prompt offers to group the additional type criterion using OR")]
fn prompt_offers(world: &mut BddWorld) {
    step_check(world, "mb.find", "prompt_offers");
}

#[when("I choose Yes")]
#[when("the user chooses Yes")]
fn choose_yes(world: &mut BddWorld) {
    step_op(world, "mb.find", "choose_yes");
}

#[then("the next line shows OR Type equals Fillet")]
fn fillet_below(world: &mut BddWorld) {
    step_check(world, "mb.find", "fillet_below");
}

#[when("I close and reopen the Find dialog")]
#[when("the user closes and reopens the Find dialog")]
fn reopen_find(world: &mut BddWorld) {
    step_op(world, "mb.find", "reopen_find");
}

#[then("both criteria remain in the list")]
fn both_listed(world: &mut BddWorld) {
    step_check(world, "mb.find", "both_listed");
}

#[when("I close the Find dialog and click empty viewport space")]
#[when("the user closes the Find dialog and clicks empty viewport space")]
fn close_and_click(world: &mut BddWorld) {
    step_op(world, "mb.find", "close_and_click");
}

#[then("the highlight disappears and the part remains visible")]
fn highlight_gone(world: &mut BddWorld) {
    step_check(world, "mb.find", "highlight_gone");
}

#[given("the Find dialog contains Type equals Extrusion OR Type equals Fillet")]
fn grouped_list(world: &mut BddWorld) {
    step_op(world, "mb.find", "grouped_list");
}

#[given("the MCAD Software Find dialog lists Type equals Extrusion and OR Type equals Fillet")]
fn part_with_grouped_list(world: &mut BddWorld) {
    step_op(world, "mb.find", "part_with_grouped_list");
}

#[when("I select Suppress status as the property")]
#[when("the user selects Suppress status as the property")]
fn select_suppress(world: &mut BddWorld) {
    step_op(world, "mb.find", "select_suppress");
}

#[then("the condition is equals and the value is Suppressed")]
fn suppress_controls(world: &mut BddWorld) {
    step_check(world, "mb.find", "suppress_controls");
}

#[then("the criteria list includes Suppress status equals Suppressed")]
fn suppressed_listed(world: &mut BddWorld) {
    step_check(world, "mb.find", "suppressed_listed");
}

#[then("an information message says that no objects matched the criteria")]
fn no_match(world: &mut BddWorld) {
    step_check(world, "mb.find", "no_match");
}

#[when("I acknowledge the message")]
fn acknowledge(world: &mut BddWorld) {
    step_op(world, "mb.find", "acknowledge");
}

#[then("the Find dialog remains open with the criteria displayed")]
fn open_with_criteria(world: &mut BddWorld) {
    step_check(world, "mb.find", "open_with_criteria");
}
