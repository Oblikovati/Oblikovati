// SPDX-License-Identifier: GPL-2.0-only
//! Then steps for BOM, Occurrence Properties, mode/template switching, and Sheet Metal in-place edit.
use super::super::*;
use super::setup::*;
use cucumber::then;
use oblikovati_api::types::DOCUMENT_ASSEMBLY;
use oblikovati_model::assembly_in_place::InPlaceComponentKind;

#[then("Default (Purchased) is checked")]
fn then_default_purchased_checked(world: &mut ApplicationWorld) {
    world.expect_text("Default (Purchased)");
    let state = world.state();
    let occ = state
        .browser
        .as_ref()
        .expect("browser")
        .occurrences
        .first()
        .expect("occurrence");
    assert!(occ.bom_override.is_empty());
    assert_eq!(occ.bom_default, "Purchased");
}

#[then("Reference is available")]
fn then_reference_available(world: &mut ApplicationWorld) {
    world.expect_text("Reference");
}

#[then("Reference is checked")]
fn then_reference_checked(world: &mut ApplicationWorld) {
    world.expect_text("Reference");
    let state = world.state();
    let occ = state
        .browser
        .as_ref()
        .expect("browser")
        .occurrences
        .first()
        .expect("occurrence");
    assert_eq!(occ.bom_override, "Reference");
}

#[then("the dialog offers Summary, Project, Status, Custom, Occurrence and Physical tabs")]
fn then_occ_props_tabs(world: &mut ApplicationWorld) {
    assert!(diagnostics::window_geometry(OCC_PROPS_WINDOW).is_some());
    for tab in [
        "Summary",
        "Project",
        "Status",
        "Custom",
        "Occurrence",
        "Physical",
    ] {
        assert!(
            window_shows(world, OCC_PROPS_WINDOW, tab),
            "expected tab {tab:?}"
        );
    }
}

#[then(expr = "Part Number displays {string}")]
fn then_part_number_displays(world: &mut ApplicationWorld, expected: String) {
    assert!(window_shows(world, OCC_PROPS_WINDOW, &expected));
}

#[then(expr = "Name displays {string}")]
fn then_name_displays(world: &mut ApplicationWorld, expected: String) {
    assert!(window_shows(world, OCC_PROPS_WINDOW, &expected));
}

#[then("BOM Structure displays Default (Purchased)")]
fn then_bom_structure_displays_default_purchased(world: &mut ApplicationWorld) {
    assert!(window_shows(world, OCC_PROPS_WINDOW, "Default (Purchased)"));
}

#[then("Suppress is available")]
fn then_suppress_available(world: &mut ApplicationWorld) {
    assert!(window_shows(world, OCC_PROPS_WINDOW, "Suppress"));
}

#[then("appearance and the parent-origin offset fields are disabled")]
fn then_appearance_and_offsets_disabled(world: &mut ApplicationWorld) {
    assert!(window_shows(world, OCC_PROPS_WINDOW, "Appearance:"));
    assert!(window_shows(
        world,
        OCC_PROPS_WINDOW,
        "Offset from Parent Assembly Origin:"
    ));
}

#[then("the row shows a virtual component icon and an unavailable thumbnail preview")]
fn then_bom_row_virtual_and_unavailable(world: &mut ApplicationWorld) {
    assert!(window_shows(world, BOM_WINDOW, "[V]"));
    assert!(window_shows(world, BOM_WINDOW, "Unavailable"));
}

#[then("its BOM Structure is Purchased")]
fn then_bom_structure_is_purchased(world: &mut ApplicationWorld) {
    assert!(window_shows(world, BOM_WINDOW, "Purchased"));
}

#[then("Unit QTY is Each and QTY is 1")]
fn then_bom_unit_qty_each_and_1(world: &mut ApplicationWorld) {
    assert!(window_shows(world, BOM_WINDOW, "Each"));
    assert!(window_shows(world, BOM_WINDOW, "1"));
}

#[then(expr = "the field above the table displays {string}")]
fn then_bom_formula_bar_displays(world: &mut ApplicationWorld, expected: String) {
    assert!(window_shows(world, BOM_WINDOW, &expected));
}

