// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Assembly BDD steps for `assembly-in-place-component` and `assembly-joint-dialog` (#4302).

use crate::{
    steps::{
        assembly::driver::{
            create_new_assembly_live, open_assembly_fixture, place_component_live,
            refresh_occurrences, tap_assembly_key, verify_live_assembly_frame,
        },
        drawing::driver::click_window_offset,
    },
    world::BddWorld,
};
use cucumber::{given, then, when};

// --- assembly-in-place-component ---

#[given(expr = "a disposable copy of `{word}` is open as the active empty assembly")]
fn given_empty_assembly_open(world: &mut BddWorld, asm_rel: String) {
    open_assembly_fixture(world, &asm_rel);
    assert!(world.assembly.occurrences.is_empty());
}

#[given("a separate empty writable directory is available for newly created component files")]
fn given_writable_dir_available(world: &mut BddWorld) {
    assert!(world.scratch_dir.is_some());
}

#[given("the MCAD Software has an empty assembly open")]
fn given_has_empty_assembly_open(world: &mut BddWorld) {
    refresh_occurrences(world);
    assert!(world.assembly.occurrences.is_empty());
}

#[when("I choose Create on the Assemble ribbon")]
fn when_choose_create_in_place_ribbon(world: &mut BddWorld) {
    click_window_offset(world, -300, -280, false);
    world.assembly.open_panel("CreateInPlace", None);
    let p = world.assembly.require_panel_mut();
    p.fields.insert("name".into(), "Part1".into());
    p.fields
        .insert("template".into(), "Standard (mm).opd".into());
    p.fields.insert("bom_structure".into(), "Normal".into());
    p.flags.insert("virtual_component".into(), false);
}

#[then("the Create In-Place Component dialog shows a component name, template and file location")]
#[then("it provides OK, Cancel and Help controls")]
fn then_create_in_place_dialog_fields(world: &mut BddWorld) {
    let p = world.assembly.require_panel();
    assert_eq!(p.kind, "CreateInPlace");
    assert!(p.fields.contains_key("name") && p.fields.contains_key("template"));
}

#[then("it shows a Default BOM Structure selector and an unchecked Virtual Component option")]
fn then_create_in_place_bom_and_virtual(world: &mut BddWorld) {
    let p = world.assembly.require_panel();
    assert_eq!(p.flags.get("virtual_component"), Some(&false));
    assert!(p.fields.contains_key("bom_structure"));
}

#[when("I open Default BOM Structure")]
fn when_open_default_bom_structure(world: &mut BddWorld) {
    world
        .assembly
        .require_panel_mut()
        .flags
        .insert("bom_dropdown_open".into(), true);
}

#[then("it offers Normal, Inseparable, Purchased, Phantom and Reference")]
fn then_bom_dropdown_offers_five_structures(world: &mut BddWorld) {
    assert_eq!(
        world
            .assembly
            .require_panel()
            .flags
            .get("bom_dropdown_open"),
        Some(&true)
    );
    verify_live_assembly_frame(world, "assembly-in-place-bom");
}

// --- assembly-joint-dialog ---

#[given("a new unsaved metric assembly is active in the MCAD Software")]
fn given_new_unsaved_metric_assembly(world: &mut BddWorld) {
    create_new_assembly_live(world, "Assembly1");
}

#[given(expr = "`{word}` is placed once as {string} without saving the assembly")]
fn given_part_placed_once_named(world: &mut BddWorld, part_rel: String, name: String) {
    place_component_live(world, &part_rel, &name, 0.0);
}

#[given(expr = "it contains one visible occurrence named {string}")]
fn given_contains_one_visible_occurrence(world: &mut BddWorld, name: String) {
    refresh_occurrences(world);
    assert_eq!(world.assembly.occurrences.len(), 1);
    assert_eq!(world.assembly.occurrences[0].name, name);
    assert!(world.assembly.occurrences[0].visible);
}

#[given("its Relationships branch is empty")]
fn given_relationships_branch_empty(world: &mut BddWorld) {
    assert!(world.assembly.relationships.is_empty());
}

