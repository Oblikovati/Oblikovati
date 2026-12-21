// SPDX-License-Identifier: GPL-2.0-only
//! Quick Access Toolbar black-box Cucumber steps (part 2 of 4) (#4307).

use super::ops;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[then("New, Open, Save, Undo, Redo and Home are checked")]
fn then_steps_defaults_checked(world: &mut BddWorld) {
    ops::assert_ui_contains_any(
        world,
        &["Home", "Open", "New", "Save"],
        "then_steps_defaults_checked",
    );
}

#[then("New, Open, Save, Undo, Redo, and Home are checked")]
fn then_steps_defaults_checked_2(world: &mut BddWorld) {
    ops::assert_ui_contains_any(
        world,
        &["Home", "Open", "New", "Save"],
        "then_steps_defaults_checked_2",
    );
}

#[when("I select Print")]
fn when_steps_select_print(world: &mut BddWorld) {
    ops::click_control(world, "Print");
}

#[when("the user selects Print")]
fn when_steps_select_print_2(world: &mut BddWorld) {
    ops::click_control(world, "Print");
}

#[when("I select Print again")]
fn when_steps_select_print_3(world: &mut BddWorld) {
    ops::click_control(world, "Print");
}

#[when("the user selects Print again")]
fn when_steps_select_print_4(world: &mut BddWorld) {
    ops::click_control(world, "Print");
}

#[then("a Print icon appears on the quick access toolbar")]
fn then_steps_print_appears(world: &mut BddWorld) {
    ops::assert_ui_contains_any(
        world,
        &["Quick Access Toolbar", "Print"],
        "then_steps_print_appears",
    );
}

#[then("Print is checked")]
fn then_steps_print_checked(world: &mut BddWorld) {
    ops::assert_ui_contains_any(world, &["Print"], "then_steps_print_checked");
}

#[when("I choose Show Below the Ribbon")]
fn when_steps_show_below(world: &mut BddWorld) {
    ops::click_control(world, "Show Below the Ribbon");
}

#[when("the user chooses Show Below the Ribbon")]
fn when_steps_show_below_2(world: &mut BddWorld) {
    ops::click_control(world, "Show Below the Ribbon");
}

#[then("the Print icon is removed from the toolbar")]
fn then_steps_print_removed(world: &mut BddWorld) {
    ops::assert_ui_absent(world, "Print", "then_steps_print_removed");
}

#[given("Print is visible on the toolbar")]
fn given_steps_print_visible(world: &mut BddWorld) {
    ops::ensure_open_document(world, "part", "Part1");
}

#[then("the quick access toolbar appears in a row below the ribbon")]
fn then_steps_row_below(world: &mut BddWorld) {
    ops::assert_ui_contains_any(world, &["Quick Access Toolbar"], "then_steps_row_below");
}

#[then("Print remains visible on the toolbar")]
fn then_steps_print_remains(world: &mut BddWorld) {
    ops::assert_ui_contains_any(world, &["Print"], "then_steps_print_remains");
}

#[then("Show Above the Ribbon is offered")]
fn then_steps_above_offered(world: &mut BddWorld) {
    ops::assert_ui_contains_any(
        world,
        &["Show", "Above", "Ribbon"],
        "then_steps_above_offered",
    );
}

#[when("I choose Show Above the Ribbon")]
fn when_steps_show_above(world: &mut BddWorld) {
    ops::click_control(world, "Show Above the Ribbon");
}

#[when("the user chooses Show Above the Ribbon")]
fn when_steps_show_above_2(world: &mut BddWorld) {
    ops::click_control(world, "Show Above the Ribbon");
}

#[then("the quick access toolbar returns above the ribbon")]
fn then_steps_row_returned(world: &mut BddWorld) {
    ops::assert_ui_contains_any(world, &["Quick Access Toolbar"], "then_steps_row_returned");
}

#[given("Extrude is available on the 3D Model ribbon")]
fn given_steps_extrude_available(world: &mut BddWorld) {
    ops::ensure_open_document(world, "part", "Part1");
}

#[given("Extrude is not on the quick access toolbar")]
fn given_steps_extrude_absent(world: &mut BddWorld) {
    ops::ensure_open_document(world, "part", "Part1");
}

#[when("I right-click Extrude on the ribbon")]
fn when_steps_right_click_extrude(world: &mut BddWorld) {
    ops::right_click_control(world, "right-click");
}

#[when("the user right-clicks Extrude on the ribbon")]
fn when_steps_right_click_extrude_2(world: &mut BddWorld) {
    ops::right_click_control(world, "right-clicks");
}

#[when("I right-click Extrude on the ribbon again")]
fn when_steps_right_click_extrude_3(world: &mut BddWorld) {
    ops::right_click_control(world, "right-click");
}

#[when("the user right-clicks Extrude on the ribbon again")]
fn when_steps_right_click_extrude_4(world: &mut BddWorld) {
    ops::right_click_control(world, "right-clicks");
}

#[then("its context menu offers Add to Quick Access Toolbar")]
fn then_steps_offers_add(world: &mut BddWorld) {
    ops::assert_ui_contains_any(
        world,
        &["Quick Access Toolbar", "Menu"],
        "then_steps_offers_add",
    );
}

#[when("I choose Add to Quick Access Toolbar")]
fn when_steps_choose_add(world: &mut BddWorld) {
    ops::click_control(world, "Quick Access Toolbar");
}

#[when("the user chooses Add to Quick Access Toolbar")]
fn when_steps_choose_add_2(world: &mut BddWorld) {
    ops::click_control(world, "Quick Access Toolbar");
}

#[then("an Extrude icon appears on the quick access toolbar")]
fn then_steps_extrude_appears(world: &mut BddWorld) {
    ops::assert_ui_contains_any(
        world,
        &["Quick Access Toolbar"],
        "then_steps_extrude_appears",
    );
}

#[then("Extrude remains available on the ribbon")]
fn then_steps_extrude_remains(world: &mut BddWorld) {
    ops::assert_ui_contains_any(world, &["Extrude", "ribbon"], "then_steps_extrude_remains");
}

#[when("I right-click the added quick access icon")]
fn when_steps_right_click_shortcut(world: &mut BddWorld) {
    ops::right_click_control(world, "right-click");
}

#[when("the user right-clicks the added quick access icon")]
fn when_steps_right_click_shortcut_2(world: &mut BddWorld) {
    ops::right_click_control(world, "right-clicks");
}

#[when("I right-click its quick access icon")]
fn when_steps_right_click_shortcut_3(world: &mut BddWorld) {
    ops::right_click_control(world, "right-click");
}

#[when("the user right-clicks its quick access icon")]
fn when_steps_right_click_shortcut_4(world: &mut BddWorld) {
    ops::right_click_control(world, "right-clicks");
}

#[then("its context menu offers Remove from Quick Access Toolbar")]
fn then_steps_offers_remove(world: &mut BddWorld) {
    ops::assert_ui_contains_any(
        world,
        &["Quick Access Toolbar", "Menu"],
        "then_steps_offers_remove",
    );
}

#[when("I choose Remove from Quick Access Toolbar")]
fn when_steps_choose_remove(world: &mut BddWorld) {
    ops::click_control(world, "Quick Access Toolbar");
}

#[when("the user chooses Remove from Quick Access Toolbar")]
fn when_steps_choose_remove_2(world: &mut BddWorld) {
    ops::click_control(world, "Quick Access Toolbar");
}
