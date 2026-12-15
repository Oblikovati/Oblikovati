// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Model Browser Cucumber steps: `find_lists` (#4307).

use crate::{
    steps::shell::helpers::{step_check, step_op},
    world::BddWorld,
};
use cucumber::{given, then, when};
#[given("a part is open in the MCAD Software with the Find dialog open")]
fn find_on_part(world: &mut BddWorld) {
    step_op(world, "mb.find_lists", "find_on_part");
}

#[given("the criteria list contains Type equals Extrusion OR Type equals Fillet")]
fn listed_grouped(world: &mut BddWorld) {
    step_op(world, "mb.find_lists", "listed_grouped");
}

#[given("the criteria list contains Suppress status equals Suppressed")]
fn listed_suppressed(world: &mut BddWorld) {
    step_op(world, "mb.find_lists", "listed_suppressed");
}

#[when("I choose Type equals Hole and click Add to list")]
#[when("the user chooses Type equals Hole and clicks Add to list")]
fn add_hole(world: &mut BddWorld) {
    step_op(world, "mb.find_lists", "add_hole");
}

#[then("the prompt closes and the existing three criteria remain in the list")]
fn three_remain(world: &mut BddWorld) {
    step_check(world, "mb.find_lists", "three_remain");
}

#[then("Type equals Hole is not added to the list")]
fn hole_absent(world: &mut BddWorld) {
    step_check(world, "mb.find_lists", "hole_absent");
}

#[then("the property, condition and value controls still show Type equals Hole")]
fn hole_controls(world: &mut BddWorld) {
    step_check(world, "mb.find_lists", "hole_controls");
}

#[given("the MCAD Software Find dialog contains these feature criteria in order:")]
fn table_criteria(world: &mut BddWorld) {
    step_op(world, "mb.find_lists", "table_criteria");
}

#[when("I select the Suppress status criterion")]
#[when("the user selects the Suppress status criterion")]
fn select_suppressed(world: &mut BddWorld) {
    step_op(world, "mb.find_lists", "select_suppressed");
}

#[then("the criterion controls show Suppress status, equals and Suppressed")]
fn suppressed_controls(world: &mut BddWorld) {
    step_check(world, "mb.find_lists", "suppressed_controls");
}

#[when("I select the Fillet criterion")]
#[when("the user selects the Fillet criterion")]
fn select_fillet(world: &mut BddWorld) {
    step_op(world, "mb.find_lists", "select_fillet");
}

#[then("the criterion controls show Type, equals and Fillet")]
fn fillet_controls(world: &mut BddWorld) {
    step_check(world, "mb.find_lists", "fillet_controls");
}

#[then("Or is selected")]
fn or_chosen(world: &mut BddWorld) {
    step_check(world, "mb.find_lists", "or_chosen");
}

#[when("I select the Extrusion criterion")]
#[when("the user selects the Extrusion criterion")]
fn select_extrusion(world: &mut BddWorld) {
    step_op(world, "mb.find_lists", "select_extrusion");
}

#[then("the criterion controls show Type, equals and Extrusion")]
fn extrusion_controls(world: &mut BddWorld) {
    step_check(world, "mb.find_lists", "extrusion_controls");
}

#[then("the three criteria remain listed")]
fn three_listed(world: &mut BddWorld) {
    step_check(world, "mb.find_lists", "three_listed");
}

#[given("Type equals Extrusion is selected with And selected")]
fn extrusion_chosen(world: &mut BddWorld) {
    step_op(world, "mb.find_lists", "extrusion_chosen");
}

#[when("I choose Hole in the Value list")]
#[when("the user chooses Hole in the Value list")]
fn choose_hole(world: &mut BddWorld) {
    step_op(world, "mb.find_lists", "choose_hole");
}

#[then("the Value field shows Hole and Add to list is enabled")]
#[then("the Value field shows Hole and adds to list is enabled")]
fn hole_pending(world: &mut BddWorld) {
    step_check(world, "mb.find_lists", "hole_pending");
}

#[then("the listed Extrusion and Fillet criteria remain unchanged")]
fn two_unchanged(world: &mut BddWorld) {
    step_check(world, "mb.find_lists", "two_unchanged");
}

#[then("the controls show Type, equals, Fillet and Or")]
fn fillet_and_or(world: &mut BddWorld) {
    step_check(world, "mb.find_lists", "fillet_and_or");
}

#[then("the controls show Type, equals, Extrusion and And")]
fn extrusion_and_and(world: &mut BddWorld) {
    step_check(world, "mb.find_lists", "extrusion_and_and");
}

#[then("Add to list is disabled")]
#[then("adds to list is disabled")]
fn add_disabled(world: &mut BddWorld) {
    step_check(world, "mb.find_lists", "add_disabled");
}

#[given("the MCAD Software Find dialog contains feature search criteria")]
fn with_criteria(world: &mut BddWorld) {
    step_op(world, "mb.find_lists", "with_criteria");
}

#[when("I choose Save Search")]
#[when("the user chooses Save Search")]
fn choose_save(world: &mut BddWorld) {
    step_op(world, "mb.find_lists", "choose_save");
}

#[then("a prompt shows an empty search-name field")]
fn save_prompt(world: &mut BddWorld) {
    step_check(world, "mb.find_lists", "save_prompt");
}

#[then("OK is disabled and Cancel is available")]
#[then("OK is disabled and cancels is available")]
fn ok_muted(world: &mut BddWorld) {
    step_check(world, "mb.find_lists", "ok_muted");
}

#[then("the Find dialog remains open with its criteria unchanged")]
#[then("the Find dialog remains open with its original criteria unchanged")]
fn criteria_kept(world: &mut BddWorld) {
    step_check(world, "mb.find_lists", "criteria_kept");
}

#[given("at least one saved search is available")]
fn one_saved(world: &mut BddWorld) {
    step_op(world, "mb.find_lists", "one_saved");
}

#[when("I choose Open Search")]
#[when("the user chooses Open Search")]
fn choose_open_search(world: &mut BddWorld) {
    step_op(world, "mb.find_lists", "choose_open_search");
}

#[then("a picker shows a saved-search list and Open, Cancel and Delete actions")]
#[then("a picker shows a saved-search list and opens, Cancel and Delete actions")]
fn picker(world: &mut BddWorld) {
    step_check(world, "mb.find_lists", "picker");
}
