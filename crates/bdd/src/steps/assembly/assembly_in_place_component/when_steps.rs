// SPDX-License-Identifier: GPL-2.0-only
//! When steps for `assembly-in-place-component` (#4302).

use super::{choose_return, create_virtual_component, open_create_dialog, pick_assembly_xy_plane};
use crate::{
    steps::assembly::helpers::{
        click_widget_live, double_click_widget_live, find_occ, list_occurrences, record_wire,
        right_click_widget_live, wait_for_widget,
    },
    world::BddWorld,
};
use cucumber::when;
use oblikovati_api::{types::BOM_REFERENCE, wire::SetBOMStructureArgs};

#[when("I choose Create on the Assemble ribbon")]
#[when("I reopen Create In-Place Component in the same assembly session")]
fn when_choose_create(world: &mut BddWorld) {
    open_create_dialog(world);
}

#[when("I open Default BOM Structure")]
fn when_open_default_bom(world: &mut BddWorld) {
    let _ = click_widget_live(world, "Default BOM Structure");
}

#[when("I enable Virtual Component")]
#[when("I check Virtual Component")]
fn when_enable_virtual(world: &mut BddWorld) {
    let _ = click_widget_live(world, "Virtual Component");
}

#[when("I uncheck Virtual Component")]
fn when_uncheck_virtual(world: &mut BddWorld) {
    let _ = click_widget_live(world, "Virtual Component");
}

#[when(expr = "I enter {string} as the component name")]
fn when_enter_component_name(world: &mut BddWorld, name: String) {
    let _ = click_widget_live(world, "New Component Name");
    world
        .key_combo(&[0xffe3], 0x0061)
        .expect("select all in New Component Name");
    world
        .tap_key("BackSpace")
        .expect("clear New Component Name");
    world.type_text(&name).expect("type component name");
}

#[when("I right-click that component in the assembly browser")]
fn when_right_click_virtual_fixture(world: &mut BddWorld) {
    let occ = list_occurrences(world)
        .into_iter()
        .last()
        .expect("expected virtual component occurrence");
    let _ = right_click_widget_live(world, &occ.name);
}

#[when("Virtual Component is unchecked")]
fn when_virtual_unchecked(world: &mut BddWorld) {
    let _ = wait_for_widget(world, "Virtual Component");
}

#[when("I enter a new component name and choose OK")]
fn when_enter_new_name_and_ok(world: &mut BddWorld) {
    let _ = click_widget_live(world, "New Component Name");
    world.type_text("InPlacePart").expect("type InPlacePart");
    let _ = click_widget_live(world, "OK");
    world.assembly.active_dialog = None;
}

#[when("I enter a new subassembly name and choose OK")]
fn when_enter_new_subassembly_and_ok(world: &mut BddWorld) {
    let _ = click_widget_live(world, "New Component Name");
    world
        .type_text("InPlaceSubAsm")
        .expect("type InPlaceSubAsm");
    let _ = click_widget_live(world, "OK");
    world.assembly.active_dialog = None;
}

#[when("I expand assembly Origin and select its XY plane")]
#[when("I select the parent assembly XY plane")]
#[when("I select the assembly XY origin plane")]
fn when_select_assembly_xy_plane(world: &mut BddWorld) {
    pick_assembly_xy_plane(world);
}

#[when("I choose Return")]
fn when_choose_return(world: &mut BddWorld) {
    choose_return(world);
}

#[when("I clear \"Constrain sketch plane to selected face or plane\"")]
fn when_clear_plane_constraint(world: &mut BddWorld) {
    let _ = click_widget_live(world, "Constrain sketch plane to selected face or plane");
}

#[when("I select the assembly XY plane and choose Return from part modeling")]
fn when_select_xy_and_return(world: &mut BddWorld) {
    pick_assembly_xy_plane(world);
    choose_return(world);
}

#[when("I clear New Component Name and choose OK")]
#[when("I clear New Component Name and click OK")]
fn when_clear_name_and_ok(world: &mut BddWorld) {
    let _ = click_widget_live(world, "New Component Name");
    world
        .key_combo(&[0xffe3], 0x0061)
        .expect("select all in New Component Name");
    world
        .tap_key("BackSpace")
        .expect("clear New Component Name");
    let _ = click_widget_live(world, "OK");
}

#[when("I select the standard assembly template")]
fn when_select_standard_assembly_template(world: &mut BddWorld) {
    let _ = click_widget_live(world, "Standard (mm).opd");
    let _ = click_widget_live(world, "Standard Assembly.oad");
}

#[when("I select the standard part template again")]
fn when_select_standard_part_template_again(world: &mut BddWorld) {
    let _ = click_widget_live(world, "Standard Assembly.oad");
    let _ = click_widget_live(world, "Standard (mm).opd");
}

#[when("I open the Template browser")]
fn when_open_template_browser(world: &mut BddWorld) {
    let _ = click_widget_live(world, "Browse Template");
    let _ = wait_for_widget(world, "Open Template");
}

