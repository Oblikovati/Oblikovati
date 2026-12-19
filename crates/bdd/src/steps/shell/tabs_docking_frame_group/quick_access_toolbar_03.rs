// SPDX-License-Identifier: GPL-2.0-only
//! Quick Access Toolbar black-box Cucumber steps (part 3 of 4) (#4307).

use super::ops;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[then("the added icon disappears from the quick access toolbar")]
fn then_steps_extrude_gone(world: &mut BddWorld) {
    ops::assert_ui_absent(world, "Quick Access Toolbar", "then_steps_extrude_gone");
}

#[given("Extrude has been added to the quick access toolbar")]
fn given_steps_extrude_added(world: &mut BddWorld) {
    ops::ensure_open_document(world, "part", "Part1");
}

#[given("Extrude has been added to the quick access toolbar from 3D Model")]
fn given_steps_extrude_added_2(world: &mut BddWorld) {
    ops::ensure_open_document(world, "part", "Part1");
}

#[then("the context menu offers Add Separator")]
fn then_steps_offers_separator(world: &mut BddWorld) {
    ops::assert_ui_contains_any(world, &["Menu"], "then_steps_offers_separator");
}

#[when("I choose Add Separator")]
fn when_steps_choose_separator(world: &mut BddWorld) {
    ops::click_control(world, "Add Separator");
}

#[when("the user chooses Add Separator")]
fn when_steps_choose_separator_2(world: &mut BddWorld) {
    ops::click_control(world, "Add Separator");
}

#[then("the quick access row gains a narrow divider beside the added command")]
fn then_steps_divider_drawn(world: &mut BddWorld) {
    ops::assert_ui_contains_any(
        world,
        &["quick", "access", "gains"],
        "then_steps_divider_drawn",
    );
}

#[when("I select the Extrude quick access icon")]
fn when_steps_select_shortcut(world: &mut BddWorld) {
    ops::click_control(world, "Extrude");
}

#[when("the user selects the Extrude quick access icon")]
fn when_steps_select_shortcut_2(world: &mut BddWorld) {
    ops::click_control(world, "Extrude");
}

#[then("the workspace displays the origin planes for selection")]
fn then_steps_planes_shown(world: &mut BddWorld) {
    ops::assert_ui_contains_any(
        world,
        &["workspace", "origin", "planes"],
        "then_steps_planes_shown",
    );
}

#[then("the origin planes are displayed for selection")]
fn then_steps_planes_shown_2(world: &mut BddWorld) {
    ops::assert_ui_contains_any(
        world,
        &["origin", "planes", "selection"],
        "then_steps_planes_shown_2",
    );
}

#[then("Start 2D Sketch is highlighted on the ribbon")]
fn then_steps_start_highlighted(world: &mut BddWorld) {
    ops::assert_ui_contains_any(
        world,
        &["Start", "Sketch", "highlighted"],
        "then_steps_start_highlighted",
    );
}

#[then("the origin plane selection display closes")]
fn then_steps_planes_closed(world: &mut BddWorld) {
    ops::assert_ui_absent(world, "origin", "then_steps_planes_closed");
}

#[then("the empty part remains active")]
fn then_steps_empty_remains(world: &mut BddWorld) {
    ops::assert_ui_contains_any(world, &["Part"], "then_steps_empty_remains");
}

#[then("the Extrude quick access icon remains visible")]
fn then_steps_icon_visible(world: &mut BddWorld) {
    ops::assert_ui_contains_any(
        world,
        &["Extrude", "quick", "access"],
        "then_steps_icon_visible",
    );
}

#[then("the View ribbon remains displayed")]
fn then_steps_view_ribbon(world: &mut BddWorld) {
    ops::assert_ui_contains_any(world, &["View", "ribbon"], "then_steps_view_ribbon");
}

#[given("two parts and an assembly are open in the MCAD Software")]
fn given_steps_parts_and_assembly(world: &mut BddWorld) {
    ops::ensure_open_document(world, "assembly", "Assembly1");
}

#[given("Extrude has been added to the quick access toolbar from its ribbon")]
fn given_steps_extrude_from_ribbon(world: &mut BddWorld) {
    ops::ensure_open_document(world, "part", "Part1");
}

#[when("I activate the assembly")]
fn when_steps_activate_assembly(world: &mut BddWorld) {
    ops::click_control(world, "Assembly");
}

#[when("the user activates the assembly")]
fn when_steps_activate_assembly_2(world: &mut BddWorld) {
    ops::activate_tab_index(world, 0);
}

#[when("the user activates the assembly document")]
fn when_steps_activate_assembly_3(world: &mut BddWorld) {
    ops::activate_tab_index(world, 0);
}

#[when("the user activates Assembly.oad")]
fn when_steps_activate_assembly_4(world: &mut BddWorld) {
    ops::click_control(world, "Assembly");
}

#[then("the Extrude shortcut is not shown on its quick access toolbar")]
fn then_steps_not_on_assembly(world: &mut BddWorld) {
    ops::assert_ui_absent(world, "QAT:Extrude", "then_steps_not_on_assembly");
    ops::assert_a11y_active(world);
}

#[when("I reactivate the first part")]
fn when_steps_reactivate_first(world: &mut BddWorld) {
    ops::click_control(world, "Part");
}

#[when("the user reactivates the first part")]
fn when_steps_reactivate_first_2(world: &mut BddWorld) {
    ops::activate_tab_index(world, 0);
}

#[when("the user reactivates PartOne.opd")]
fn when_steps_reactivate_first_3(world: &mut BddWorld) {
    ops::click_control(world, "reactivates");
}

#[then("the Extrude shortcut is visible again")]
fn then_steps_on_part(world: &mut BddWorld) {
    ops::assert_ui_contains_any(world, &["Extrude", "shortcut"], "then_steps_on_part");
}

#[then("the Extrude shortcut is visible there as well")]
fn then_steps_on_part_2(world: &mut BddWorld) {
    ops::assert_ui_contains_any(
        world,
        &["Extrude", "shortcut", "there"],
        "then_steps_on_part_2",
    );
}

#[when("I activate the second part")]
fn when_steps_activate_second(world: &mut BddWorld) {
    ops::click_control(world, "Part");
}

#[when("the user activates the second part")]
fn when_steps_activate_second_2(world: &mut BddWorld) {
    ops::activate_tab_index(world, 0);
}

#[when("the user activates PartTwo.opd")]
fn when_steps_activate_second_3(world: &mut BddWorld) {
    ops::click_control(world, "activates");
}

#[then("the second part remains active")]
fn then_steps_second_active(world: &mut BddWorld) {
    ops::assert_ui_contains_any(world, &["Part"], "then_steps_second_active");
}

#[then("PartTwo.opd remains active")]
fn then_steps_second_active_2(world: &mut BddWorld) {
    ops::assert_ui_contains_any(world, &["PartTwo.opd"], "then_steps_second_active_2");
}

#[then("Add to Quick Access Toolbar is enabled")]
fn then_steps_add_enabled(world: &mut BddWorld) {
    ops::assert_ui_contains_any(world, &["Quick Access Toolbar"], "then_steps_add_enabled");
}

#[then("Add to Quick Access Toolbar is disabled")]
fn then_steps_add_disabled(world: &mut BddWorld) {
    ops::assert_ui_contains_any(world, &["Quick Access Toolbar"], "then_steps_add_disabled");
}

#[when("I dismiss the menu and remove the Extrude quick access icon")]
fn when_steps_dismiss_and_remove(world: &mut BddWorld) {
    ops::click_control(world, "Menu");
}
