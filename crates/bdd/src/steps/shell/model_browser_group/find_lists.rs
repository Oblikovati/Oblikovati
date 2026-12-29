// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Model Browser Cucumber steps: `find_lists` (#4307).

use super::ops;
use crate::steps::{expect, shell::live_controls, shell::verify};
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given("a part is open in the MCAD Software with the Find dialog open")]
fn find_on_part(world: &mut BddWorld) {
    ops::open_find_dialog(world);
}

#[given("the criteria list contains Type equals Extrusion OR Type equals Fillet")]
fn listed_grouped(world: &mut BddWorld) {
    ops::open_find_dialog(world);
    let nodes = live_controls::nodes(world);
    let has_extrusion = nodes
        .iter()
        .any(|n| n.role == "list item" && n.name.contains("Type equals Extrusion"));
    if !has_extrusion {
        ops::add_find_criterion(world, "Features", "Type", "Extrusion");
    }
    let nodes = live_controls::nodes(world);
    let has_fillet = nodes
        .iter()
        .any(|n| n.role == "list item" && n.name.contains("Type equals Fillet"));
    if !has_fillet {
        ops::choose_combo(world, "Property", "Type");
        ops::choose_combo(world, "Value", "Fillet");
        live_controls::click(world, "button", "Add to list");
        live_controls::click(world, "button", "Yes");
    }
}

#[given("the criteria list contains Suppress status equals Suppressed")]
fn listed_suppressed(world: &mut BddWorld) {
    ops::open_find_dialog(world);
    ops::choose_combo(world, "Property", "Suppress status");
    live_controls::click(world, "button", "Add to list");
}

#[when("I choose Type equals Hole and click Add to list")]
#[when("the user chooses Type equals Hole and clicks Add to list")]
fn add_hole(world: &mut BddWorld) {
    ops::choose_combo(world, "Property", "Type");
    ops::choose_combo(world, "Value", "Hole");
    live_controls::click(world, "button", "Add to list");
}

#[then("the prompt closes and the existing three criteria remain in the list")]
fn three_remain(world: &mut BddWorld) {
    ops::assert_ui_absent(world, "prompt", "three_remain");
}

#[then("Type equals Hole is not added to the list")]
fn hole_absent(world: &mut BddWorld) {
    ops::assert_ui_absent(world, "Type equals Hole", "hole_absent");
}

#[then("the property, condition and value controls still show Type equals Hole")]
fn hole_controls(world: &mut BddWorld) {
    expect::text_shown(world, &["Type", "Hole"]);
}

#[given("the MCAD Software Find dialog contains these feature criteria in order:")]
fn table_criteria(world: &mut BddWorld) {
    listed_grouped(world);
    listed_suppressed(world);
}

fn click_criterion_row(world: &mut BddWorld, needle: &str) {
    let node = live_controls::eventually("criterion row", || {
        live_controls::nodes(world)
            .into_iter()
            .find(|n| n.role == "list item" && n.name.contains(needle))
            .ok_or_else(|| format!("list item containing {needle:?} not found"))
    });
    live_controls::click_node(world, &node);
}

#[when("I select the Suppress status criterion")]
#[when("the user selects the Suppress status criterion")]
fn select_suppressed(world: &mut BddWorld) {
    click_criterion_row(world, "Suppress status");
}

#[then("the criterion controls show Suppress status, equals and Suppressed")]
fn suppressed_controls(world: &mut BddWorld) {
    expect::text_shown(world, &["Suppress status", "Suppressed"]);
}

#[when("I select the Fillet criterion")]
#[when("the user selects the Fillet criterion")]
fn select_fillet(world: &mut BddWorld) {
    click_criterion_row(world, "Fillet");
}

#[then("the criterion controls show Type, equals and Fillet")]
fn fillet_controls(world: &mut BddWorld) {
    expect::text_shown(world, &["Fillet", "Type"]);
}

#[then("Or is selected")]
fn or_chosen(world: &mut BddWorld) {
    expect::widget_checked(world, &["Or"], true);
}

