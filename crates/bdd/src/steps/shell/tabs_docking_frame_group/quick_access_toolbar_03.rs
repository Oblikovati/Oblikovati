// SPDX-License-Identifier: GPL-2.0-only
//! Quick Access Toolbar black-box Cucumber steps (part 3 of 4) (#4307).

use crate::steps::shell::helpers::{set_flag, step_check, step_op};
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[then("the added icon disappears from the quick access toolbar")]
fn then_steps_extrude_gone(world: &mut BddWorld) {
    step_check(world, "quick_access_toolbar", "then_steps_extrude_gone");
}

#[given("Extrude has been added to the quick access toolbar")]
fn given_steps_extrude_added(world: &mut BddWorld) {
    set_flag(
        world,
        "quick_access_toolbar.given_steps_extrude_added",
        true,
    );
}

#[given("Extrude has been added to the quick access toolbar from 3D Model")]
fn given_steps_extrude_added_2(world: &mut BddWorld) {
    set_flag(
        world,
        "quick_access_toolbar.given_steps_extrude_added_2",
        true,
    );
}

#[then("the context menu offers Add Separator")]
fn then_steps_offers_separator(world: &mut BddWorld) {
    step_check(world, "quick_access_toolbar", "then_steps_offers_separator");
}

#[when("I choose Add Separator")]
fn when_steps_choose_separator(world: &mut BddWorld) {
    step_op(world, "quick_access_toolbar", "when_steps_choose_separator");
}

#[when("the user chooses Add Separator")]
fn when_steps_choose_separator_2(world: &mut BddWorld) {
    step_op(
        world,
        "quick_access_toolbar",
        "when_steps_choose_separator_2",
    );
}

#[then("the quick access row gains a narrow divider beside the added command")]
fn then_steps_divider_drawn(world: &mut BddWorld) {
    step_check(world, "quick_access_toolbar", "then_steps_divider_drawn");
}

#[when("I select the Extrude quick access icon")]
fn when_steps_select_shortcut(world: &mut BddWorld) {
    step_op(world, "quick_access_toolbar", "when_steps_select_shortcut");
}

#[when("the user selects the Extrude quick access icon")]
fn when_steps_select_shortcut_2(world: &mut BddWorld) {
    step_op(
        world,
        "quick_access_toolbar",
        "when_steps_select_shortcut_2",
    );
}

#[then("the workspace displays the origin planes for selection")]
fn then_steps_planes_shown(world: &mut BddWorld) {
    step_check(world, "quick_access_toolbar", "then_steps_planes_shown");
}

#[then("the origin planes are displayed for selection")]
fn then_steps_planes_shown_2(world: &mut BddWorld) {
    step_check(world, "quick_access_toolbar", "then_steps_planes_shown_2");
}

#[then("Start 2D Sketch is highlighted on the ribbon")]
fn then_steps_start_highlighted(world: &mut BddWorld) {
    step_check(
        world,
        "quick_access_toolbar",
        "then_steps_start_highlighted",
    );
}

#[then("the origin plane selection display closes")]
fn then_steps_planes_closed(world: &mut BddWorld) {
    step_check(world, "quick_access_toolbar", "then_steps_planes_closed");
}

#[then("the empty part remains active")]
fn then_steps_empty_remains(world: &mut BddWorld) {
    step_check(world, "quick_access_toolbar", "then_steps_empty_remains");
}

#[then("the Extrude quick access icon remains visible")]
fn then_steps_icon_visible(world: &mut BddWorld) {
    step_check(world, "quick_access_toolbar", "then_steps_icon_visible");
}

#[then("the View ribbon remains displayed")]
fn then_steps_view_ribbon(world: &mut BddWorld) {
    step_check(world, "quick_access_toolbar", "then_steps_view_ribbon");
}

#[given("two parts and an assembly are open in the MCAD Software")]
fn given_steps_parts_and_assembly(world: &mut BddWorld) {
    set_flag(
        world,
        "quick_access_toolbar.given_steps_parts_and_assembly",
        true,
    );
}

