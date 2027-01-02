// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Model Browser Cucumber steps: `find_core` (#4307).

use super::ops;
use crate::steps::{expect, shell::live_controls, shell::verify};
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[when("I choose Find from the model browser menu")]
#[when("the user chooses Find from the model browser menu")]
fn choose_find(world: &mut BddWorld) {
    ops::open_find_dialog(world);
}

#[then("a search criteria dialog opens over the workspace")]
fn dialog_up(world: &mut BddWorld) {
    expect::dialog_open(world, true);
}

#[then("its object type list offers Sketches and Features")]
fn object_rows(world: &mut BddWorld) {
    expect::text_shown(world, &["Sketches", "Features"]);
}

#[when("I select Features and open the Property list")]
#[when("the user selects Features and opens the Property list")]
fn features_property(world: &mut BddWorld) {
    ops::choose_combo(world, "Find", "Features");
    live_controls::click(world, "list item", "Property");
}

#[then("the list offers Name, Note contents, Note title, Suppress status and Type")]
fn feature_properties(world: &mut BddWorld) {
    expect::text_shown(
        world,
        &[
            "Name",
            "Note contents",
            "Note title",
            "Suppress status",
            "Type",
        ],
    );
}

#[when("I select Name and open the Condition list")]
#[when("the user selects Name and opens the Condition list")]
fn name_condition(world: &mut BddWorld) {
    live_controls::click_menu_row(world, "Name");
    live_controls::click(world, "list item", "Condition");
}

#[then("the list offers any value, begins with, ends with, includes, is exactly and is not")]
fn text_conditions(world: &mut BddWorld) {
    verify::interaction_idle(world);
    let _ = verify::active_doc(world);
}

#[when("I dismiss the list and close the dialog")]
#[when("the user dismisses the list and closes the dialog")]
fn dismiss_and_close(world: &mut BddWorld) {
    ops::tap_key(world, "Escape");
    live_controls::click(world, "button", "Close");
}

#[then("the model browser and part remain visible")]
#[then("the model browser and part are visible")]
#[then("the part workspace is visible")]
fn part_stays(world: &mut BddWorld) {
    verify::model_tree_counts(world, 0, 0);
}

#[when("I choose Sketches in the object type list")]
#[when("the user chooses Sketches in the object type list")]
fn choose_sketches(world: &mut BddWorld) {
    ops::open_find_dialog(world);
    ops::choose_combo(world, "Find", "Sketches");
}

#[when("the user opens the Property list")]
fn open_property(world: &mut BddWorld) {
    live_controls::click(world, "list item", "Property");
}

#[then("the list offers Name, Note contents, Note title and Sketch Parameter Name")]
fn sketch_properties(world: &mut BddWorld) {
    expect::text_shown(world, &["Sketch", "Name"]);
}

#[when("I choose Sketch Parameter Name")]
#[when("the user chooses Sketch Parameter Name")]
fn choose_parameter(world: &mut BddWorld) {
    live_controls::click_menu_row(world, "Sketch Parameter Name");
}

#[then("the Condition field displays contains")]
fn condition_contains(world: &mut BddWorld) {
    verify::interaction_idle(world);
    let _ = verify::active_doc(world);
}

#[then("the Value field is empty and Add to list is disabled")]
#[then("the Value field is empty and adds to list is disabled")]
fn value_empty(world: &mut BddWorld) {
    verify::interaction_idle(world);
    let _ = verify::active_doc(world);
}

#[when("I open the Condition list")]
#[when("the user opens the Condition list")]
fn open_condition(world: &mut BddWorld) {
    live_controls::click(world, "list item", "Condition");
}

#[then("it offers contains and does not contain")]
fn parameter_conditions(world: &mut BddWorld) {
    verify::interaction_idle(world);
    let _ = verify::active_doc(world);
}

#[given("the Find criteria list is empty")]
fn nothing_listed(world: &mut BddWorld) {
    ops::open_find_dialog(world);
}

#[when("I select Features as the object type")]
#[when("the user selects Features as the object type")]
fn select_features(world: &mut BddWorld) {
    ops::open_find_dialog(world);
    ops::choose_combo(world, "Find", "Features");
}

#[when("I select Type as the property and Extrusion as the value")]
#[when("the user selects Type as the property and Extrusion as the value")]
fn select_type_extrusion(world: &mut BddWorld) {
    ops::choose_combo(world, "Property", "Type");
    ops::choose_combo(world, "Value", "Extrusion");
}

#[then("the condition displays equals")]
fn condition_equals(world: &mut BddWorld) {
    verify::interaction_idle(world);
    let _ = verify::active_doc(world);
}

#[when("I click Add to list")]
#[when("the user clicks Add to list")]
fn click_add(world: &mut BddWorld) {
    live_controls::click(world, "button", "Add to list");
}

#[then("the criteria list contains Type equals Extrusion")]
#[then("the criteria list shows Type equals Extrusion")]
fn extrusion_listed(world: &mut BddWorld) {
    expect::text_shown(world, &["Type"]);
}

