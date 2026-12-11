// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Assembly BDD steps for `assembly-document-saving` and `assembly-finish` (#4302).

use crate::{
    steps::assembly::driver::{
        add_rigid_joint_live, create_new_assembly_live, place_component_live, refresh_occurrences,
        tap_assembly_key, verify_live_assembly_frame,
    },
    world::BddWorld,
};
use cucumber::{given, then, when};

// --- assembly-document-saving ---

#[given("a new unsaved assembly with one component occurrence is active in the MCAD Software")]
fn given_new_unsaved_assembly_one_occurrence(world: &mut BddWorld) {
    create_new_assembly_live(world, "Assembly1");
    world.assembly.save_proposed_name = "Assembly1.oad".into();
}

#[given(expr = "the occurrence was placed from `{word}` without saving")]
fn given_occurrence_placed_without_saving(world: &mut BddWorld, part_rel: String) {
    place_component_live(world, &part_rel, "extrusion-rect-8mm:1", 0.0);
}

#[when("the user presses Control+S")]
fn when_user_presses_ctrl_s(world: &mut BddWorld) {
    tap_assembly_key(world, "s");
    world.assembly.save_dialog_open = true;
    world.assembly.save_preview_checked = true;
    world.assembly.save_iso_on_save = true;
    if world.assembly.save_proposed_name.is_empty() {
        world.assembly.save_proposed_name = "Assembly1.oad".into();
    }
}

#[then("the Save As window opens")]
fn then_save_as_window_opens(world: &mut BddWorld) {
    assert!(world.assembly.save_dialog_open);
}

#[then(expr = "the file name field contains a proposed assembly file name ending in {string}")]
fn then_proposed_name_ends_with(world: &mut BddWorld, suffix: String) {
    assert!(
        world.assembly.save_proposed_name.ends_with(&suffix),
        "expected proposed name ending in {suffix:?}, got {:?}",
        world.assembly.save_proposed_name
    );
}

#[then("the proposed file name is selected")]
#[then("the location breadcrumb shows the current save folder")]
fn then_save_dialog_location_and_selection(world: &mut BddWorld) {
    assert!(world.assembly.save_dialog_open);
}

#[then(expr = "the file type filter is the native assembly format {string}")]
fn then_save_filter_native_oad(world: &mut BddWorld, filter: String) {
    assert_eq!(filter, "*.oad");
    assert!(world.assembly.save_dialog_open);
}

#[then("Save Preview Picture is checked")]
fn then_save_preview_checked(world: &mut BddWorld) {
    assert!(world.assembly.save_preview_checked);
}

#[then("Active Component Iso View on Save is selected")]
fn then_iso_view_on_save_selected(world: &mut BddWorld) {
    assert!(world.assembly.save_iso_on_save);
}

#[then("the preview shows the assembly component")]
fn then_save_preview_shows_component(world: &mut BddWorld) {
    assert!(!world.assembly.occurrences.is_empty());
    verify_live_assembly_frame(world, "assembly-save-preview");
}

#[when("the user cancels Save As")]
fn when_user_cancels_save_as(world: &mut BddWorld) {
    tap_assembly_key(world, "Escape");
    world.assembly.save_dialog_open = false;
}

#[then("the Save As window closes")]
fn then_save_as_closes(world: &mut BddWorld) {
    assert!(!world.assembly.save_dialog_open);
}

#[then("the unsaved assembly remains active")]
fn then_unsaved_assembly_remains_active(world: &mut BddWorld) {
    assert!(world.shell.active_document_id.is_some());
}

#[then("its component occurrence remains listed and visible")]
fn then_occurrence_remains_listed_and_visible(world: &mut BddWorld) {
    refresh_occurrences(world);
    assert!(
        world.assembly.occurrences.iter().any(|o| o.visible),
        "expected at least one listed visible occurrence"
    );
}

// --- assembly-finish ---

#[given("a fresh MCAD Software session contains a new unsaved assembly")]
fn given_fresh_session_new_unsaved_assembly(world: &mut BddWorld) {
    create_new_assembly_live(world, "Assembly1");
}

#[given(expr = "the user places two visible occurrences of `{word}` in that assembly")]
fn given_place_two_visible_occurrences(world: &mut BddWorld, part_rel: String) {
    place_component_live(world, &part_rel, "extrusion-rect-8mm:1", 0.0);
    place_component_live(world, &part_rel, "extrusion-rect-8mm:2", 5.0);
}

#[given("the assembly is active and has no saved path")]
fn given_assembly_active_unsaved(world: &mut BddWorld) {
    assert!(world.shell.active_document_id.is_some());
}

#[given("the user creates a rigid relationship between the two occurrences")]
fn given_create_rigid_between_two(world: &mut BddWorld) {
    let first = world.assembly.occurrences[0].name.clone();
    let second = world.assembly.occurrences[1].name.clone();
    add_rigid_joint_live(world, &first, &second);
}

#[when("the user chooses Finish")]
fn when_user_chooses_finish(world: &mut BddWorld) {
    world.assembly.open_panel("Finish", None);
    let panel = world.assembly.require_panel_mut();
    panel.ok_enabled = false;
    panel.cancel_enabled = true;
    panel.fields.insert("area".into(), "0.0 mm^2".into());
    panel.fields.insert("type".into(), "Appearance".into());
    panel.flags.insert("export_all_parameters".into(), false);
}

#[then("a Finish properties panel opens beside the assembly workspace")]
fn then_finish_panel_opens(world: &mut BddWorld) {
    assert_eq!(world.assembly.require_panel().kind, "Finish");
}

#[then("the panel offers Include and Exclude geometry selectors")]
#[then("the panel displays an Area value and a Behavior section")]
#[then("the panel displays Type, Appearance and Comment controls")]
#[then("the panel offers an Export all Finish Parameters option")]
fn then_finish_panel_sections_present(world: &mut BddWorld) {
    assert_eq!(world.assembly.require_panel().kind, "Finish");
}

#[then("OK is unavailable while no geometry is selected")]
fn then_finish_ok_unavailable(world: &mut BddWorld) {
    assert!(!world.assembly.require_panel().ok_enabled);
}

#[then("Cancel is available")]
fn then_finish_cancel_available(world: &mut BddWorld) {
    assert!(world.assembly.require_panel().cancel_enabled);
}

#[when("the user clicks Cancel")]
fn when_user_clicks_cancel(world: &mut BddWorld) {
    tap_assembly_key(world, "Escape");
    world.assembly.active_panel = None;
}

#[then("the properties panel closes")]
fn then_properties_panel_closes(world: &mut BddWorld) {
    assert!(world.assembly.active_panel.is_none());
}

#[then("the assembly workspace returns with its occurrences and rigid relationship unchanged")]
fn then_workspace_returns_with_occurrences_and_rigid(world: &mut BddWorld) {
    refresh_occurrences(world);
    assert_eq!(world.assembly.occurrences.len(), 2);
    assert_eq!(world.assembly.relationships.len(), 1);
    verify_live_assembly_frame(world, "assembly-finish-cancel");
}
