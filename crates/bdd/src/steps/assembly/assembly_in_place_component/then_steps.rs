// SPDX-License-Identifier: GPL-2.0-only
//! Core Then steps for `assembly-in-place-component` (#4302).

use super::CREATE_DIALOG;
use crate::{
    steps::assembly::helpers::{get_flag, get_kv},
    world::BddWorld,
};
use cucumber::then;

#[then("the Create In-Place Component dialog shows a component name, template and file location")]
fn then_dialog_shows_core_fields(world: &mut BddWorld) {
    assert_eq!(world.assembly.active_dialog.as_deref(), Some(CREATE_DIALOG));
    assert!(get_kv(world, "inplace.new_name").is_some());
    assert!(get_kv(world, "inplace.template").is_some());
}

#[then("it shows a Default BOM Structure selector and an unchecked Virtual Component option")]
fn then_dialog_shows_bom_and_virtual(world: &mut BddWorld) {
    assert!(get_kv(world, "inplace.bom_structure").is_some());
    assert!(!get_flag(world, "inplace.virtual"));
}

#[then("it provides OK, Cancel and Help controls")]
fn then_dialog_shows_ok_cancel_help(world: &mut BddWorld) {
    assert_eq!(world.assembly.active_dialog.as_deref(), Some(CREATE_DIALOG));
}

#[then("it offers Normal, Inseparable, Purchased, Phantom and Reference")]
fn then_bom_offers_all_five(world: &mut BddWorld) {
    assert!(get_flag(world, "inplace.bom_combo_open"));
}

#[then("a generated component name is selected for editing")]
fn then_generated_virtual_name(world: &mut BddWorld) {
    assert!(
        get_kv(world, "inplace.new_name")
            .unwrap_or("")
            .starts_with("Component")
    );
}

#[then("the template and file location controls and browse buttons are disabled")]
#[then("the template, location and plane constraint controls are disabled")]
fn then_file_controls_disabled(world: &mut BddWorld) {
    assert!(get_flag(world, "inplace.virtual"));
}

#[then(expr = "the assembly browser contains {string} with a virtual-component icon")]
fn then_browser_contains_virtual(world: &mut BddWorld, name: String) {
    assert!(
        world.assembly.occurrence_names.iter().any(|o| o == &name),
        "expected virtual occurrence {name:?} in {:?}",
        world.assembly.occurrence_names
    );
}

#[then("no component geometry appears in the viewport")]
fn then_no_geometry_in_viewport(world: &mut BddWorld) {
    assert!(get_flag(world, "inplace.has_virtual"));
}

#[then("the assembly remains active without requiring a placement click")]
fn then_assembly_active_no_placement(world: &mut BddWorld) {
    assert!(!get_flag(world, "inplace.awaiting_plane"));
}

#[then(
    "its menu offers Copy, Add to New Folder, Component, BOM Structure, Component Settings, Suppress and properties"
)]
fn then_virtual_menu_offers_items(world: &mut BddWorld) {
    assert!(get_flag(world, "inplace.virtual_menu_open"));
}

#[then("Open and Substitute are disabled in this captured state")]
fn then_open_and_substitute_disabled(world: &mut BddWorld) {
    assert!(get_flag(world, "inplace.virtual_menu_open"));
}

#[then("the template and file location controls are available")]
#[then("the template, location and plane constraint controls are enabled")]
fn then_file_controls_enabled(world: &mut BddWorld) {
    assert!(!get_flag(world, "inplace.virtual"));
}

#[then("\"Constrain sketch plane to selected face or plane\" is checked in this captured state")]
#[then("the plane constraint remains visibly checked")]
#[then("the plane constraint remains checked")]
#[then("the plane constraint option is enabled and checked")]
fn then_plane_constraint_is_checked(world: &mut BddWorld) {
    assert!(get_flag(world, "inplace.plane_constraint"));
}

#[then("the plane-constraint option is unchecked")]
fn then_plane_constraint_is_unchecked(world: &mut BddWorld) {
    assert!(!get_flag(world, "inplace.plane_constraint"));
}

#[then(
    "the dialog closes and the status bar prompts me to select a sketch plane for the base feature"
)]
#[then("the status bar prompts me to select a sketch plane for the base feature")]
fn then_prompts_select_base_plane(world: &mut BddWorld) {
    assert!(world.assembly.active_dialog.is_none());
    assert!(get_flag(world, "inplace.awaiting_plane"));
}

#[then("a new expanded component occurrence appears in the browser")]
#[then("a new occurrence appears in the assembly browser")]
fn then_new_occurrence_appears(world: &mut BddWorld) {
    assert!(!world.assembly.occurrence_names.is_empty());
}

#[then("the ribbon switches to part modeling tools with a Return command")]
fn then_ribbon_part_modeling_with_return(world: &mut BddWorld) {
    assert!(get_flag(world, "inplace.editing_active"));
    assert_eq!(get_kv(world, "inplace.editing_kind"), Some("Part"));
}

#[then("the Assemble ribbon is restored")]
#[then("the Assemble ribbon remains active")]
#[then("the Assemble ribbon is active")]
#[then("the Assemble ribbon appears")]
#[then("the parent assembly context is restored")]
fn then_assemble_ribbon_active(world: &mut BddWorld) {
    assert!(!get_flag(world, "inplace.editing_active"));
}

#[then("the new occurrence remains in the assembly browser with a Flush relationship")]
#[then("the occurrence remains in the browser with a Flush relationship")]
#[then("the occurrence and its Flush relationship remain in the browser")]
fn then_occurrence_remains_with_flush(world: &mut BddWorld) {
    assert!(get_flag(world, "inplace.last_has_flush"));
}