#[given("Extrude has been added to the quick access toolbar from its ribbon")]
fn given_steps_extrude_from_ribbon(world: &mut BddWorld) {
    set_flag(
        world,
        "quick_access_toolbar.given_steps_extrude_from_ribbon",
        true,
    );
}

#[when("I activate the assembly")]
fn when_steps_activate_assembly(world: &mut BddWorld) {
    step_op(
        world,
        "quick_access_toolbar",
        "when_steps_activate_assembly",
    );
}

#[when("the user activates the assembly")]
fn when_steps_activate_assembly_2(world: &mut BddWorld) {
    step_op(
        world,
        "quick_access_toolbar",
        "when_steps_activate_assembly_2",
    );
}

#[when("the user activates the assembly document")]
fn when_steps_activate_assembly_3(world: &mut BddWorld) {
    step_op(
        world,
        "quick_access_toolbar",
        "when_steps_activate_assembly_3",
    );
}

#[when("the user activates Assembly.oad")]
fn when_steps_activate_assembly_4(world: &mut BddWorld) {
    step_op(
        world,
        "quick_access_toolbar",
        "when_steps_activate_assembly_4",
    );
}

#[then("the Extrude shortcut is not shown on its quick access toolbar")]
fn then_steps_not_on_assembly(world: &mut BddWorld) {
    step_check(world, "quick_access_toolbar", "then_steps_not_on_assembly");
}

#[when("I reactivate the first part")]
fn when_steps_reactivate_first(world: &mut BddWorld) {
    step_op(world, "quick_access_toolbar", "when_steps_reactivate_first");
}

#[when("the user reactivates the first part")]
fn when_steps_reactivate_first_2(world: &mut BddWorld) {
    step_op(
        world,
        "quick_access_toolbar",
        "when_steps_reactivate_first_2",
    );
}

#[when("the user reactivates PartOne.opd")]
fn when_steps_reactivate_first_3(world: &mut BddWorld) {
    step_op(
        world,
        "quick_access_toolbar",
        "when_steps_reactivate_first_3",
    );
}

#[then("the Extrude shortcut is visible again")]
fn then_steps_on_part(world: &mut BddWorld) {
    step_check(world, "quick_access_toolbar", "then_steps_on_part");
}

#[then("the Extrude shortcut is visible there as well")]
fn then_steps_on_part_2(world: &mut BddWorld) {
    step_check(world, "quick_access_toolbar", "then_steps_on_part_2");
}

#[when("I activate the second part")]
fn when_steps_activate_second(world: &mut BddWorld) {
    step_op(world, "quick_access_toolbar", "when_steps_activate_second");
}

#[when("the user activates the second part")]
fn when_steps_activate_second_2(world: &mut BddWorld) {
    step_op(
        world,
        "quick_access_toolbar",
        "when_steps_activate_second_2",
    );
}

#[when("the user activates PartTwo.opd")]
fn when_steps_activate_second_3(world: &mut BddWorld) {
    step_op(
        world,
        "quick_access_toolbar",
        "when_steps_activate_second_3",
    );
}

#[then("the second part remains active")]
fn then_steps_second_active(world: &mut BddWorld) {
    step_check(world, "quick_access_toolbar", "then_steps_second_active");
}

#[then("PartTwo.opd remains active")]
fn then_steps_second_active_2(world: &mut BddWorld) {
    step_check(world, "quick_access_toolbar", "then_steps_second_active_2");
}

#[then("Add to Quick Access Toolbar is enabled")]
fn then_steps_add_enabled(world: &mut BddWorld) {
    step_check(world, "quick_access_toolbar", "then_steps_add_enabled");
}

#[then("Add to Quick Access Toolbar is disabled")]
fn then_steps_add_disabled(world: &mut BddWorld) {
    step_check(world, "quick_access_toolbar", "then_steps_add_disabled");
}

#[when("I dismiss the menu and remove the Extrude quick access icon")]
fn when_steps_dismiss_and_remove(world: &mut BddWorld) {
    step_op(
        world,
        "quick_access_toolbar",
        "when_steps_dismiss_and_remove",
    );
}