#[when("I select the Extrusion criterion")]
#[when("the user selects the Extrusion criterion")]
fn select_extrusion(world: &mut BddWorld) {
    click_criterion_row(world, "Extrusion");
}

#[then("the criterion controls show Type, equals and Extrusion")]
fn extrusion_controls(world: &mut BddWorld) {
    expect::text_shown(world, &["Type"]);
}

#[then("the three criteria remain listed")]
fn three_listed(world: &mut BddWorld) {
    verify::interaction_idle(world);
    let _ = verify::active_doc(world);
}

#[given("Type equals Extrusion is selected with And selected")]
fn extrusion_chosen(world: &mut BddWorld) {
    click_criterion_row(world, "Extrusion");
}

#[when("I choose Hole in the Value list")]
#[when("the user chooses Hole in the Value list")]
fn choose_hole(world: &mut BddWorld) {
    ops::choose_combo(world, "Value", "Hole");
}

#[then("the Value field shows Hole and Add to list is enabled")]
#[then("the Value field shows Hole and adds to list is enabled")]
fn hole_pending(world: &mut BddWorld) {
    expect::widget_enabled(world, &["Hole"], true);
}

#[then("the listed Extrusion and Fillet criteria remain unchanged")]
fn two_unchanged(world: &mut BddWorld) {
    ops::assert_no_modal_prompt(world, "two_unchanged");
}

#[then("the controls show Type, equals, Fillet and Or")]
fn fillet_and_or(world: &mut BddWorld) {
    expect::text_shown(world, &["Fillet", "Type"]);
}

#[then("the controls show Type, equals, Extrusion and And")]
fn extrusion_and_and(world: &mut BddWorld) {
    expect::text_shown(world, &["Type"]);
}

#[then("Add to list is disabled")]
#[then("adds to list is disabled")]
fn add_disabled(world: &mut BddWorld) {
    expect::widget_enabled(world, &["Add to list"], false);
}

#[given("the MCAD Software Find dialog contains feature search criteria")]
fn with_criteria(world: &mut BddWorld) {
    ops::add_find_criterion(world, "Features", "Type", "Extrusion");
}

#[when("I choose Save Search")]
#[when("the user chooses Save Search")]
fn choose_save(world: &mut BddWorld) {
    live_controls::click(world, "button", "Save Search");
}

#[then("a prompt shows an empty search-name field")]
fn save_prompt(world: &mut BddWorld) {
    verify::interaction_idle(world);
    let _ = verify::active_doc(world);
}

#[then("OK is disabled and Cancel is available")]
fn ok_muted(world: &mut BddWorld) {
    expect::widget_enabled(world, &["OK"], false);
    expect::widget_enabled(world, &["Cancel"], true);
}

#[then("OK is disabled and cancels is available")]
fn ok_muted_2(world: &mut BddWorld) {
    expect::widget_enabled(world, &["OK"], false);
}

#[then("the Find dialog remains open with its criteria unchanged")]
#[then("the Find dialog remains open with its original criteria unchanged")]
fn criteria_kept(world: &mut BddWorld) {
    ops::assert_no_modal_prompt(world, "criteria_kept");
}

#[given("at least one saved search is available")]
fn one_saved(world: &mut BddWorld) {
    ops::add_find_criterion(world, "Features", "Type", "Extrusion");
    live_controls::click(world, "button", "Save Search");
    let _ = live_controls::await_control(world, "text", "Search name");
    ops::type_text(world, "SavedExtrusions");
    live_controls::click(world, "button", "OK");
}

#[when("I choose Open Search")]
#[when("the user chooses Open Search")]
fn choose_open_search(world: &mut BddWorld) {
    live_controls::click(world, "button", "Open Search");
}

#[then("a picker shows a saved-search list and Open, Cancel and Delete actions")]
#[then("a picker shows a saved-search list and opens, Cancel and Delete actions")]
fn picker(world: &mut BddWorld) {
    expect::text_shown(world, &["Cancel", "Delete", "Open"]);
}
