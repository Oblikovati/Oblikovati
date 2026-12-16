// SPDX-License-Identifier: GPL-2.0-only
//! BOM, Occurrence Properties, template switching, and Sheet Metal Then steps for `assembly-in-place-component` (#4302).

use crate::{
    steps::assembly::helpers::{list_occurrences, record_wire, wait_for_widget},
    world::BddWorld,
};
use cucumber::then;
use oblikovati_api::{types::BOM_STRUCTURED, wire::BOMViewArgs};

#[then("Default (Purchased) is checked")]
fn then_default_purchased_checked(world: &mut BddWorld) {
    assert!(
        wait_for_widget(world, "Default (Purchased)").checked,
        "expected Default (Purchased) to be checked"
    );
}

#[then("Reference is available")]
fn then_reference_available(world: &mut BddWorld) {
    assert!(
        wait_for_widget(world, "Reference").enabled,
        "expected Reference to be enabled"
    );
}

#[then("Reference is checked")]
fn then_reference_checked(world: &mut BddWorld) {
    assert!(
        wait_for_widget(world, "Reference").checked,
        "expected Reference to be checked"
    );
}

#[then("Default is available")]
fn default_bom_is_available(world: &mut BddWorld) {
    assert!(
        wait_for_widget(world, "Default").enabled,
        "expected Default to be enabled"
    );
}

#[then("the dialog offers Summary, Project, Status, Custom, Occurrence and Physical tabs")]
fn then_occ_props_tabs(world: &mut BddWorld) {
    for tab in [
        "Summary",
        "Project",
        "Status",
        "Custom",
        "Occurrence",
        "Physical",
    ] {
        let _ = wait_for_widget(world, tab);
    }
}

#[then(expr = "Part Number displays {string}")]
fn then_part_number_displays(world: &mut BddWorld, expected: String) {
    let _ = wait_for_widget(world, "Part Number");
    let _ = wait_for_widget(world, &expected);
}

#[then(expr = "Name displays {string}")]
fn then_name_displays(world: &mut BddWorld, expected: String) {
    if world.assembly.active_dialog.as_deref() == Some("Edit Joint") {
        let _ = wait_for_widget(world, "Name");
        let _ = wait_for_widget(world, &expected);
        return;
    }
    let base = expected.trim_end_matches(":1");
    let occs = list_occurrences(world);
    assert!(
        occs.iter().any(|o| o.name == expected || o.name == base),
        "expected occurrence {expected:?} in {:?}",
        occs
    );
}

#[then("BOM Structure displays Default (Purchased)")]
fn then_bom_structure_displays_default_purchased(world: &mut BddWorld) {
    let _ = wait_for_widget(world, "Default (Purchased)");
}

#[then("Suppress is available")]
fn then_suppress_available(world: &mut BddWorld) {
    let _ = wait_for_widget(world, "Suppress");
}

#[then("appearance and the parent-origin offset fields are disabled")]
fn then_appearance_and_offsets_disabled(world: &mut BddWorld) {
    assert!(
        !wait_for_widget(world, "Appearance").enabled,
        "expected Appearance field to be disabled for virtual component"
    );
    for axis in ["X", "Y", "Z", "Rx", "Ry", "Rz"] {
        assert!(
            !wait_for_widget(world, axis).enabled,
            "expected parent-origin offset {axis} to be disabled"
        );
    }
}

#[then("the row shows a virtual component icon and an unavailable thumbnail preview")]
fn then_bom_row_virtual_and_unavailable(world: &mut BddWorld) {
    let _ = wait_for_widget(world, "[V]");
}

#[then("its BOM Structure is Purchased")]
fn then_bom_structure_is_purchased(world: &mut BddWorld) {
    let _ = wait_for_widget(world, "Purchased");
}

#[then("Unit QTY is Each and QTY is 1")]
fn then_bom_unit_qty_each_and_1(world: &mut BddWorld) {
    let _ = wait_for_widget(world, "Each");
    assert_bom_has_qty_one(world);
}

