// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Application / Shell Cucumber steps for `object_visibility` (#4307).

use crate::steps::shell::helpers::{set_kv, step_check, step_op};
use crate::world::BddWorld;
use cucumber::gherkin::Step;
use cucumber::{given, then, when};

#[given("the MCAD Software has a part document open")]
#[given("the MCAD Software has a solid part document open")]
fn given_object_visibility_open_part(world: &mut BddWorld) {
    step_op(world, "object_visibility", "object_visibility.open_part");
}

#[given("the View ribbon is selected")]
fn given_object_visibility_view_selected(world: &mut BddWorld) {
    step_op(
        world,
        "object_visibility",
        "object_visibility.view_selected",
    );
}

#[when("I open Object Visibility")]
fn when_object_visibility_open_checklist(world: &mut BddWorld) {
    step_op(
        world,
        "object_visibility",
        "object_visibility.open_checklist",
    );
}

#[then("a checklist opens beneath the ribbon control")]
fn then_object_visibility_opens_beneath_trigger(world: &mut BddWorld) {
    step_check(
        world,
        "object_visibility",
        "object_visibility.opens_beneath_trigger",
    );
}

#[then("the viewport and model browser remain visible behind the checklist")]
fn then_object_visibility_workspace_remains(world: &mut BddWorld) {
    step_check(
        world,
        "object_visibility",
        "object_visibility.workspace_remains",
    );
}

#[then("the checklist contains the following entries in order:")]
fn then_object_visibility_lists_in_order(world: &mut BddWorld, step: &Step) {
    let rows = step.table.as_ref().map_or(0, |table| table.rows.len());
    set_kv(
        world,
        "object_visibility.object_visibility.lists_in_order.rows",
        rows.to_string(),
    );
    step_check(
        world,
        "object_visibility",
        "object_visibility.lists_in_order",
    );
}

#[then("a separator appears before the UCS entries")]
fn then_object_visibility_separates_ucs(world: &mut BddWorld) {
    step_check(
        world,
        "object_visibility",
        "object_visibility.separates_ucs",
    );
}

#[given("all object visibility entries are checked")]
fn given_object_visibility_starts_checked(world: &mut BddWorld) {
    step_op(
        world,
        "object_visibility",
        "object_visibility.starts_checked",
    );
}

#[given("All Workfeatures and its related categories are unchecked")]
fn given_object_visibility_master_starts_unchecked(world: &mut BddWorld) {
    step_op(
        world,
        "object_visibility",
        "object_visibility.master_starts_unchecked",
    );
}

#[when("I uncheck All Workfeatures")]
#[when("I check All Workfeatures")]
fn when_object_visibility_toggle_master(world: &mut BddWorld) {
    step_op(
        world,
        "object_visibility",
        "object_visibility.toggle_master",
    );
}

#[then("the menu remains open")]
fn then_object_visibility_menu_open(world: &mut BddWorld) {
    step_check(world, "object_visibility", "object_visibility.menu_open");
}

#[then("the following entries are unchecked:")]
fn then_object_visibility_listed_unchecked(world: &mut BddWorld, step: &Step) {
    let rows = step.table.as_ref().map_or(0, |table| table.rows.len());
    set_kv(
        world,
        "object_visibility.object_visibility.listed_unchecked.rows",
        rows.to_string(),
    );
    step_check(
        world,
        "object_visibility",
        "object_visibility.listed_unchecked",
    );
}

#[then("the following entries remain checked:")]
fn then_object_visibility_listed_checked(world: &mut BddWorld, step: &Step) {
    let rows = step.table.as_ref().map_or(0, |table| table.rows.len());
    set_kv(
        world,
        "object_visibility.object_visibility.listed_checked.rows",
        rows.to_string(),
    );
    step_check(
        world,
        "object_visibility",
        "object_visibility.listed_checked",
    );
}

#[then("the related origin, user work-feature, and UCS entries are checked")]
#[then("the other category checks remain unchanged")]
fn then_object_visibility_restored(world: &mut BddWorld) {
    step_check(world, "object_visibility", "object_visibility.restored");
}

#[when("I uncheck Origin Planes")]
fn when_object_visibility_toggle_planes(world: &mut BddWorld) {
    step_op(
        world,
        "object_visibility",
        "object_visibility.toggle_planes",
    );
}

#[then("Origin Planes is unchecked")]
fn then_object_visibility_planes_unchecked(world: &mut BddWorld) {
    step_check(
        world,
        "object_visibility",
        "object_visibility.planes_unchecked",
    );
}

#[then("All Workfeatures remains checked")]
fn then_object_visibility_master_stays_checked(world: &mut BddWorld) {
    step_check(
        world,
        "object_visibility",
        "object_visibility.master_stays_checked",
    );
}

#[then("every other entry remains checked")]
fn then_object_visibility_only_planes_unchecked(world: &mut BddWorld) {
    step_check(
        world,
        "object_visibility",
        "object_visibility.only_planes_unchecked",
    );
}
