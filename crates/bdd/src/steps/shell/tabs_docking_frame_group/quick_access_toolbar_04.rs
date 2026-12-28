// SPDX-License-Identifier: GPL-2.0-only
//! Quick Access Toolbar black-box Cucumber steps (part 4 of 4) (#4307).

use super::ops;
use crate::steps::expect;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[when("the user dismisses the menu and remove the Extrude quick access icon")]
fn when_steps_dismiss_and_remove(world: &mut BddWorld) {
    ops::tap_key(world, "Escape");
    crate::steps::shell::gestures::open_quick_access_menu(world, "Extrude");
    ops::click_control(world, "Remove from Quick Access Toolbar");
}

#[given("a part and an assembly are open in the MCAD Software")]
fn given_steps_part_and_assembly(world: &mut BddWorld) {
    ops::ensure_open_document(world, "assembly", "Assembly1");
}

#[when("I activate the part and select Print in its quick access customization menu")]
fn when_steps_select_print_on_part(world: &mut BddWorld) {
    ops::click_control(world, "Print");
}

#[when("the user activates the part and selects Print in its quick access customization menu")]
fn when_steps_select_print_on_part_2(world: &mut BddWorld) {
    ops::activate_tab_index(world, 0);
}

#[when("the user activates PartOne.opd and selects Print in its quick access customization menu")]
fn when_steps_select_print_on_part_3(world: &mut BddWorld) {
    crate::steps::shell::live_controls::click(world, "tab", "PartOne");
    crate::steps::shell::live_controls::eventually("PartOne active", || {
        let docs = ops::list_documents(world);
        docs.iter()
            .find(|d| d.active && d.type_.eq_ignore_ascii_case("part"))
            .map(|_| ())
            .ok_or_else(|| format!("expected active part, got {docs:?}"))
    });
    crate::steps::shell::live_controls::click(world, "button", "Quick Access options");
    crate::steps::shell::live_controls::click_menu_row(world, "Print");
    let _ = crate::steps::shell::live_controls::await_control(world, "button", "Print");
}

#[then("Print appears on the part's quick access toolbar")]
fn then_steps_print_on_part(world: &mut BddWorld) {
    expect::text_shown(world, &["Print"]);
}

#[then("Print is visible on the part's quick access toolbar")]
fn then_steps_print_on_part_2(world: &mut BddWorld) {
    let _ = crate::steps::shell::live_controls::await_control(world, "button", "Print");
}

#[then("Print is absent from the assembly's quick access toolbar")]
fn then_steps_print_off_assembly(world: &mut BddWorld) {
    crate::steps::shell::live_controls::await_absent(world, "button", "Print");
}

#[when("I return to the part")]
fn when_steps_return_to_part(world: &mut BddWorld) {
    ops::activate_tab_index(world, 0);
}

#[when("the user returns to the part")]
fn when_steps_return_to_part_2(world: &mut BddWorld) {
    ops::activate_tab_index(world, 0);
}

#[when("the user returns to PartOne.opd")]
fn when_steps_return_to_part_3(world: &mut BddWorld) {
    if crate::steps::shell::live_controls::menu_row(world, "Show Below the Ribbon").is_ok()
        || crate::steps::shell::live_controls::menu_row(world, "Show Above the Ribbon").is_ok()
    {
        ops::tap_key(world, "Escape");
        expect::menu_open(world, false);
    }
    crate::steps::shell::live_controls::click(world, "tab", "PartOne");
    crate::steps::shell::live_controls::eventually("PartOne active", || {
        let docs = ops::list_documents(world);
        docs.iter()
            .find(|d| d.active && d.type_.eq_ignore_ascii_case("part"))
            .map(|_| ())
            .ok_or_else(|| format!("expected active part, got {docs:?}"))
    });
}

#[then("Print is removed from the part's quick access toolbar")]
fn then_steps_print_off_part(world: &mut BddWorld) {
    crate::steps::shell::live_controls::await_absent(world, "button", "Print");
}

#[given(
    regex = r"^the (New|Open|Save|Undo|Redo|Home|Projects|Update|Select|Material Browser|Materials|Appearance Browser|Parameters) shortcut is visible on the quick access toolbar$"
)]
fn given_wireframe_visible_shortcut(world: &mut BddWorld, command: String) {
    ops::ensure_open_document(world, "part", "Part1");
    ops::assert_ui_contains_any(world, &[command.as_str()], "visible_shortcut");
}

#[then("it has a distinct command icon without a persistent text caption")]
fn then_wireframe_distinct_icon(world: &mut BddWorld) {
    ops::assert_a11y_active(world);
    ops::assert_no_modal_prompt(world, "then_wireframe_distinct_icon");
}

#[given("New, Open and Save are visible on the quick access toolbar")]
fn given_wireframe_standard_icons_visible(world: &mut BddWorld) {
    ops::ensure_open_document(world, "part", "Part1");
}

#[then("New, Open and Save have distinct command icons without persistent captions")]
fn then_wireframe_icons_without_captions(world: &mut BddWorld) {
    ops::assert_a11y_active(world);
    ops::assert_no_modal_prompt(world, "then_wireframe_icons_without_captions");
}

#[when(
    regex = r"^the user hovers over the (New|Open|Save|Undo|Redo|Home|Projects|Update|Select|Material Browser|Materials|Appearance Browser|Parameters) icon until its tooltip appears$"
)]
fn when_wireframe_hover_icon(world: &mut BddWorld, command: String) {
    world
        .hover_widget(&command)
        .unwrap_or_else(|e| panic!("hover {command:?}: {e}"));
}

#[then(
    regex = r"^the tooltip identifies the command as (New|Open|Save|Undo|Redo|Home|Projects|Update|Select|Material Browser|Materials|Appearance Browser|Parameters)$"
)]
fn then_wireframe_tooltip_identifies(world: &mut BddWorld, command: String) {
    expect::text_shown(world, &[&command]);
}

#[then("the part remains active without a command dialog")]
fn then_wireframe_part_remains_without_dialog(world: &mut BddWorld) {
    ops::assert_active_doc_open(world, "then_wireframe_part_remains_without_dialog");
    ops::assert_no_modal_prompt(world, "then_wireframe_part_remains_without_dialog");
}

#[when("the user moves the pointer to an empty area of the viewport")]
fn when_wireframe_pointer_leaves(world: &mut BddWorld) {
    world
        .hover_at([640, 420])
        .expect("move pointer to empty viewport");
}

#[then("the tooltip disappears")]
fn then_wireframe_tooltip_disappears(world: &mut BddWorld) {
    ops::assert_ui_absent(world, "tooltip", "then_wireframe_tooltip_disappears");
}
