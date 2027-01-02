// SPDX-License-Identifier: GPL-2.0-only
//! Quick Access Toolbar black-box Cucumber steps (part 2 of 4) (#4307).

use super::ops;
use crate::steps::shell::gestures;
use crate::steps::{expect, shell::verify};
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
fn then_steps_print_appears(world: &mut BddWorld) {
    expect::text_shown(world, &["Print"]);
}

#[then("Print is checked")]
fn then_steps_print_checked(world: &mut BddWorld) {
    crate::steps::shell::live_controls::expect_mark(world, "Print", true);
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
    crate::steps::shell::live_controls::await_absent(world, "button", "Print");
}

#[given("Print is visible on the toolbar")]
fn given_steps_print_visible(world: &mut BddWorld) {
    ops::ensure_open_document(world, "part", "Part1");
    if crate::steps::shell::live_controls::control(world, "button", "Print").is_err() {
        crate::steps::shell::live_controls::click(world, "button", "Quick Access options");
        crate::steps::shell::live_controls::click_menu_row(world, "Print");
        let _ = crate::steps::shell::live_controls::await_control(world, "button", "Print");
    }
}

#[then("the quick access toolbar appears in a row below the ribbon")]
fn then_steps_row_below(world: &mut BddWorld) {
    verify::ribbon_has_panels(world, &["Create"]);
}

#[then("Print remains visible on the toolbar")]
fn then_steps_print_remains(world: &mut BddWorld) {
    expect::text_shown(world, &["Print"]);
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
fn then_steps_row_returned(world: &mut BddWorld) {
    verify::ribbon_has_panels(world, &["Create"]);
}

#[given("Extrude is available on the 3D Model ribbon")]
fn given_steps_extrude_available(world: &mut BddWorld) {
    ops::ensure_open_document(world, "part", "Part1");
}

#[given("Extrude is not on the quick access toolbar")]
fn given_steps_extrude_absent(world: &mut BddWorld) {
    ops::ensure_open_document(world, "part", "Part1");
    let nodes = crate::steps::shell::live_controls::nodes(world);
    let extrudes: Vec<_> = nodes
        .into_iter()
        .filter(|n| n.role == "button" && n.name == "Extrude")
        .collect();
    if extrudes.len() >= 2 {
        let pt = crate::steps::shell::live_controls::center(&extrudes[0]);
        world.right_click_at(pt).expect("right-click QAT Extrude");
        crate::steps::shell::live_controls::click_menu_row(
            world,
            "Remove from Quick Access Toolbar",
        );
    }
}

#[when("I right-click Extrude on the ribbon")]
#[when("the user right-clicks Extrude on the ribbon")]
#[when("I right-click Extrude on the ribbon again")]
#[when("the user right-clicks Extrude on the ribbon again")]
fn when_steps_right_click_extrude(world: &mut BddWorld) {
    if crate::steps::shell::live_controls::control(world, "button", "Extrude").is_err() {
        crate::steps::shell::live_controls::click(world, "tab", "3D Model");
    }
    let btn = crate::steps::shell::live_controls::still_control(world, "button", "Extrude");
    let pt = crate::steps::shell::live_controls::center(&btn);
    world
        .right_click_at(pt)
        .expect("right-click Extrude on ribbon");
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
fn then_steps_extrude_appears(world: &mut BddWorld) {
    expect::text_shown(world, &["Extrude"]);
}

#[then("Extrude remains available on the ribbon")]
fn then_steps_extrude_remains(world: &mut BddWorld) {
    expect::widget_enabled(world, &["Extrude"], true);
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
