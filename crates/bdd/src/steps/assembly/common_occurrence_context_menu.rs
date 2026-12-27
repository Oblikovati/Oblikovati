// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for `features/assembly/common-occurrence-context-menu` (#4302).

use crate::{
    steps::assembly::helpers::{
        assert_widget_absent, click_widget_live, ensure_assembly_document, find_occ,
        part_menu_tells, refresh_assembly_state, right_click_widget_live, target_name,
        wait_for_widget,
    },
    world::BddWorld,
};
use cucumber::{given, then, when};

fn click_occurrence_menu_command(world: &mut BddWorld, command: &str) {
    click_widget_live(world, command);
    assert_widget_absent(world, "Open File Location");
    refresh_assembly_state(world);
}

fn assert_occ_command_state(world: &BddWorld, command: &str, expected: bool) {
    if part_menu_tells(world, command, expected) {
        return;
    }
    wait_for_widget(world, command);
    let name = target_name(world);
    let occ = find_occ(world, &name);
    let actual = match command {
        "Visibility" => occ.visible,
        "Grounded" => occ.grounded,
        "Enabled" => occ.enabled,
        "Suppress" => occ.suppressed,
        other => panic!("unexpected occurrence menu command {other:?}"),
    };
    assert_eq!(
        actual, expected,
        "expected {command:?} on {name:?} to be {expected}, got {actual}"
    );
}

#[given(regex = r#"^the visible occurrence `([^`]+)` is the browser target$"#)]
fn visible_occurrence_is_browser_target(world: &mut BddWorld, name: String) {
    ensure_assembly_document(world);
    let occ = find_occ(world, &name);
    assert!(
        occ.visible && !occ.suppressed,
        "expected target occurrence {name:?} to be visible and unsuppressed"
    );
    world.assembly.selected_occurrence = Some(name);
}

#[given(regex = r"^that occurrence has (Visibility|Grounded|Enabled) enabled$")]
fn target_occurrence_has_command_enabled(world: &mut BddWorld, command: String) {
    let name = target_name(world);
    let occ = find_occ(world, &name);
    let active = match command.as_str() {
        "Visibility" => occ.visible,
        "Grounded" => occ.grounded,
        "Enabled" => occ.enabled,
        other => panic!("unexpected occurrence command {other:?}"),
    };
    assert!(
        active,
        "expected target occurrence {name:?} to start with {command:?} enabled"
    );
}

#[when("the user opens the occurrence browser entry's secondary-button menu")]
fn open_occurrence_secondary_menu(world: &mut BddWorld) {
    ensure_assembly_document(world);
    let name = target_name(world);
    right_click_widget_live(world, &name);
    wait_for_widget(world, "Visibility");
}

#[then(regex = r"^(Visibility|Grounded|Enabled) is checked in the menu$")]
fn command_is_checked_in_menu(world: &mut BddWorld, command: String) {
    assert_occ_command_state(world, &command, true);
}

#[when(regex = r"^the user chooses (Visibility|Grounded|Enabled)$")]
fn user_chooses_occurrence_command(world: &mut BddWorld, command: String) {
    // The browser of a part has a menu with the same command.
    if crate::steps::shell::active_document_type(world).as_deref() == Some("part") {
        crate::steps::shell::live_controls::click_menu_row(world, &command);
        return;
    }
    click_occurrence_menu_command(world, &command);
}

#[then("the menu closes and the occurrence remains listed in the browser")]
fn menu_closes_and_occurrence_remains_listed(world: &mut BddWorld) {
    assert_widget_absent(world, "Open File Location");
    let name = target_name(world);
    find_occ(world, &name);
    wait_for_widget(world, &name);
}

#[when("the user opens the occurrence context menu again")]
fn reopen_occurrence_context_menu(world: &mut BddWorld) {
    let name = target_name(world);
    right_click_widget_live(world, &name);
    wait_for_widget(world, "Visibility");
}

#[then(regex = r"^(Grounded|Enabled) is unchecked$")]
fn occurrence_command_is_unchecked(world: &mut BddWorld, command: String) {
    assert_occ_command_state(world, &command, false);
}

#[when(regex = r"^the user chooses (Visibility|Grounded|Enabled) and opens the menu again$")]
fn choose_command_and_reopen_menu(world: &mut BddWorld, command: String) {
    let name = target_name(world);
    if world.find_widget(&command).is_err() {
        right_click_widget_live(world, &name);
        wait_for_widget(world, &command);
    }
    click_occurrence_menu_command(world, &command);
    right_click_widget_live(world, &name);
    wait_for_widget(world, &command);
}

#[then(regex = r"^(Visibility|Enabled) is checked$")]
fn occurrence_command_is_checked(world: &mut BddWorld, command: String) {
    assert_occ_command_state(world, &command, true);
}