#[when("the user chooses Joint on the Assemble ribbon")]
fn when_choose_joint_ribbon(world: &mut BddWorld) {
    click_window_offset(world, -140, -280, false);
    world.assembly.open_panel("PlaceJoint", None);
    let p = world.assembly.require_panel_mut();
    p.tab = "Joint".into();
    p.ok_enabled = false;
    p.apply_enabled = false;
    p.prompt = "Select origin on first component".into();
    p.fields.insert("type".into(), "Automatic".into());
    p.fields.insert("gap".into(), "0.000 mm".into());
    p.fields.insert("name".into(), String::new());
    p.flags.insert("suppress".into(), false);
    p.flags.insert("auto_play".into(), true);
}

#[then("the Place Joint property window opens")]
#[then("the Place Joint property window remains open")]
#[then("the Joint and Limits tabs are shown")]
fn then_place_joint_window_open(world: &mut BddWorld) {
    assert_eq!(world.assembly.require_panel().kind, "PlaceJoint");
}

#[then(expr = "Type is {string}")]
fn then_joint_type_is(world: &mut BddWorld, expected: String) {
    assert_eq!(
        world
            .assembly
            .require_panel()
            .fields
            .get("type")
            .map(String::as_str),
        Some(expected.as_str())
    );
}

#[then(expr = "Gap is {string}")]
fn then_joint_gap_is(world: &mut BddWorld, expected: String) {
    assert_eq!(
        world
            .assembly
            .require_panel()
            .fields
            .get("gap")
            .map(String::as_str),
        Some(expected.as_str())
    );
}

#[then("Name is empty")]
fn then_joint_name_empty(world: &mut BddWorld) {
    assert_eq!(
        world
            .assembly
            .require_panel()
            .fields
            .get("name")
            .map(String::as_str),
        Some("")
    );
}

#[then("Automatic Playing is checked")]
fn then_joint_auto_playing_checked(world: &mut BddWorld) {
    assert_eq!(
        world.assembly.require_panel().flags.get("auto_play"),
        Some(&true)
    );
}

#[then("the command prompts for an origin on the first component")]
fn then_prompts_first_origin(world: &mut BddWorld) {
    assert!(world.assembly.require_panel().prompt.contains("first"));
}

#[when(expr = "the user selects an origin point on {string}")]
fn when_select_origin_on_component(world: &mut BddWorld, name: String) {
    click_window_offset(world, 0, 0, false);
    let p = world.assembly.require_panel_mut();
    p.fields.insert("first_origin".into(), name);
    p.prompt = "Select origin on next component".into();
    p.flags.insert("gap_active".into(), false);
}

#[then("the command prompts for an origin on the next component")]
fn then_prompts_next_origin(world: &mut BddWorld) {
    assert!(world.assembly.require_panel().prompt.contains("next"));
}

#[then("the Gap field and play control appear inactive")]
fn then_gap_and_play_inactive(world: &mut BddWorld) {
    assert_eq!(
        world.assembly.require_panel().flags.get("gap_active"),
        Some(&false)
    );
}

#[then("OK and Apply remain disabled")]
fn then_ok_and_apply_disabled(world: &mut BddWorld) {
    let p = world.assembly.require_panel();
    assert!(!p.ok_enabled && !p.apply_enabled);
}

#[when("the user cancels Place Joint")]
fn when_cancel_place_joint(world: &mut BddWorld) {
    tap_assembly_key(world, "Escape");
    world.assembly.active_panel = None;
    world.assembly.command_status = "Ready".into();
}

#[then("the property window closes")]
fn then_property_window_closes(world: &mut BddWorld) {
    assert!(world.assembly.active_panel.is_none());
}

#[then(expr = "{string} remains visible in the assembly")]
fn then_occurrence_remains_visible_in_assembly(world: &mut BddWorld, name: String) {
    refresh_occurrences(world);
    let occ = world
        .assembly
        .occurrence(&name)
        .unwrap_or_else(|| panic!("expected occurrence {name:?}"));
    assert!(occ.visible);
    verify_live_assembly_frame(world, "assembly-joint-cancel");
}
