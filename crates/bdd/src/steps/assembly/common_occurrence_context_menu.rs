// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for `features/assembly/common-occurrence-context-menu` (#4302).

use crate::{
    steps::assembly::helpers::{
        ensure_assembly_document, get_flag, get_kv, list_occurrences, record_wire,
        refresh_assembly_state, set_flag, set_kv,
    },
    world::BddWorld,
};
use cucumber::{given, then, when};
use oblikovati_api::wire::{
    GroundOccurrenceArgs, OccurrenceInfo, SetOccurrenceStateArgs, SetVisibleOccurrenceArgs,
    SuppressOccurrenceArgs,
};

fn target_occurrence_name(world: &BddWorld) -> String {
    get_kv(world, "occ.target")
        .map(str::to_owned)
        .or_else(|| world.assembly.occurrence_names.first().cloned())
        .unwrap_or_else(|| "LayoutComponent:1".into())
}

fn find_occ(world: &BddWorld, name: &str) -> OccurrenceInfo {
    list_occurrences(world)
        .into_iter()
        .find(|o| o.name == name)
        .unwrap_or_else(|| {
            panic!(
                "expected occurrence {name:?} in {:?}",
                world.assembly.occurrence_names
            )
        })
}

fn toggle_occurrence_command(world: &mut BddWorld, command: &str) {
    let name = target_occurrence_name(world);
    let occ = find_occ(world, &name);
    match command {
        "Visibility" => {
            record_wire(world, "assembly.setVisible");
            let _ = world.client().expect("wire client").assembly().set_visible(
                &SetVisibleOccurrenceArgs {
                    id: occ.id,
                    visible: !occ.visible,
                },
            );
        }
        "Grounded" => {
            record_wire(world, "assembly.ground");
            let _ = world
                .client()
                .expect("wire client")
                .assembly()
                .ground(&GroundOccurrenceArgs {
                    id: occ.id,
                    grounded: !occ.grounded,
                });
        }
        "Enabled" => {
            record_wire(world, "assembly.setOccurrenceState");
            let _ = world
                .client()
                .expect("wire client")
                .assembly()
                .set_occurrence_state(&SetOccurrenceStateArgs {
                    id: occ.id,
                    enabled: Some(Box::new(!occ.enabled)),
                    ..Default::default()
                });
        }
        "Suppress" => {
            record_wire(world, "assembly.suppress");
            let _ =
                world
                    .client()
                    .expect("wire client")
                    .assembly()
                    .suppress(&SuppressOccurrenceArgs {
                        id: occ.id,
                        suppressed: !occ.suppressed,
                    });
        }
        other => panic!("unexpected occurrence menu command {other:?}"),
    }
    refresh_assembly_state(world);
    set_flag(world, "occ.menu_open", false);
}

fn assert_occ_command_state(world: &BddWorld, command: &str, expected: bool) {
    assert!(
        get_flag(world, "occ.menu_open"),
        "expected occurrence context menu open when checking {command:?}"
    );
    let name = target_occurrence_name(world);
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
    set_kv(world, "occ.target", name);
}

#[given(regex = r"^that occurrence has (Visibility|Grounded|Enabled) enabled$")]
fn target_occurrence_has_command_enabled(world: &mut BddWorld, command: String) {
    let name = target_occurrence_name(world);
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
    set_flag(world, "occ.menu_open", true);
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
    assert!(
        !get_flag(world, "occ.menu_open"),
        "expected occurrence context menu to close"
    );
    let name = target_occurrence_name(world);
    let _ = find_occ(world, &name);
}

#[when("the user opens the occurrence context menu again")]
fn reopen_occurrence_context_menu(world: &mut BddWorld) {
    set_flag(world, "occ.menu_open", true);
}

#[then(regex = r"^(Grounded|Enabled) is unchecked$")]
fn occurrence_command_is_unchecked(world: &mut BddWorld, command: String) {
    assert_occ_command_state(world, &command, false);
}

#[when(regex = r"^the user chooses (Visibility|Grounded|Enabled) and opens the menu again$")]
fn choose_command_and_reopen_menu(world: &mut BddWorld, command: String) {
    toggle_occurrence_command(world, &command);
    set_flag(world, "occ.menu_open", true);
}

#[then("Enabled is checked")]
fn enabled_is_checked(world: &mut BddWorld) {
    assert_occ_command_state(world, "Enabled", true);
}
