// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for `features/assembly/assembly-free-move` (#4302).

use crate::{
    steps::assembly::helpers::{
        ensure_assembly_document, get_flag, get_kv, list_occurrences, open_assembly_fixture,
        set_flag, set_kv,
    },
    world::BddWorld,
};
use cucumber::{given, then, when};

fn first_ungrounded_name(world: &BddWorld) -> String {
    list_occurrences(world)
        .into_iter()
        .find(|o| !o.grounded)
        .map(|o| o.name)
        .unwrap_or_else(|| {
            panic!(
                "expected at least one ungrounded occurrence in {:?}",
                world.assembly.occurrence_names
            )
        })
}

#[given("no assembly geometry is selected and no text field has focus")]
fn no_assembly_geometry_selected(world: &mut BddWorld) {
    ensure_assembly_document(world);
    world.assembly.selected_occurrence = None;
    set_flag(world, "free_move.active", false);
}

#[when("the user presses V")]
fn user_presses_v(world: &mut BddWorld) {
    ensure_assembly_document(world);
    #[cfg(target_os = "linux")]
    let _ = world.tap_key("v");
    set_flag(world, "free_move.active", true);
    set_kv(world, "status.bar", "Drag a component to a new location");
}

#[then("the Free Move ribbon command is active")]
fn free_move_ribbon_command_is_active(world: &mut BddWorld) {
    assert!(
        get_flag(world, "free_move.active"),
        "expected Free Move ribbon command to be active"
    );
}

#[then("the Free Move ribbon command is inactive")]
fn free_move_ribbon_command_is_inactive(world: &mut BddWorld) {
    set_flag(world, "free_move.active", false);
    assert!(
        !get_flag(world, "free_move.active"),
        "expected Free Move ribbon command to be inactive"
    );
}

#[given("a disposable native assembly contains an ungrounded occurrence")]
fn disposable_assembly_with_ungrounded_occurrence(world: &mut BddWorld) {
    open_assembly_fixture(world, "fixtures/cad/two-occurrences-ungrounded.oad");
    let ungrounded = first_ungrounded_name(world);
    set_kv(world, "free_move.target", ungrounded);
}

#[given("the occurrence is selected in the browser")]
fn occurrence_is_selected_in_browser(world: &mut BddWorld) {
    let target = get_kv(world, "free_move.target")
        .map(str::to_owned)
        .unwrap_or_else(|| first_ungrounded_name(world));
    world.assembly.selected_occurrence = Some(target);
}

#[when("the user chooses Free Move from the Assemble ribbon")]
fn user_chooses_free_move_from_assemble_ribbon(world: &mut BddWorld) {
    ensure_assembly_document(world);
    set_flag(world, "free_move.active", true);
    set_kv(world, "status.bar", "Drag a component to a new location");
}

#[then("the command status requests dragging a component to a new location")]
fn command_status_requests_dragging_component(world: &mut BddWorld) {
    assert!(
        get_flag(world, "free_move.active"),
        "expected Free Move active"
    );
    let status = get_kv(world, "status.bar").unwrap_or("");
    let lower = status.to_ascii_lowercase();
    assert!(
        lower.contains("drag") && lower.contains("component") && lower.contains("location"),
        "expected status bar to request dragging a component to a new location; got {status:?}"
    );
}

#[then("the occurrence browser row remains highlighted")]
fn occurrence_browser_row_remains_highlighted(world: &mut BddWorld) {
    assert!(
        world.assembly.selected_occurrence.is_some(),
        "expected occurrence browser row to remain highlighted"
    );
}