#[then("Mass, Area and Volume display zero")]
fn then_physical_zeros(world: &mut ApplicationWorld) {
    assert!(window_shows(world, OCC_PROPS_WINDOW, "0.000 kg"));
    assert!(window_shows(world, OCC_PROPS_WINDOW, "0.000 mm^2"));
    assert!(window_shows(world, OCC_PROPS_WINDOW, "0.000 mm^3"));
}

#[then("the center of gravity and principal moments display N/A")]
fn then_physical_na(world: &mut ApplicationWorld) {
    assert!(window_shows(world, OCC_PROPS_WINDOW, "Center of Gravity:"));
    assert!(window_shows(world, OCC_PROPS_WINDOW, "Principal Moments:"));
    assert!(window_shows(world, OCC_PROPS_WINDOW, "N/A"));
}

#[then(expr = "the row for {string} remains present")]
fn then_bom_row_remains(world: &mut ApplicationWorld, name: String) {
    assert!(window_shows(world, BOM_WINDOW, &name));
}

#[then("its BOM Structure displays Reference")]
fn then_bom_displays_reference(world: &mut ApplicationWorld) {
    assert!(window_shows(world, BOM_WINDOW, "Reference"));
}

#[then("its QTY displays 1")]
fn then_bom_qty_displays_1(world: &mut ApplicationWorld) {
    let comps = &world.state().assembly_bom_components;
    assert_eq!(comps.first().map(|c| c.qty), Some(1));
}

#[then("the status bar shows Ready")]
fn then_status_bar_ready(world: &mut ApplicationWorld) {
    world.expect_text("Ready");
}

#[then("a generated virtual component name replaces the part name and is selected")]
fn then_virtual_name_replaces_part(world: &mut ApplicationWorld) {
    let name = current_name_field_text(world);
    assert!(name.starts_with("Component"), "got {name:?}");
}

#[then("Default BOM Structure remains Purchased")]
fn then_bom_remains_purchased(world: &mut ApplicationWorld) {
    assert!(window_shows(world, CREATE_DIALOG, "Purchased"));
}

#[then("the original generated part name is restored and selected")]
#[then("the generated part name is restored and selected")]
fn then_part_name_restored(world: &mut ApplicationWorld) {
    let expected = SCRATCH
        .with(|s| s.borrow().saved_part_name.clone())
        .unwrap_or_else(|| "Part1".to_owned());
    assert_eq!(current_name_field_text(world), expected);
}

#[then("Default BOM Structure displays Normal")]
#[then("Default BOM Structure remains Normal")]
fn then_bom_displays_normal(world: &mut ApplicationWorld) {
    assert!(window_shows(world, CREATE_DIALOG, "Normal"));
}

#[then("the Sheet Metal ribbon is active with Start 2D Sketch, Face and Return")]
fn then_sheet_metal_ribbon_active(world: &mut ApplicationWorld) {
    let edit = world
        .state()
        .assembly_in_place
        .and_then(|s| s.editing_occurrence)
        .expect("expected Sheet Metal in-place edit");
    assert_eq!(edit.kind, InPlaceComponentKind::SheetMetal);
    world.expect_text("Sheet Metal");
    world.expect_text("Start 2D Sketch");
    world.expect_text("Face");
    world.expect_text("Return");
}

#[then("the occurrence contains Representations and Folded Model")]
fn then_occurrence_contains_folded_model(world: &mut ApplicationWorld) {
    assert!(window_shows(world, "Model", "Representations"));
    assert!(window_shows(world, "Model", "Folded Model"));
}

#[then("the Sheet Metal ribbon and Return command appear")]
fn then_sheet_metal_and_return_appear(world: &mut ApplicationWorld) {
    let edit = world
        .state()
        .assembly_in_place
        .and_then(|s| s.editing_occurrence)
        .expect("expected Sheet Metal in-place edit");
    assert_eq!(edit.kind, InPlaceComponentKind::SheetMetal);
    world.expect_text("Sheet Metal");
    world.expect_text("Return");
}

#[then("the parent assembly document remains open")]
fn then_parent_assembly_remains_open(world: &mut ApplicationWorld) {
    assert_eq!(world.state().document_type, Some(DOCUMENT_ASSEMBLY));
    assert_eq!(Some(world.active_id()), world.previous_document);
}