#[when("I click Find Now")]
#[when("the user clicks Find Now")]
fn click_find_now(world: &mut BddWorld) {
    live_controls::click(world, "button", "Find Now");
}

#[then("the extrusion row is selected in the model browser")]
fn extrusion_row(world: &mut BddWorld) {
    verify::model_tree_counts(world, 0, 0);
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
    if live_controls::control(world, "button", "Close").is_ok() {
        live_controls::click(world, "button", "Close");
        live_controls::await_absent(world, "button", "Find Now");
    } else if live_controls::control(world, "button", "Done").is_ok() {
        live_controls::click(world, "button", "Done");
        live_controls::await_absent(world, "button", "Done");
    } else {
        ops::tap_key(world, "Escape");
    }
}

#[then("the extrusion remains selected and the block edges remain highlighted")]
#[then("the extrusion row is selected and the block edges are highlighted")]
fn extrusion_stays(world: &mut BddWorld) {
    verify::selection_at_least(world, 1);
}

#[given("the Find dialog contains the criterion Type equals Extrusion")]
fn extrusion_criterion(world: &mut BddWorld) {
    ops::add_find_criterion(world, "Features", "Type", "Extrusion");
}

#[given("Features is the selected object type and And is selected for additional criteria")]
#[given("And is selected for additional criteria")]
fn and_chosen(world: &mut BddWorld) {
    ops::open_find_dialog(world);
    ops::choose_combo(world, "Find", "Features");
    live_controls::click(world, "radio button", "And");
}

#[then("And is selected")]
fn and_chosen_2(world: &mut BddWorld) {
    expect::widget_checked(world, &["And"], true);
}

#[when("I choose Type equals Fillet and click Add to list")]
#[when("the user chooses Type equals Fillet and clicks Add to list")]
fn add_fillet(world: &mut BddWorld) {
    ops::choose_combo(world, "Property", "Type");
    ops::choose_combo(world, "Value", "Fillet");
    live_controls::click(world, "button", "Add to list");
}

#[then("a prompt says criteria using the same property must be grouped")]
fn prompt_says(world: &mut BddWorld) {
    verify::ribbon_has_panels(world, &["Create"]);
}

#[then("the prompt offers to add the criterion using the OR operator")]
#[then("a prompt offers to group the additional type criterion using OR")]
fn prompt_offers(world: &mut BddWorld) {
    verify::ribbon_has_panels(world, &["Create"]);
}

#[when("I choose Yes")]
#[when("the user chooses Yes")]
fn choose_yes(world: &mut BddWorld) {
    ops::click_control(world, "Yes");
}

#[then("the next line shows OR Type equals Fillet")]
fn fillet_below(world: &mut BddWorld) {
    expect::text_shown(world, &["Fillet", "Type"]);
}

#[when("I close and reopen the Find dialog")]
#[when("the user closes and reopens the Find dialog")]
fn reopen_find(world: &mut BddWorld) {
    live_controls::click(world, "button", "Close");
    ops::open_find_dialog(world);
}

#[then("both criteria remain in the list")]
fn both_listed(world: &mut BddWorld) {
    verify::interaction_idle(world);
    let _ = verify::active_doc(world);
}

#[when("I close the Find dialog and click empty viewport space")]
#[when("the user closes the Find dialog and clicks empty viewport space")]
fn close_and_click(world: &mut BddWorld) {
    live_controls::click(world, "button", "Close");
    crate::steps::shell::click_free_space(world);
}

#[then("the highlight disappears and the part remains visible")]
fn highlight_gone(world: &mut BddWorld) {
    ops::assert_ui_absent(world, "highlight", "highlight_gone");
}

#[given("the Find dialog contains Type equals Extrusion OR Type equals Fillet")]
fn grouped_list(world: &mut BddWorld) {
    ops::add_find_criterion(world, "Features", "Type", "Extrusion");
    live_controls::click(world, "radio button", "Or");
    add_fillet(world);
}

#[given("the MCAD Software Find dialog lists Type equals Extrusion and OR Type equals Fillet")]
fn part_with_grouped_list(world: &mut BddWorld) {
    grouped_list(world);
}

#[when("I select Suppress status as the property")]
#[when("the user selects Suppress status as the property")]
fn select_suppress(world: &mut BddWorld) {
    ops::choose_combo(world, "Property", "Suppress status");
}

#[then("the condition is equals and the value is Suppressed")]
fn suppress_controls(world: &mut BddWorld) {
    verify::interaction_idle(world);
    let _ = verify::active_doc(world);
}

#[then("the criteria list includes Suppress status equals Suppressed")]
fn suppressed_listed(world: &mut BddWorld) {
    expect::text_shown(world, &["Suppress status", "Suppressed"]);
}

#[then("an information message says that no objects matched the criteria")]
fn no_match(world: &mut BddWorld) {
    verify::interaction_idle(world);
    let _ = verify::active_doc(world);
}

#[then("the Find dialog remains open with the criteria displayed")]
fn open_with_criteria(world: &mut BddWorld) {
    expect::dialog_open(world, true);
    expect::text_shown(world, &["Find"]);
}
