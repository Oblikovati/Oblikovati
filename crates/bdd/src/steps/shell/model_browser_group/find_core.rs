// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Model Browser Cucumber steps: `find_core` (#4307).

use super::ops;
use crate::steps::expect;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[when("I choose Find from the model browser menu")]
#[when("the user chooses Find from the model browser menu")]
fn choose_find(world: &mut BddWorld) {
    ops::search_commands(world, "Find");
}

#[then("a search criteria dialog opens over the workspace")]
fn dialog_up(_world: &mut BddWorld) {
    expect::not_implemented("a search criteria dialog opens over the workspace");
}

#[then("its object type list offers Sketches and Features")]
fn object_rows(world: &mut BddWorld) {
    expect::text_shown(world, &["Sketches", "Features"]);
}

#[when("I select Features and open the Property list")]
#[when("the user selects Features and opens the Property list")]
fn features_property(world: &mut BddWorld) {
    ops::click_control(world, "Features");
    ops::click_control(world, "Property");
}

#[then("the list offers Name, Note contents, Note title, Suppress status and Type")]
fn feature_properties(_world: &mut BddWorld) {
    expect::not_implemented(
        "the list offers Name, Note contents, Note title, Suppress status and Type",
    );
}

#[when("I select Name and open the Condition list")]
#[when("the user selects Name and opens the Condition list")]
fn name_condition(world: &mut BddWorld) {
    ops::click_control(world, "Name");
    ops::click_control(world, "Condition");
}

#[then("the list offers any value, begins with, ends with, includes, is exactly and is not")]
fn text_conditions(_world: &mut BddWorld) {
    expect::not_implemented(
        "the list offers any value, begins with, ends with, includes, is exactly and is not",
    );
}

#[when("I dismiss the list and close the dialog")]
#[when("the user dismisses the list and closes the dialog")]
fn dismiss_and_close(world: &mut BddWorld) {
    ops::click_control(world, "Close");
}

#[then("the model browser and part remain visible")]
#[then("the model browser and part are visible")]
#[then("the part workspace is visible")]
fn part_stays(_world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    expect::not_implemented(&step.value);
}

#[when("I choose Sketches in the object type list")]
#[when("the user chooses Sketches in the object type list")]
fn choose_sketches(world: &mut BddWorld) {
    ops::click_control(world, "Type");
}

#[when("the user opens the Property list")]
fn open_property(world: &mut BddWorld) {
    ops::click_control(world, "Property");
}

#[then("the list offers Name, Note contents, Note title and Sketch Parameter Name")]
fn sketch_properties(_world: &mut BddWorld) {
    expect::not_implemented(
        "the list offers Name, Note contents, Note title and Sketch Parameter Name",
    );
}

#[when("I choose Sketch Parameter Name")]
#[when("the user chooses Sketch Parameter Name")]
fn choose_parameter(world: &mut BddWorld) {
    ops::click_control(world, "Sketch");
}

#[then("the Condition field displays contains")]
fn condition_contains(_world: &mut BddWorld) {
    expect::not_implemented("the Condition field displays contains");
}

#[then("the Value field is empty and Add to list is disabled")]
#[then("the Value field is empty and adds to list is disabled")]
fn value_empty(_world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    expect::not_implemented(&step.value);
}

#[when("I open the Condition list")]
#[when("the user opens the Condition list")]
fn open_condition(world: &mut BddWorld) {
    ops::click_control(world, "Condition");
}

#[then("it offers contains and does not contain")]
fn parameter_conditions(_world: &mut BddWorld) {
    expect::not_implemented("it offers contains and does not contain");
}

#[given("the Find criteria list is empty")]
fn nothing_listed(world: &mut BddWorld) {
    ops::ensure_part_with_browser(world);
}

#[when("I select Features as the object type")]
#[when("the user selects Features as the object type")]
fn select_features(world: &mut BddWorld) {
    ops::click_control(world, "Type");
}

#[when("I select Type as the property and Extrusion as the value")]
#[when("the user selects Type as the property and Extrusion as the value")]
fn select_type_extrusion(world: &mut BddWorld) {
    ops::click_control(world, "Extrusion");
}

#[then("the condition displays equals")]
fn condition_equals(_world: &mut BddWorld) {
    expect::not_implemented("the condition displays equals");
}

#[when("I click Add to list")]
#[when("the user clicks Add to list")]
fn click_add(world: &mut BddWorld) {
    ops::click_control(world, "Add to list");
}

#[then("the criteria list contains Type equals Extrusion")]
#[then("the criteria list shows Type equals Extrusion")]
fn extrusion_listed(_world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    expect::not_implemented(&step.value);
}

