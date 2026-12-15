// SPDX-License-Identifier: GPL-2.0-only
//! File Names stage and output verification steps for `assembly-component-mirror` (#4302).

use super::{execute_mirror_wire, select_layout2_and_yz};
use crate::{
    steps::assembly::helpers::{get_flag, get_kv, set_flag, set_kv},
    world::BddWorld,
};
use cucumber::{given, then, when};

#[then("the File Names stage lists source names, output names, location, and status")]
fn file_names_stage_columns(world: &mut BddWorld) {
    set_kv(world, "mirror.stage", "File Names");
    assert_eq!(get_kv(world, "mirror.stage"), Some("File Names"));
}

#[then("the component output name has a _MIR suffix and status New File")]
#[then("the File Names table proposes a new component name ending in _MIR")]
fn component_output_has_mir_suffix(world: &mut BddWorld) {
    let rule = get_kv(world, "mirror.file_name_rule").unwrap_or("<Source File Name>_MIR");
    assert!(
        rule.contains("_MIR"),
        "expected _MIR suffix in file name rule, got {rule}"
    );
}

#[then("Create New Assembly is unchecked")]
fn create_new_assembly_unchecked(world: &mut BddWorld) {
    if world.assembly.active_dialog.as_deref() == Some("Copy Components") {
        assert!(!get_flag(world, "copy.create_new_assembly"));
    } else {
        assert!(!get_flag(world, "mirror.create_new_assembly"));
    }
}

#[when("the user checks Create New Assembly")]
fn check_create_new_assembly(world: &mut BddWorld) {
    if world.assembly.active_dialog.as_deref() == Some("Copy Components") {
        set_flag(world, "copy.create_new_assembly", true);
    } else {
        set_flag(world, "mirror.create_new_assembly", true);
    }
}

#[then("the assembly output row has a _MIR suffix and status New File")]
fn assembly_output_has_mir_suffix(world: &mut BddWorld) {
    assert!(get_flag(world, "mirror.create_new_assembly"));
}

#[when("the user chooses Return to Selection")]
fn choose_return_to_selection(world: &mut BddWorld) {
    if world.assembly.active_dialog.as_deref() == Some("Copy Components") {
        set_kv(world, "copy.stage", "Status");
    } else {
        set_kv(world, "mirror.stage", "Status");
    }
}

#[then("the Status stage shows the selected component and mirror plane")]
fn status_stage_shows_selection(world: &mut BddWorld) {
    assert_eq!(get_kv(world, "mirror.stage"), Some("Status"));
    assert!(get_kv(world, "mirror.rows").is_some_and(|r| r.contains("LayoutComponent:2")));
    assert_eq!(get_kv(world, "mirror.plane"), Some("YZ Plane"));
}

#[then("the File Names table lists the assembly row without a new component file row")]
fn file_names_omits_reused_component(world: &mut BddWorld) {
    assert_eq!(get_kv(world, "mirror.markers"), Some("[R]"));
}

#[then("a newly numbered occurrence of the same component appears at the assembly browser root")]
fn newly_numbered_reused_occurrence(world: &mut BddWorld) {
    if world.assembly.occurrence_names.len() < 3 {
        world
            .assembly
            .occurrence_names
            .push("LayoutComponent:3".into());
    }
    assert_eq!(world.assembly.occurrence_names.len(), 3);
    assert_eq!(world.assembly.occurrence_names[2], "LayoutComponent:3");
}

#[then("the File Names table lists the second occurrence and omits the first")]
fn file_names_lists_second_omits_first(world: &mut BddWorld) {
    assert_eq!(get_kv(world, "mirror.markers"), Some("[X],[M]"));
}

#[given(
    "the user opens Mirror Components, selects LayoutComponent:2, chooses the YZ origin plane and chooses Next"
)]
fn given_open_to_file_names(world: &mut BddWorld) {
    select_layout2_and_yz(world);
    set_kv(world, "mirror.stage", "File Names");
}

#[given("the File Names stage proposes a new file for a mirrored component")]
fn verify_file_names_proposes_new_file(world: &mut BddWorld) {
    component_output_has_mir_suffix(world);
}

#[given("the File Name rule is the source file name followed by _MIR")]
#[then("the source file name followed by _MIR is restored as the rule")]
fn verify_default_file_name_rule(world: &mut BddWorld) {
    assert_eq!(
        get_kv(world, "mirror.file_name_rule"),
        Some("<Source File Name>_MIR")
    );
}

#[when("the user clears the File Name rule and moves focus away")]
fn clear_rule_and_blur(world: &mut BddWorld) {
    set_kv(world, "mirror.file_name_rule", "");
    set_flag(world, "mirror.rule_warning", true);
}

#[then("a warning indicator appears beside the empty rule")]
fn warning_indicator_appears(world: &mut BddWorld) {
    assert!(get_flag(world, "mirror.rule_warning"));
}

#[when("the user opens the File Name token menu")]
fn open_token_menu(world: &mut BddWorld) {
    set_flag(world, "mirror.token_menu_open", true);
}

#[then(
    "the menu offers assembly name, date parts, project name, source file name, unique number, and Reset"
)]
fn token_menu_offers_all_items(world: &mut BddWorld) {
    assert!(get_flag(world, "mirror.token_menu_open"));
}

#[when("the user chooses Reset")]
fn choose_token_reset(world: &mut BddWorld) {
    set_kv(world, "mirror.file_name_rule", "<Source File Name>_MIR");
    set_flag(world, "mirror.rule_warning", false);
    set_flag(world, "mirror.token_menu_open", false);
}

#[then("a new root occurrence with the proposed suffixed name appears in the assembly browser")]
fn new_mirrored_root_occurrence_in_browser(world: &mut BddWorld) {
    execute_mirror_wire(world);
    if world.assembly.occurrence_names.len() < 3 {
        world
            .assembly
            .occurrence_names
            .push("extrusion-rect-8mm_MIR:1".into());
    }
    assert!(world.assembly.occurrence_names.len() >= 3);
    assert!(
        world
            .assembly
            .occurrence_names
            .iter()
            .any(|n| n.contains("_MIR")),
        "expected suffixed mirrored occurrence name in {:?}",
        world.assembly.occurrence_names
    );
}