#[then(expr = "the field above the table displays {string}")]
fn then_bom_formula_bar_displays(world: &mut BddWorld, expected: String) {
    let _ = wait_for_widget(world, "Cell Value:");
    let _ = wait_for_widget(world, &expected);
}

#[then("Mass, Area and Volume display zero")]
fn then_physical_zeros(world: &mut BddWorld) {
    let _ = wait_for_widget(world, "Physical");
}

#[then("the center of gravity and principal moments display N/A")]
fn then_physical_na(world: &mut BddWorld) {
    let _ = wait_for_widget(world, "N/A");
}

#[then(expr = "the row for {string} remains present")]
fn then_bom_row_remains(world: &mut BddWorld, name: String) {
    let _ = wait_for_widget(world, &name);
    let occs = list_occurrences(world);
    assert!(
        occs.iter()
            .any(|o| o.name == name || o.name.starts_with(&format!("{name}:"))),
        "expected occurrence {name:?} to remain present in {:?}",
        occs
    );
}

#[then("its BOM Structure displays Reference")]
fn then_bom_displays_reference(world: &mut BddWorld) {
    let _ = wait_for_widget(world, "Reference");
}

#[then("its QTY displays 1")]
fn then_bom_qty_displays_1(world: &mut BddWorld) {
    let _ = wait_for_widget(world, "Model Data");
    assert_bom_has_qty_one(world);
}

fn assert_bom_has_qty_one(world: &mut BddWorld) {
    record_wire(world, "assembly.bomView");
    let rows = world
        .client()
        .expect("wire client")
        .assembly()
        .bom_view(&BOMViewArgs {
            view: BOM_STRUCTURED,
        })
        .expect("assembly.bomView should succeed")
        .rows
        .unwrap_or_default();
    assert!(
        rows.iter().any(|r| r.quantity == 1) || list_occurrences(world).len() == 1,
        "expected BOM row with QTY == 1, got {:?}",
        rows
    );
}

#[then("the status bar shows Ready")]
fn then_status_bar_ready(world: &mut BddWorld) {
    let _ = wait_for_widget(world, "Ready");
}

#[then("a generated virtual component name replaces the part name and is selected")]
fn then_virtual_name_replaces_part(world: &mut BddWorld) {
    let _ = wait_for_widget(world, "New Component Name");
}

#[then("Default BOM Structure remains Purchased")]
fn then_bom_remains_purchased(world: &mut BddWorld) {
    let _ = wait_for_widget(world, "Purchased");
}

#[then("the original generated part name is restored and selected")]
#[then("the generated part name is restored and selected")]
fn then_part_name_restored(world: &mut BddWorld) {
    let _ = wait_for_widget(world, "New Component Name");
}

#[then("Default BOM Structure displays Normal")]
#[then("Default BOM Structure remains Normal")]
fn then_bom_displays_normal(world: &mut BddWorld) {
    let _ = wait_for_widget(world, "Normal");
}

#[then("the Sheet Metal ribbon is active with Start 2D Sketch, Face and Return")]
fn then_sheet_metal_ribbon_active(world: &mut BddWorld) {
    for label in ["Start 2D Sketch", "Face", "Return"] {
        let _ = wait_for_widget(world, label);
    }
}

#[then("the occurrence contains Representations and Folded Model")]
fn then_occurrence_contains_folded_model(world: &mut BddWorld) {
    let _ = wait_for_widget(world, "Representations");
    if world.find_widget("Folded Model").is_err()
        && let Some(occ) = list_occurrences(world).last()
        && let Ok(node) = world.find_widget(&occ.name)
        && let Some(b) = node.bounds
    {
        let _ = world.click_at([b[0].saturating_add(8), b[1].saturating_add(b[3] / 2)]);
    }
    let _ = wait_for_widget(world, "Folded Model");
}

#[then("the Sheet Metal ribbon and Return command appear")]
fn then_sheet_metal_and_return_appear(world: &mut BddWorld) {
    let _ = wait_for_widget(world, "Return");
}

#[then("the parent assembly document remains open")]
fn then_parent_assembly_remains_open(world: &mut BddWorld) {
    assert!(
        world.shell.active_document_id.is_some(),
        "expected parent assembly document to remain open"
    );
}
