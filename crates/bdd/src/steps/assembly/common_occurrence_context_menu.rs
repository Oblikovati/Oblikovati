// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for `features/assembly/common-occurrence-context-menu` (#4302).

use crate::{
    steps::assembly::helpers::{
        assert_widget_absent, ensure_assembly_document, find_occ, record_wire,
        refresh_assembly_state, right_click_widget_live, target_name, wait_for_widget,
    },
    world::BddWorld,
};
use cucumber::{given, then, when};
use oblikovati_api::wire::{
    GroundOccurrenceArgs, OccurrenceInfo, SetOccurrenceStateArgs, SetVisibleOccurrenceArgs,
    SuppressOccurrenceArgs,
};

fn toggle_visible_wire(world: &mut BddWorld, occ: &OccurrenceInfo) {
    record_wire(world, "assembly.setVisible");
    world
        .client()
        .expect("wire client")
        .assembly()
        .set_visible(&SetVisibleOccurrenceArgs {
            id: occ.id,
            visible: !occ.visible,
        })
        .expect("assembly.setVisible should succeed");
}

fn toggle_grounded_wire(world: &mut BddWorld, occ: &OccurrenceInfo) {
    record_wire(world, "assembly.ground");
    world
        .client()
        .expect("wire client")
        .assembly()
        .ground(&GroundOccurrenceArgs {
            id: occ.id,
            grounded: !occ.grounded,
        })
        .expect("assembly.ground should succeed");
}

fn toggle_enabled_wire(world: &mut BddWorld, occ: &OccurrenceInfo) {
    record_wire(world, "assembly.setOccurrenceState");
    world
        .client()
        .expect("wire client")
        .assembly()
        .set_occurrence_state(&SetOccurrenceStateArgs {
            id: occ.id,
            enabled: Some(Box::new(!occ.enabled)),
            ..Default::default()
        })
        .expect("assembly.setOccurrenceState should succeed");
}

fn toggle_suppressed_wire(world: &mut BddWorld, occ: &OccurrenceInfo) {
    record_wire(world, "assembly.suppress");
    world
        .client()
        .expect("wire client")
        .assembly()
        .suppress(&SuppressOccurrenceArgs {
            id: occ.id,
            suppressed: !occ.suppressed,
        })
        .expect("assembly.suppress should succeed");
}

fn toggle_occurrence_command(world: &mut BddWorld, command: &str) {
    let name = target_name(world);
    let occ = find_occ(world, &name);
    match command {
        "Visibility" => toggle_visible_wire(world, &occ),
        "Grounded" => toggle_grounded_wire(world, &occ),
        "Enabled" => toggle_enabled_wire(world, &occ),
        "Suppress" => toggle_suppressed_wire(world, &occ),
        other => panic!("unexpected occurrence menu command {other:?}"),
    }
    refresh_assembly_state(world);
}

fn assert_occ_command_state(world: &BddWorld, command: &str, expected: bool) {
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

#[when(regex = r"^the user chooses (Grounded|Enabled)$")]
fn user_chooses_occurrence_command(world: &mut BddWorld, command: String) {
    toggle_occurrence_command(world, &command);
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
    toggle_occurrence_command(world, &command);
    let name = target_name(world);
    right_click_widget_live(world, &name);
    wait_for_widget(world, &command);
}

#[then("Enabled is checked")]
fn enabled_is_checked(world: &mut BddWorld) {
    assert_occ_command_state(world, "Enabled", true);
}
