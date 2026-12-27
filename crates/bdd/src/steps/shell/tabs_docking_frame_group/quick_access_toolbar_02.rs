// SPDX-License-Identifier: GPL-2.0-only
//! Quick Access Toolbar black-box Cucumber steps (part 2 of 4) (#4307).

use super::ops;
use crate::steps::expect;
use crate::steps::shell::gestures;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[then("New, Open, Save, Undo, Redo and Home are checked")]
fn then_steps_defaults_checked(world: &mut BddWorld) {
    expect::widget_checked(
        world,
        &["New", "Open", "Save", "Undo", "Redo", "Home"],
        true,
    );
}

#[then("New, Open, Save, Undo, Redo, and Home are checked")]
fn then_steps_defaults_checked_2(world: &mut BddWorld) {
    expect::widget_checked(
        world,
        &["New", "Open", "Save", "Undo", "Redo", "Home"],
        true,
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
fn then_steps_print_appears(_world: &mut BddWorld) {
    expect::not_implemented("a Print icon appears on the quick access toolbar");
}

#[then("Print is checked")]
fn then_steps_print_checked(world: &mut BddWorld) {
    expect::widget_checked(world, &["Print"], true);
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
fn then_steps_row_below(_world: &mut BddWorld) {
    expect::not_implemented("the quick access toolbar appears in a row below the ribbon");
}

#[then("Print remains visible on the toolbar")]
fn then_steps_print_remains(_world: &mut BddWorld) {
    expect::not_implemented("Print remains visible on the toolbar");
}

#[then("Show Above the Ribbon is offered")]
fn then_steps_above_offered(world: &mut BddWorld) {
    expect::text_shown(world, &["Show Above the Ribbon"]);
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
fn then_steps_row_returned(_world: &mut BddWorld) {
    expect::not_implemented("the quick access toolbar returns above the ribbon");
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
    ops::right_click_control(world, "Extrude");
}

#[when("the user right-clicks Extrude on the ribbon")]
fn when_steps_right_click_extrude_2(world: &mut BddWorld) {
    ops::right_click_control(world, "Extrude");
}

#[when("I right-click Extrude on the ribbon again")]
fn when_steps_right_click_extrude_3(world: &mut BddWorld) {
    ops::right_click_control(world, "Extrude");
}

#[when("the user right-clicks Extrude on the ribbon again")]
fn when_steps_right_click_extrude_4(world: &mut BddWorld) {
    ops::right_click_control(world, "Extrude");
}

#[then("its context menu offers Add to Quick Access Toolbar")]
fn then_steps_offers_add(world: &mut BddWorld) {
    expect::text_shown(world, &["Add to Quick Access Toolbar"]);
}

#[when("I choose Add to Quick Access Toolbar")]
fn when_steps_choose_add(world: &mut BddWorld) {
    ops::click_control(world, "Add to Quick Access Toolbar");
}

#[when("the user chooses Add to Quick Access Toolbar")]
fn when_steps_choose_add_2(world: &mut BddWorld) {
    ops::click_control(world, "Add to Quick Access Toolbar");
}

#[then("an Extrude icon appears on the quick access toolbar")]
fn then_steps_extrude_appears(_world: &mut BddWorld) {
    expect::not_implemented("an Extrude icon appears on the quick access toolbar");
}

#[then("Extrude remains available on the ribbon")]
fn then_steps_extrude_remains(_world: &mut BddWorld) {
    expect::not_implemented("Extrude remains available on the ribbon");
}

#[when("I right-click the added quick access icon")]
fn when_steps_right_click_shortcut(world: &mut BddWorld) {
    gestures::open_quick_access_menu(world, "Extrude");
}

#[when("the user right-clicks the added quick access icon")]
fn when_steps_right_click_shortcut_2(world: &mut BddWorld) {
    gestures::open_quick_access_menu(world, "Extrude");
}

#[when("I right-click its quick access icon")]
fn when_steps_right_click_shortcut_3(world: &mut BddWorld) {
    gestures::open_quick_access_menu(world, "Extrude");
}

#[when("the user right-clicks its quick access icon")]
fn when_steps_right_click_shortcut_4(world: &mut BddWorld) {
    gestures::open_quick_access_menu(world, "Extrude");
}

#[then("its context menu offers Remove from Quick Access Toolbar")]
fn then_steps_offers_remove(world: &mut BddWorld) {
    expect::text_shown(world, &["Remove from Quick Access Toolbar"]);
}

#[when("I choose Remove from Quick Access Toolbar")]
fn when_steps_choose_remove(world: &mut BddWorld) {
    ops::click_control(world, "Remove from Quick Access Toolbar");
}

#[when("the user chooses Remove from Quick Access Toolbar")]
fn when_steps_choose_remove_2(world: &mut BddWorld) {
    ops::click_control(world, "Remove from Quick Access Toolbar");
}
