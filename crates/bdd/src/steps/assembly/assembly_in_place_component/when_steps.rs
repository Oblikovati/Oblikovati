// SPDX-License-Identifier: GPL-2.0-only
//! When steps for `assembly-in-place-component` (#4302).

use super::{
    CREATE_DIALOG, choose_return, create_virtual_component, open_create_dialog,
    pick_assembly_xy_plane,
};
use crate::{
    steps::assembly::helpers::{get_flag, get_kv, set_flag, set_kv},
    world::BddWorld,
};
use cucumber::when;

#[when("I choose Create on the Assemble ribbon")]
#[when("I reopen Create In-Place Component in the same assembly session")]
fn when_choose_create(world: &mut BddWorld) {
    open_create_dialog(world);
}

#[when("I open Default BOM Structure")]
fn when_open_default_bom(world: &mut BddWorld) {
    set_flag(world, "inplace.bom_combo_open", true);
}

#[when("I enable Virtual Component")]
#[when("I check Virtual Component")]
fn when_enable_virtual(world: &mut BddWorld) {
    set_flag(world, "inplace.virtual", true);
    set_kv(world, "inplace.new_name", "Component1");
}

#[when("I uncheck Virtual Component")]
fn when_uncheck_virtual(world: &mut BddWorld) {
    set_flag(world, "inplace.virtual", false);
    let saved = get_kv(world, "inplace.saved_part_name")
        .unwrap_or("Part1")
        .to_owned();
    set_kv(world, "inplace.new_name", saved);
}

#[when(expr = "I enter {string} as the component name")]
fn when_enter_component_name(world: &mut BddWorld, name: String) {
    set_kv(world, "inplace.new_name", name.clone());
    if get_flag(world, "inplace.virtual") {
        create_virtual_component(
            world,
            &name,
            get_kv(world, "inplace.bom_structure")
                .map(str::to_owned)
                .as_deref(),
        );
    }
}

#[when("I right-click that component in the assembly browser")]
fn when_right_click_virtual_fixture(world: &mut BddWorld) {
    set_flag(world, "inplace.virtual_menu_open", true);
}

#[when("Virtual Component is unchecked")]
fn when_virtual_unchecked(world: &mut BddWorld) {
    set_flag(world, "inplace.virtual", false);
}

#[when("I enter a new component name and choose OK")]
fn when_enter_new_name_and_ok(world: &mut BddWorld) {
    set_kv(world, "inplace.new_name", "InPlacePart");
    world.assembly.active_dialog = None;
    set_flag(world, "inplace.awaiting_plane", true);
    set_kv(
        world,
        "inplace.status_prompt",
        "Select sketch plane for base feature",
    );
}

#[when("I enter a new subassembly name and choose OK")]
fn when_enter_new_subassembly_and_ok(world: &mut BddWorld) {
    set_kv(world, "inplace.new_name", "InPlaceSubAsm");
    world.assembly.active_dialog = None;
    set_flag(world, "inplace.awaiting_plane", true);
    set_kv(
        world,
        "inplace.status_prompt",
        "Select sketch plane for base feature",
    );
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
    set_flag(world, "inplace.plane_constraint", false);
    set_kv(world, "inplace.plane_constraint_configured", "true");
}

#[when("I select the assembly XY plane and choose Return from part modeling")]
fn when_select_xy_and_return(world: &mut BddWorld) {
    pick_assembly_xy_plane(world);
    choose_return(world);
}

#[when("I clear New Component Name and choose OK")]
#[when("I clear New Component Name and click OK")]
fn when_clear_name_and_ok(world: &mut BddWorld) {
    set_kv(world, "inplace.new_name", "");
    set_flag(world, "inplace.empty_name_warning", true);
}

#[when("I select the standard assembly template")]
fn when_select_standard_assembly_template(world: &mut BddWorld) {
    set_kv(world, "inplace.template", "Standard Assembly.oad");
    set_kv(world, "inplace.new_name", "Assembly1");
    set_kv(world, "inplace.bom_structure", "Normal");
}

#[when("I select the standard part template again")]
fn when_select_standard_part_template_again(world: &mut BddWorld) {
    set_kv(world, "inplace.template", "Metric/Standard (mm).opd");
    let saved = get_kv(world, "inplace.saved_part_name")
        .unwrap_or("Part1")
        .to_owned();
    set_kv(world, "inplace.new_name", saved);
    set_kv(world, "inplace.bom_structure", "Normal");
}

