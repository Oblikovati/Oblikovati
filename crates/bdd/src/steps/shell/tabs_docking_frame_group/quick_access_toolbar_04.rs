// SPDX-License-Identifier: GPL-2.0-only
//! Quick Access Toolbar black-box Cucumber steps (part 4 of 4) (#4307).

use crate::steps::shell::helpers::{set_flag, set_kv, step_check, step_op};
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[when("the user dismisses the menu and remove the Extrude quick access icon")]
fn when_steps_dismiss_and_remove(world: &mut BddWorld) {
    step_op(
        world,
        "quick_access_toolbar",
        "when_steps_dismiss_and_remove",
    );
}

#[given("a part and an assembly are open in the MCAD Software")]
fn given_steps_part_and_assembly(world: &mut BddWorld) {
    set_flag(
        world,
        "quick_access_toolbar.given_steps_part_and_assembly",
        true,
    );
}

#[when("I activate the part and select Print in its quick access customization menu")]
fn when_steps_select_print_on_part(world: &mut BddWorld) {
    step_op(
        world,
        "quick_access_toolbar",
        "when_steps_select_print_on_part",
    );
}

#[when("the user activates the part and selects Print in its quick access customization menu")]
fn when_steps_select_print_on_part_2(world: &mut BddWorld) {
    step_op(
        world,
        "quick_access_toolbar",
        "when_steps_select_print_on_part_2",
    );
}

#[when("the user activates PartOne.opd and selects Print in its quick access customization menu")]
fn when_steps_select_print_on_part_3(world: &mut BddWorld) {
    step_op(
        world,
        "quick_access_toolbar",
        "when_steps_select_print_on_part_3",
    );
}

#[then("Print appears on the part's quick access toolbar")]
fn then_steps_print_on_part(world: &mut BddWorld) {
    step_check(world, "quick_access_toolbar", "then_steps_print_on_part");
}

#[then("Print is visible on the part's quick access toolbar")]
fn then_steps_print_on_part_2(world: &mut BddWorld) {
    step_check(world, "quick_access_toolbar", "then_steps_print_on_part_2");
}

#[then("Print is absent from the assembly's quick access toolbar")]
fn then_steps_print_off_assembly(world: &mut BddWorld) {
    step_check(
        world,
        "quick_access_toolbar",
        "then_steps_print_off_assembly",
    );
}

#[when("I return to the part")]
fn when_steps_return_to_part(world: &mut BddWorld) {
    step_op(world, "quick_access_toolbar", "when_steps_return_to_part");
}

#[when("the user returns to the part")]
fn when_steps_return_to_part_2(world: &mut BddWorld) {
    step_op(world, "quick_access_toolbar", "when_steps_return_to_part_2");
}

#[when("the user returns to PartOne.opd")]
fn when_steps_return_to_part_3(world: &mut BddWorld) {
    step_op(world, "quick_access_toolbar", "when_steps_return_to_part_3");
}

#[then("Print is removed from the part's quick access toolbar")]
fn then_steps_print_off_part(world: &mut BddWorld) {
    step_check(world, "quick_access_toolbar", "then_steps_print_off_part");
}

#[given(
    regex = r"^the (New|Open|Save|Undo|Redo|Home|Projects|Update|Select|Material Browser|Materials|Appearance Browser|Parameters) shortcut is visible on the quick access toolbar$"
)]
fn given_wireframe_visible_shortcut(world: &mut BddWorld, command: String) {
    set_kv(
        world,
        "quick_access_toolbar.given_wireframe_visible_shortcut",
        command,
    );
}

#[then("it has a distinct command icon without a persistent text caption")]
fn then_wireframe_distinct_icon(world: &mut BddWorld) {
    step_check(
        world,
        "quick_access_toolbar",
        "then_wireframe_distinct_icon",
    );
}

#[given("New, Open and Save are visible on the quick access toolbar")]
fn given_wireframe_standard_icons_visible(world: &mut BddWorld) {
    set_flag(
        world,
        "quick_access_toolbar.given_wireframe_standard_icons_visible",
        true,
    );
}

#[then("New, Open and Save have distinct command icons without persistent captions")]
fn then_wireframe_icons_without_captions(world: &mut BddWorld) {
    step_check(
        world,
        "quick_access_toolbar",
        "then_wireframe_icons_without_captions",
    );
}

#[when(
    regex = r"^the user hovers over the (New|Open|Save|Undo|Redo|Home|Projects|Update|Select|Material Browser|Materials|Appearance Browser|Parameters) icon until its tooltip appears$"
)]
fn when_wireframe_hover_icon(world: &mut BddWorld, command: String) {
    set_kv(
        world,
        "quick_access_toolbar.when_wireframe_hover_icon",
        command,
    );
    step_op(world, "quick_access_toolbar", "when_wireframe_hover_icon");
}

#[then(
    regex = r"^the tooltip identifies the command as (New|Open|Save|Undo|Redo|Home|Projects|Update|Select|Material Browser|Materials|Appearance Browser|Parameters)$"
)]
fn then_wireframe_tooltip_identifies(world: &mut BddWorld, command: String) {
    set_kv(
        world,
        "quick_access_toolbar.then_wireframe_tooltip_identifies",
        command,
    );
    step_check(
        world,
        "quick_access_toolbar",
        "then_wireframe_tooltip_identifies",
    );
}

#[then("the part remains active without a command dialog")]
fn then_wireframe_part_remains_without_dialog(world: &mut BddWorld) {
    step_check(
        world,
        "quick_access_toolbar",
        "then_wireframe_part_remains_without_dialog",
    );
}

#[when("the user moves the pointer to an empty area of the viewport")]
fn when_wireframe_pointer_leaves(world: &mut BddWorld) {
    step_op(
        world,
        "quick_access_toolbar",
        "when_wireframe_pointer_leaves",
    );
}

#[then("the tooltip disappears")]
fn then_wireframe_tooltip_disappears(world: &mut BddWorld) {
    step_check(
        world,
        "quick_access_toolbar",
        "then_wireframe_tooltip_disappears",
    );
}