#[when("I choose the metric category and select a standard metric part template")]
fn when_choose_metric_standard_part(world: &mut BddWorld) {
    let _ = click_widget_live(world, "Metric");
    let _ = click_widget_live(world, "Standard (mm)");
}

#[when("I choose the file-location browse button")]
fn when_open_location_browse(world: &mut BddWorld) {
    let _ = click_widget_live(world, "Browse Location");
    let _ = wait_for_widget(world, "Save As");
}

#[when("I choose Cancel in the Save As window")]
fn when_cancel_save_as(world: &mut BddWorld) {
    let _ = wait_for_widget(world, "Cancel");
    let nodes = world.query_widgets().expect("query accessible widgets");
    let pt = nodes
        .iter()
        .rev()
        .find(|n| n.name.trim().eq_ignore_ascii_case("Cancel"))
        .and_then(|n| n.center())
        .expect("Save As Cancel button bounds");
    world.click_at(pt).expect("click Save As Cancel");
}

#[when("I create a virtual component with Default BOM Structure set to Purchased")]
fn when_create_virtual_purchased(world: &mut BddWorld) {
    create_virtual_component(world, "Component1", Some("Purchased"));
}

#[when("I open its BOM Structure context submenu")]
fn when_open_bom_structure_submenu(world: &mut BddWorld) {
    let occs = list_occurrences(world);
    let occ = occs.last().expect("expected virtual occurrence");
    let _ = right_click_widget_live(world, &occ.name);
    let _ = click_widget_live(world, "BOM Structure");
}

#[when("I choose Reference and reopen the BOM Structure submenu")]
fn when_choose_reference_and_reopen(world: &mut BddWorld) {
    let _ = click_widget_live(world, "Reference");
    when_open_bom_structure_submenu(world);
}

#[when("I choose Default and reopen the BOM Structure submenu")]
fn when_choose_default_and_reopen(world: &mut BddWorld) {
    let _ = click_widget_live(world, "Default");
    when_open_bom_structure_submenu(world);
}

#[when("I open Properties for its browser occurrence")]
fn when_open_occurrence_properties(world: &mut BddWorld) {
    let occs = list_occurrences(world);
    let occ = occs.last().expect("expected occurrence for properties");
    let _ = right_click_widget_live(world, &occ.name);
    let _ = click_widget_live(world, "Properties");
    let _ = wait_for_widget(world, "Occurrence Properties");
}

#[when("I select Project")]
fn when_select_project_tab(world: &mut BddWorld) {
    let _ = click_widget_live(world, "Project");
}

#[when("I select Occurrence")]
fn when_select_occurrence_tab(world: &mut BddWorld) {
    let _ = click_widget_live(world, "Occurrence");
}

#[when("I open its Properties and select Physical")]
fn when_open_properties_and_physical(world: &mut BddWorld) {
    when_open_occurrence_properties(world);
    let _ = click_widget_live(world, "Physical");
}

#[when(expr = "I open Bill of Materials and select its Model Data row for {string}")]
fn when_open_bom_and_select_row(world: &mut BddWorld, part_number: String) {
    let _ = click_widget_live(world, "Bill of Materials");
    let _ = wait_for_widget(world, "Model Data");
    let _ = click_widget_live(world, &part_number);
}

#[when("I set its occurrence BOM Structure to Reference")]
fn when_set_component2_bom_reference(world: &mut BddWorld) {
    let occ = find_occ(world, "Component2");
    record_wire(world, "assembly.setBOMStructure");
    world
        .client()
        .expect("wire client")
        .assembly()
        .set_bom_structure(&SetBOMStructureArgs {
            occurrence: occ.id,
            structure: BOM_REFERENCE,
        })
        .expect("assembly.setBOMStructure should succeed");
}

#[when("I open Bill of Materials on the Model Data tab")]
fn when_open_bom_model_data(world: &mut BddWorld) {
    let _ = click_widget_live(world, "Bill of Materials");
    let _ = wait_for_widget(world, "Model Data");
}

#[when("I cancel the creation dialog")]
fn when_cancel_creation_dialog(world: &mut BddWorld) {
    let _ = click_widget_live(world, "Cancel");
    world.assembly.active_dialog = None;
}

#[when("I confirm the creation dialog")]
fn when_confirm_creation_dialog(world: &mut BddWorld) {
    let _ = click_widget_live(world, "OK");
    world.assembly.active_dialog = None;
}

#[when("I press Escape before selecting a plane")]
fn when_press_escape_before_plane(world: &mut BddWorld) {
    world
        .tap_key("Escape")
        .expect("press Escape before selecting plane");
}

#[when("I double-click the sheet-metal occurrence in the browser")]
fn when_double_click_sheet_metal(world: &mut BddWorld) {
    let occs = list_occurrences(world);
    let occ = occs.last().expect("expected sheet-metal occurrence");
    let _ = double_click_widget_live(world, &occ.name);
}