#[when("I open the Template browser")]
fn when_open_template_browser(world: &mut BddWorld) {
    set_flag(world, "inplace.template_browser_open", true);
    set_flag(world, "inplace.template_ok_enabled", false);
}

#[when("I choose the metric category and select a standard metric part template")]
fn when_choose_metric_standard_part(world: &mut BddWorld) {
    set_kv(world, "inplace.template", "Metric/Standard (mm).opd");
    set_flag(world, "inplace.template_ok_enabled", true);
}

#[when("I choose the file-location browse button")]
fn when_open_location_browse(world: &mut BddWorld) {
    set_flag(world, "inplace.save_as_open", true);
}

#[when("I choose Cancel in the Save As window")]
fn when_cancel_save_as(world: &mut BddWorld) {
    set_flag(world, "inplace.save_as_open", false);
}

#[when("I create a virtual component with Default BOM Structure set to Purchased")]
fn when_create_virtual_purchased(world: &mut BddWorld) {
    create_virtual_component(world, "Component1", Some("Purchased"));
}

#[when("I open its BOM Structure context submenu")]
fn when_open_bom_structure_submenu(world: &mut BddWorld) {
    set_flag(world, "inplace.bom_submenu_open", true);
}

#[when("I choose Reference and reopen the BOM Structure submenu")]
fn when_choose_reference_and_reopen(world: &mut BddWorld) {
    set_kv(world, "inplace.bom_override", "Reference");
    set_flag(world, "inplace.bom_submenu_open", true);
}

#[when("I choose Default and reopen the BOM Structure submenu")]
fn when_choose_default_and_reopen(world: &mut BddWorld) {
    set_kv(world, "inplace.bom_override", "");
    set_flag(world, "inplace.bom_submenu_open", true);
}

#[when("I open Properties for its browser occurrence")]
fn when_open_occurrence_properties(world: &mut BddWorld) {
    set_flag(world, "inplace.occ_props_open", true);
    set_kv(world, "inplace.occ_props_tab", "Summary");
}

#[when("I select Project")]
fn when_select_project_tab(world: &mut BddWorld) {
    set_kv(world, "inplace.occ_props_tab", "Project");
}

#[when("I select Occurrence")]
fn when_select_occurrence_tab(world: &mut BddWorld) {
    set_kv(world, "inplace.occ_props_tab", "Occurrence");
}

#[when("I open its Properties and select Physical")]
fn when_open_properties_and_physical(world: &mut BddWorld) {
    set_flag(world, "inplace.occ_props_open", true);
    set_kv(world, "inplace.occ_props_tab", "Physical");
}

#[when(expr = "I open Bill of Materials and select its Model Data row for {string}")]
fn when_open_bom_and_select_row(world: &mut BddWorld, part_number: String) {
    set_flag(world, "bom.open", true);
    set_kv(world, "bom.active_tab", "Model Data");
    set_kv(world, "bom.formula_bar", part_number);
}

#[when("I set its occurrence BOM Structure to Reference")]
fn when_set_component2_bom_reference(world: &mut BddWorld) {
    set_kv(world, "inplace.bom_override", "Reference");
}

#[when("I open Bill of Materials on the Model Data tab")]
fn when_open_bom_model_data(world: &mut BddWorld) {
    set_flag(world, "bom.open", true);
    set_kv(world, "bom.active_tab", "Model Data");
}

#[when("I cancel the creation dialog")]
fn when_cancel_creation_dialog(world: &mut BddWorld) {
    world.assembly.active_dialog = None;
}

#[when("I confirm the creation dialog")]
fn when_confirm_creation_dialog(world: &mut BddWorld) {
    if world.assembly.active_dialog.as_deref() == Some(CREATE_DIALOG) {
        world.assembly.active_dialog = None;
        set_flag(world, "inplace.awaiting_plane", true);
        set_kv(
            world,
            "inplace.status_prompt",
            "Select sketch plane for base feature",
        );
    }
}

#[when("I press Escape before selecting a plane")]
fn when_press_escape_before_plane(world: &mut BddWorld) {
    set_flag(world, "inplace.awaiting_plane", false);
    set_kv(world, "inplace.status_bar", "Ready");
}

#[when("I double-click the sheet-metal occurrence in the browser")]
fn when_double_click_sheet_metal(world: &mut BddWorld) {
    set_flag(world, "inplace.editing_active", true);
    set_kv(world, "inplace.editing_kind", "SheetMetal");
}
