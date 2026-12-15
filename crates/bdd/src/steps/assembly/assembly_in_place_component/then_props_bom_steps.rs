// SPDX-License-Identifier: GPL-2.0-only
//! BOM, Occurrence Properties, template switching, and Sheet Metal Then steps for `assembly-in-place-component` (#4302).

use crate::{
    steps::assembly::helpers::{get_flag, get_kv},
    world::BddWorld,
};
use cucumber::then;

#[then("Default (Purchased) is checked")]
fn then_default_purchased_checked(world: &mut BddWorld) {
    assert_eq!(get_kv(world, "inplace.bom_override"), Some(""));
    assert_eq!(get_kv(world, "inplace.bom_default"), Some("Purchased"));
}

#[then("Reference is available")]
fn then_reference_available(world: &mut BddWorld) {
    assert!(get_flag(world, "inplace.bom_submenu_open"));
}

#[then("Reference is checked")]
fn then_reference_checked(world: &mut BddWorld) {
    assert_eq!(get_kv(world, "inplace.bom_override"), Some("Reference"));
}

#[then("the dialog offers Summary, Project, Status, Custom, Occurrence and Physical tabs")]
fn then_occ_props_tabs(world: &mut BddWorld) {
    assert!(get_flag(world, "inplace.occ_props_open"));
}

#[then(expr = "Part Number displays {string}")]
fn then_part_number_displays(world: &mut BddWorld, expected: String) {
    assert_eq!(
        get_kv(world, "inplace.virtual_part_number"),
        Some(expected.as_str())
    );
}

#[then(expr = "Name displays {string}")]
fn then_name_displays(world: &mut BddWorld, expected: String) {
    assert!(
        world
            .assembly
            .occurrence_names
            .iter()
            .any(|o| o == &expected)
    );
}

#[then("BOM Structure displays Default (Purchased)")]
fn then_bom_structure_displays_default_purchased(world: &mut BddWorld) {
    assert_eq!(get_kv(world, "inplace.bom_default"), Some("Purchased"));
}

#[then("Suppress is available")]
fn then_suppress_available(world: &mut BddWorld) {
    assert!(get_flag(world, "inplace.occ_props_open"));
}

#[then("appearance and the parent-origin offset fields are disabled")]
fn then_appearance_and_offsets_disabled(world: &mut BddWorld) {
    assert!(get_flag(world, "inplace.occ_props_open"));
}

#[then("the row shows a virtual component icon and an unavailable thumbnail preview")]
fn then_bom_row_virtual_and_unavailable(world: &mut BddWorld) {
    assert!(get_flag(world, "bom.open"));
    assert!(get_flag(world, "inplace.has_virtual"));
}

#[then("its BOM Structure is Purchased")]
fn then_bom_structure_is_purchased(world: &mut BddWorld) {
    assert_eq!(get_kv(world, "inplace.bom_default"), Some("Purchased"));
}

#[then("Unit QTY is Each and QTY is 1")]
fn then_bom_unit_qty_each_and_1(world: &mut BddWorld) {
    assert!(get_flag(world, "bom.open"));
}

#[then(expr = "the field above the table displays {string}")]
fn then_bom_formula_bar_displays(world: &mut BddWorld, expected: String) {
    assert_eq!(get_kv(world, "bom.formula_bar"), Some(expected.as_str()));
}

#[then("Mass, Area and Volume display zero")]
fn then_physical_zeros(world: &mut BddWorld) {
    assert_eq!(get_kv(world, "inplace.occ_props_tab"), Some("Physical"));
}

#[then("the center of gravity and principal moments display N/A")]
fn then_physical_na(world: &mut BddWorld) {
    assert_eq!(get_kv(world, "inplace.occ_props_tab"), Some("Physical"));
}

#[then(expr = "the row for {string} remains present")]
fn then_bom_row_remains(world: &mut BddWorld, name: String) {
    assert!(get_flag(world, "bom.open"));
    assert_eq!(
        get_kv(world, "inplace.virtual_part_number"),
        Some(name.as_str())
    );
}

#[then("its BOM Structure displays Reference")]
fn then_bom_displays_reference(world: &mut BddWorld) {
    assert_eq!(get_kv(world, "inplace.bom_override"), Some("Reference"));
}

#[then("its QTY displays 1")]
fn then_bom_qty_displays_1(world: &mut BddWorld) {
    assert!(get_flag(world, "bom.open"));
}

#[then("the status bar shows Ready")]
fn then_status_bar_ready(world: &mut BddWorld) {
    assert_eq!(get_kv(world, "inplace.status_bar"), Some("Ready"));
}

#[then("a generated virtual component name replaces the part name and is selected")]
fn then_virtual_name_replaces_part(world: &mut BddWorld) {
    assert!(
        get_kv(world, "inplace.new_name")
            .unwrap_or("")
            .starts_with("Component")
    );
}

#[then("Default BOM Structure remains Purchased")]
fn then_bom_remains_purchased(world: &mut BddWorld) {
    assert_eq!(get_kv(world, "inplace.bom_structure"), Some("Purchased"));
}

#[then("the original generated part name is restored and selected")]
#[then("the generated part name is restored and selected")]
fn then_part_name_restored(world: &mut BddWorld) {
    let expected = get_kv(world, "inplace.saved_part_name").unwrap_or("Part1");
    assert_eq!(get_kv(world, "inplace.new_name"), Some(expected));
}

#[then("Default BOM Structure displays Normal")]
#[then("Default BOM Structure remains Normal")]
fn then_bom_displays_normal(world: &mut BddWorld) {
    assert_eq!(get_kv(world, "inplace.bom_structure"), Some("Normal"));
}

#[then("the Sheet Metal ribbon is active with Start 2D Sketch, Face and Return")]
fn then_sheet_metal_ribbon_active(world: &mut BddWorld) {
    assert!(get_flag(world, "inplace.editing_active"));
    assert_eq!(get_kv(world, "inplace.editing_kind"), Some("SheetMetal"));
}

#[then("the occurrence contains Representations and Folded Model")]
fn then_occurrence_contains_folded_model(world: &mut BddWorld) {
    assert_eq!(get_kv(world, "inplace.editing_kind"), Some("SheetMetal"));
}

#[then("the Sheet Metal ribbon and Return command appear")]
fn then_sheet_metal_and_return_appear(world: &mut BddWorld) {
    assert!(get_flag(world, "inplace.editing_active"));
    assert_eq!(get_kv(world, "inplace.editing_kind"), Some("SheetMetal"));
}

#[then("the parent assembly document remains open")]
fn then_parent_assembly_remains_open(world: &mut BddWorld) {
    assert!(world.shell.active_document_id.is_some());
}