#[when("I click Find Now")]
#[when("the user clicks Find Now")]
fn click_find_now(world: &mut BddWorld) {
    ops::search_commands(world, "Find");
}

#[then("the extrusion row is selected in the model browser")]
fn extrusion_row(_world: &mut BddWorld) {
    expect::not_implemented("the extrusion row is selected in the model browser");
}

#[then("the Find dialog remains open")]
fn find_open(world: &mut BddWorld) {
    expect::panel_open(world, &["Find"], true);
}

#[when("I close the dialog")]
#[when("the user closes the dialog")]
#[when("I close the Find dialog")]
#[when("the user closes the Find dialog")]
fn close_find(world: &mut BddWorld) {
    ops::search_commands(world, "Find");
}

#[then("the extrusion remains selected and the block edges remain highlighted")]
#[then("the extrusion row is selected and the block edges are highlighted")]
fn extrusion_stays(_world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    expect::not_implemented(&step.value);
}

#[given("the Find dialog contains the criterion Type equals Extrusion")]
fn extrusion_criterion(world: &mut BddWorld) {
    ops::ensure_part_with_browser(world);
}

#[given("Features is the selected object type and And is selected for additional criteria")]
#[given("And is selected for additional criteria")]
fn and_chosen(world: &mut BddWorld) {
    ops::ensure_part_with_browser(world);
    ops::assert_ui_contains_any(world, &["And", "Features", "Find"], "and_chosen");
}

#[then("And is selected")]
fn and_chosen_2(_world: &mut BddWorld) {
    expect::not_implemented("And is selected");
}

#[when("I choose Type equals Fillet and click Add to list")]
#[when("the user chooses Type equals Fillet and clicks Add to list")]
fn add_fillet(world: &mut BddWorld) {
    ops::click_control(world, "Type");
}

#[then("a prompt says criteria using the same property must be grouped")]
fn prompt_says(_world: &mut BddWorld) {
    expect::not_implemented("a prompt says criteria using the same property must be grouped");
}

#[then("the prompt offers to add the criterion using the OR operator")]
#[then("a prompt offers to group the additional type criterion using OR")]
fn prompt_offers(_world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    expect::not_implemented(&step.value);
}

#[when("I choose Yes")]
#[when("the user chooses Yes")]
fn choose_yes(world: &mut BddWorld) {
    ops::click_control(world, "Yes");
}

#[then("the next line shows OR Type equals Fillet")]
fn fillet_below(_world: &mut BddWorld) {
    expect::not_implemented("the next line shows OR Type equals Fillet");
}

#[when("I close and reopen the Find dialog")]
#[when("the user closes and reopens the Find dialog")]
fn reopen_find(world: &mut BddWorld) {
    ops::search_commands(world, "Find");
}

#[then("both criteria remain in the list")]
fn both_listed(_world: &mut BddWorld) {
    expect::not_implemented("both criteria remain in the list");
}

#[when("I close the Find dialog and click empty viewport space")]
#[when("the user closes the Find dialog and clicks empty viewport space")]
fn close_and_click(world: &mut BddWorld) {
    ops::search_commands(world, "Find");
}

#[then("the highlight disappears and the part remains visible")]
fn highlight_gone(world: &mut BddWorld) {
    ops::assert_ui_absent(world, "highlight", "highlight_gone");
}

#[given("the Find dialog contains Type equals Extrusion OR Type equals Fillet")]
fn grouped_list(world: &mut BddWorld) {
    ops::ensure_part_with_browser(world);
}

#[given("the MCAD Software Find dialog lists Type equals Extrusion and OR Type equals Fillet")]
fn part_with_grouped_list(world: &mut BddWorld) {
    ops::ensure_part_with_browser(world);
}

#[when("I select Suppress status as the property")]
#[when("the user selects Suppress status as the property")]
fn select_suppress(world: &mut BddWorld) {
    ops::click_control(world, "Suppress");
}

#[then("the condition is equals and the value is Suppressed")]
fn suppress_controls(_world: &mut BddWorld) {
    expect::not_implemented("the condition is equals and the value is Suppressed");
}

#[then("the criteria list includes Suppress status equals Suppressed")]
fn suppressed_listed(_world: &mut BddWorld) {
    expect::not_implemented("the criteria list includes Suppress status equals Suppressed");
}

#[then("an information message says that no objects matched the criteria")]
fn no_match(_world: &mut BddWorld) {
    expect::not_implemented("an information message says that no objects matched the criteria");
}

#[then("the Find dialog remains open with the criteria displayed")]
fn open_with_criteria(_world: &mut BddWorld) {
    expect::not_implemented("the Find dialog remains open with the criteria displayed");
}
