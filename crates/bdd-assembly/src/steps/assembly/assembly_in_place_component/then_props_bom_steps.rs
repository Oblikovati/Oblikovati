// SPDX-License-Identifier: GPL-2.0-only
//! BOM, Occurrence Properties, template switching, and Sheet Metal Then steps for `assembly-in-place-component` (#4302).

use super::{assert_beside, assert_virtual_icon};
use crate::{
    steps::assembly::helpers::{list_occurrences, wait_for_generated_name, wait_for_widget},
    world::BddWorld,
};
use cucumber::then;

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
    assert_shown_value(world, "Part Number", &expected);
}

/// The value that the Properties window shows on the line of `label`.
fn assert_shown_value(world: &BddWorld, label: &str, expected: &str) {
    let label = wait_for_widget(world, label);
    let nodes = world.query_widgets().expect("query accessible widgets");
    let line = label.bounds.map(|bounds| bounds[1]);
    let same_line = |node: &&crate::A11yNode| node.bounds.map(|bounds| bounds[1]) == line;
    let values: Vec<_> = nodes
        .iter()
        .filter(same_line)
        .map(|it| it.name.trim())
        .collect();
    assert!(
        values.contains(&expected),
        "expected {expected:?} at {:?}, got {values:?}",
        label.name
    );
}

#[then(expr = "Name displays {string}")]
fn then_name_displays(world: &mut BddWorld, expected: String) {
    if world.assembly.active_dialog.as_deref() == Some("Edit Joint") {
        let _ = wait_for_widget(world, "Name");
        let _ = wait_for_widget(world, &expected);
        return;
    }
    assert_shown_value(world, "Name", &expected);
}

#[then("BOM Structure displays Default (Purchased)")]
fn then_bom_structure_displays_default_purchased(world: &mut BddWorld) {
    assert_shown_value(world, "BOM Structure", "Default (Purchased)");
}

#[then("Suppress is available")]
fn then_suppress_available(world: &mut BddWorld) {
    let suppress = wait_for_widget(world, "Suppress");
    assert!(suppress.enabled, "expected Suppress to be enabled");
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
    assert_virtual_icon(world, "Component2");
    assert_beside(world, "Component2", "N/A");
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
    for prefix in ["Mass: 0", "Area: 0", "Volume: 0"] {
        let _ = wait_for_widget(world, prefix);
    }
}

#[then("the center of gravity and principal moments display N/A")]
fn then_physical_na(world: &mut BddWorld) {
    for label in [
        "X: N/A", "Y: N/A", "Z: N/A", "I1: N/A", "I2: N/A", "I3: N/A",
    ] {
        let _ = wait_for_widget(world, label);
    }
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
    let _ = wait_for_widget(world, "1");
    let count = list_occurrences(world)
        .iter()
        .filter(|o| o.name.starts_with("Component2"))
        .count();
    assert_eq!(
        count, 1,
        "expected 1 Component2 occurrence for Model Data QTY 1"
    );
}

#[then("the status bar shows Ready")]
fn then_status_bar_ready(world: &mut BddWorld) {
    let _ = wait_for_widget(world, "Ready");
}

#[then("a generated virtual component name replaces the part name and is selected")]
fn then_virtual_name_replaces_part(world: &mut BddWorld) {
    wait_for_generated_name(world, "New Component Name", "Component");
}

#[then("Default BOM Structure remains Purchased")]
fn then_bom_remains_purchased(world: &mut BddWorld) {
    let _ = wait_for_widget(world, "Default BOM Structure: Purchased");
}

#[then("the original generated part name is restored and selected")]
#[then("the generated part name is restored and selected")]
fn then_part_name_restored(world: &mut BddWorld) {
    wait_for_generated_name(world, "New Component Name", "Part");
}

#[then("Default BOM Structure displays Normal")]
#[then("Default BOM Structure remains Normal")]
fn then_bom_displays_normal(world: &mut BddWorld) {
    let _ = wait_for_widget(world, "Default BOM Structure: Normal");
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
        world
            .click_at([b[0].saturating_add(8), b[1].saturating_add(b[3] / 2)])
            .expect("expand sheet-metal occurrence row");
    }
    let _ = wait_for_widget(world, "Folded Model");
}

#[then("the Sheet Metal ribbon and Return command appear")]
fn then_sheet_metal_and_return_appear(world: &mut BddWorld) {
    let _ = wait_for_widget(world, "Return");
    let _ = wait_for_widget(world, "Sheet Metal");
}

#[then("the parent assembly document remains open")]
fn then_parent_assembly_remains_open(world: &mut BddWorld) {
    assert!(
        world.shell.active_document_id.is_some(),
        "expected parent assembly document to remain open"
    );
}