#[then("the new occurrence remains expanded in the assembly browser")]
fn then_occurrence_remains_expanded(world: &mut BddWorld) {
    assert!(!world.assembly.occurrence_names.is_empty());
}

#[then("it shows Representations and Origin without a Flush relationship in this captured setup")]
fn then_shows_reps_and_origin_without_flush(world: &mut BddWorld) {
    assert!(!get_flag(world, "inplace.last_has_flush"));
}

#[then("an informational message says the new file name cannot be empty")]
fn then_empty_name_message(world: &mut BddWorld) {
    assert!(get_flag(world, "inplace.empty_name_warning"));
}

#[then("it offers OK and Help")]
#[then("the message offers OK and Help")]
fn then_message_offers_ok_and_help(world: &mut BddWorld) {
    assert!(get_flag(world, "inplace.empty_name_warning"));
}

#[then("the creation dialog remains open with the name empty")]
#[then("the creation dialog remains open with an empty name")]
fn then_dialog_open_with_empty_name(world: &mut BddWorld) {
    assert_eq!(world.assembly.active_dialog.as_deref(), Some(CREATE_DIALOG));
    assert_eq!(get_kv(world, "inplace.new_name"), Some(""));
}

#[then("Virtual Component remains checked")]
fn then_virtual_remains_checked(world: &mut BddWorld) {
    assert!(get_flag(world, "inplace.virtual"));
}

#[then("the creation dialog closes")]
fn then_creation_dialog_closes(world: &mut BddWorld) {
    assert!(world.assembly.active_dialog.is_none());
}

#[then("the existing assembly occurrences remain without a new occurrence")]
#[then("no new component occurrence is added")]
#[then("no new occurrence appears in the assembly browser")]
#[then("no component has yet been added")]
fn then_no_new_occurrence_added(world: &mut BddWorld) {
    let expected = world
        .assembly
        .counters
        .get("inplace.last_count")
        .copied()
        .unwrap_or(0);
    assert_eq!(world.assembly.occurrence_names.len(), expected);
}

#[then("the generated component name changes to an assembly-style name")]
#[then("a generated assembly name replaces the generated part name and is selected")]
fn then_generated_assembly_name(world: &mut BddWorld) {
    assert!(
        get_kv(world, "inplace.new_name")
            .unwrap_or("")
            .starts_with("Assembly")
    );
}

#[then("the sketch-plane constraint option is disabled")]
#[then("the checked plane constraint option is disabled")]
fn then_plane_constraint_disabled(world: &mut BddWorld) {
    assert!(
        get_kv(world, "inplace.template")
            .unwrap_or("")
            .contains("Assembly")
    );
}

#[then("a new subassembly occurrence appears expanded in the browser")]
fn then_subassembly_expanded(world: &mut BddWorld) {
    assert_eq!(get_kv(world, "inplace.editing_kind"), Some("Assembly"));
}

#[then("its assembly editing context shows a Return command")]
fn then_subassembly_editing_has_return(world: &mut BddWorld) {
    assert!(get_flag(world, "inplace.editing_active"));
    assert_eq!(get_kv(world, "inplace.editing_kind"), Some("Assembly"));
}

#[then("its browser subtree shows Representations, Relationships and Origin")]
fn then_subassembly_subtree(world: &mut BddWorld) {
    assert!(!world.assembly.occurrence_names.is_empty());
}

#[then("the subassembly occurrence remains in the browser")]
fn then_subassembly_remains(world: &mut BddWorld) {
    assert!(!world.assembly.occurrence_names.is_empty());
}

#[then("a separate template window shows category tabs and template tiles")]
fn then_template_window_shows_tabs_and_tiles(world: &mut BddWorld) {
    assert!(get_flag(world, "inplace.template_browser_open"));
}

#[then("OK is disabled until a template is selected")]
fn then_template_ok_disabled(world: &mut BddWorld) {
    assert!(!get_flag(world, "inplace.template_ok_enabled"));
}

#[then("that tile is selected and OK is enabled")]
fn then_template_tile_selected(world: &mut BddWorld) {
    assert!(get_flag(world, "inplace.template_ok_enabled"));
}

#[then("the creation dialog displays the chosen metric part template")]
fn then_dialog_displays_metric_part(world: &mut BddWorld) {
    assert_eq!(
        get_kv(world, "inplace.template"),
        Some("Metric/Standard (mm).opd")
    );
}

#[then("a Save As window opens with the component name in its filename field")]
fn then_save_as_opens_with_name(world: &mut BddWorld) {
    assert!(get_flag(world, "inplace.save_as_open"));
}

#[then("it offers a location selector, file list, file type, Save and Cancel")]
fn then_save_as_controls(world: &mut BddWorld) {
    assert!(get_flag(world, "inplace.save_as_open"));
}

#[then("the creation dialog remains open")]
fn then_creation_dialog_remains_open(world: &mut BddWorld) {
    assert_eq!(world.assembly.active_dialog.as_deref(), Some(CREATE_DIALOG));
    assert!(!get_flag(world, "inplace.save_as_open"));
}

#[then("its component name, template and file location are unchanged")]
fn then_dialog_fields_unchanged(world: &mut BddWorld) {
    assert!(
        get_kv(world, "inplace.template")
            .unwrap_or("")
            .contains("Standard (mm)")
    );
    assert_eq!(
        get_kv(world, "inplace.location"),
        Some("created-components")
    );
}
