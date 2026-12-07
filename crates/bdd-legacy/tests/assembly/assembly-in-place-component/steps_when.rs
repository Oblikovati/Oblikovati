// SPDX-License-Identifier: GPL-2.0-only
//! When steps for `assembly/assembly-in-place-component`.
use super::super::*;
use super::setup::*;
use cucumber::when;
use oblikovati_gui::GuiAssemblyInPlaceAction;
use oblikovati_viewport::ViewportPhysicalKey;

#[when("I choose Create on the Assemble ribbon")]
#[when("I reopen Create In-Place Component in the same assembly session")]
fn when_choose_create(world: &mut ApplicationWorld) {
    open_create_dialog(world);
}

#[when("I open Default BOM Structure")]
fn when_open_default_bom(world: &mut ApplicationWorld) {
    click_input_below_label(world, CREATE_DIALOG, "Default BOM Structure");
}

#[when("I enable Virtual Component")]
#[when("I check Virtual Component")]
fn when_enable_virtual(world: &mut ApplicationWorld) {
    set_dialog_checkbox(world, "Virtual Component", true);
    let name = current_name_field_text(world);
    SCRATCH.with(|s| s.borrow_mut().saved_virtual_name = Some(name));
}

#[when("I uncheck Virtual Component")]
fn when_uncheck_virtual(world: &mut ApplicationWorld) {
    set_dialog_checkbox(world, "Virtual Component", false);
}

#[when(expr = "I enter {string} as the component name")]
fn when_enter_component_name(world: &mut ApplicationWorld, name: String) {
    replace_input_below_label(world, CREATE_DIALOG, "New Component Name", &name);
    SCRATCH.with(|s| s.borrow_mut().last_created_name = Some(format!("{name}:1")));
}

#[when("I right-click that component in the assembly browser")]
fn when_right_click_virtual_fixture(world: &mut ApplicationWorld) {
    right_click_occurrence(world, "Virtual Fixture:1");
}

#[when("Virtual Component is unchecked")]
fn when_virtual_unchecked(world: &mut ApplicationWorld) {
    set_dialog_checkbox(world, "Virtual Component", false);
}

#[when("I enter a new component name and choose OK")]
fn when_enter_new_name_and_ok(world: &mut ApplicationWorld) {
    let name = next_unique_name("InPlacePart");
    replace_input_below_label(world, CREATE_DIALOG, "New Component Name", &name);
    SCRATCH.with(|s| s.borrow_mut().last_created_name = Some(format!("{name}:1")));
    click_in_window(world, CREATE_DIALOG, "OK");
    settle(world);
}

#[when("I enter a new subassembly name and choose OK")]
fn when_enter_new_subassembly_and_ok(world: &mut ApplicationWorld) {
    let name = next_unique_name("InPlaceSubAsm");
    replace_input_below_label(world, CREATE_DIALOG, "New Component Name", &name);
    SCRATCH.with(|s| s.borrow_mut().last_created_name = Some(format!("{name}:1")));
    click_in_window(world, CREATE_DIALOG, "OK");
    settle(world);
}

#[when("I expand assembly Origin and select its XY plane")]
#[when("I select the parent assembly XY plane")]
#[when("I select the assembly XY origin plane")]
fn when_select_assembly_xy_plane(world: &mut ApplicationWorld) {
    pick_assembly_xy_plane(world);
}

#[when("I choose Return")]
fn when_choose_return(world: &mut ApplicationWorld) {
    choose_return(world);
}

#[when("I clear \"Constrain sketch plane to selected face or plane\"")]
fn when_clear_plane_constraint(world: &mut ApplicationWorld) {
    set_dialog_checkbox(world, PLANE_CONSTRAINT_LABEL, false);
}

#[when("I select the assembly XY plane and choose Return from part modeling")]
fn when_select_xy_and_return(world: &mut ApplicationWorld) {
    pick_assembly_xy_plane(world);
    choose_return(world);
}

#[when("I clear New Component Name and choose OK")]
#[when("I clear New Component Name and click OK")]
fn when_clear_name_and_ok(world: &mut ApplicationWorld) {
    replace_input_below_label(world, CREATE_DIALOG, "New Component Name", "");
    click_in_window(world, CREATE_DIALOG, "OK");
    settle(world);
}

#[when("I select the standard assembly template")]
fn when_select_standard_assembly_template(world: &mut ApplicationWorld) {
    select_template(world, "Standard Assembly");
    let name = current_name_field_text(world);
    SCRATCH.with(|s| s.borrow_mut().saved_assembly_name = Some(name));
}

#[when("I select the standard part template again")]
fn when_select_standard_part_template_again(world: &mut ApplicationWorld) {
    select_template(world, "Standard (mm)");
}

#[when("I open the Template browser")]
fn when_open_template_browser(world: &mut ApplicationWorld) {
    click_browse_button_for(world, "Template");
}

#[when("I choose the metric category and select a standard metric part template")]
fn when_choose_metric_standard_part(world: &mut ApplicationWorld) {
    click_in_window(world, OPEN_TEMPLATE_WINDOW, "Metric");
    click_in_window(world, OPEN_TEMPLATE_WINDOW, "Standard (mm)");
}

#[when("I choose the file-location browse button")]
fn when_open_location_browse(world: &mut ApplicationWorld) {
    click_browse_button_for(world, "New File Location");
}

#[when("I choose Cancel in the Save As window")]
fn when_cancel_save_as(world: &mut ApplicationWorld) {
    click_in_window(world, SAVE_AS_WINDOW, "Cancel");
}

#[when("I create a virtual component with Default BOM Structure set to Purchased")]
fn when_create_virtual_purchased(world: &mut ApplicationWorld) {
    create_virtual_component_via_ui(world, "Component1", Some("Purchased"));
    SCRATCH.with(|s| s.borrow_mut().last_created_name = Some("Component1:1".to_owned()));
}

#[when("I open its BOM Structure context submenu")]
fn when_open_bom_structure_submenu(world: &mut ApplicationWorld) {
    let target = SCRATCH
        .with(|s| s.borrow().last_created_name.clone())
        .unwrap_or_else(|| "Component1:1".to_owned());
    right_click_occurrence(world, &target);
    hover_in_popup(world, "BOM Structure");
}

#[when("I choose Reference and reopen the BOM Structure submenu")]
fn when_choose_reference_and_reopen(world: &mut ApplicationWorld) {
    let pos = rendered_label_center("Reference");
    click_at(world, pos);
    when_open_bom_structure_submenu(world);
}

#[when("I choose Default and reopen the BOM Structure submenu")]
fn when_choose_default_and_reopen(world: &mut ApplicationWorld) {
    let pos = rendered_label_center("Default");
    click_at(world, pos);
    when_open_bom_structure_submenu(world);
}

#[when("I open Properties for its browser occurrence")]
fn when_open_occurrence_properties(world: &mut ApplicationWorld) {
    right_click_occurrence(world, "Component2:1");
    let pos = rendered_label_center("Properties");
    click_at(world, pos);
}

#[when("I select Project")]
fn when_select_project_tab(world: &mut ApplicationWorld) {
    click_in_window(world, OCC_PROPS_WINDOW, "Project");
}

#[when("I select Occurrence")]
fn when_select_occurrence_tab(world: &mut ApplicationWorld) {
    click_in_window(world, OCC_PROPS_WINDOW, "Occurrence");
}

#[when("I open its Properties and select Physical")]
fn when_open_properties_and_physical(world: &mut ApplicationWorld) {
    when_open_occurrence_properties(world);
    click_in_window(world, OCC_PROPS_WINDOW, "Physical");
}

#[when(expr = "I open Bill of Materials and select its Model Data row for {string}")]
fn when_open_bom_and_select_row(world: &mut ApplicationWorld, part_number: String) {
    let pos = rendered_label_center("Bill of Materials");
    click_at(world, pos);
    assert!(
        diagnostics::window_geometry(BOM_WINDOW).is_some(),
        "expected {BOM_WINDOW} open"
    );
    click_in_window(world, BOM_WINDOW, &part_number);
}

#[when("I set its occurrence BOM Structure to Reference")]
fn when_set_component2_bom_reference(world: &mut ApplicationWorld) {
    let path = world
        .state()
        .browser
        .as_ref()
        .and_then(|b| b.occurrences.iter().find(|o| o.name == "Component2:1"))
        .map(|o| o.path.clone())
        .expect("expected Component2:1 occurrence");
    dispatch_in_place(
        world,
        GuiAssemblyInPlaceAction::SetOccurrenceBomStructure {
            path,
            structure: "Reference".to_owned(),
        },
    );
}

#[when("I open Bill of Materials on the Model Data tab")]
fn when_open_bom_model_data(world: &mut ApplicationWorld) {
    let pos = rendered_label_center("Bill of Materials");
    click_at(world, pos);
    assert!(
        diagnostics::window_geometry(BOM_WINDOW).is_some(),
        "expected {BOM_WINDOW} open"
    );
}

#[when("I cancel the creation dialog")]
fn when_cancel_creation_dialog(world: &mut ApplicationWorld) {
    click_in_window(world, CREATE_DIALOG, "Cancel");
}

#[when("I confirm the creation dialog")]
fn when_confirm_creation_dialog(world: &mut ApplicationWorld) {
    click_in_window(world, CREATE_DIALOG, "OK");
    settle(world);
}

#[when("I press Escape before selecting a plane")]
fn when_press_escape_before_plane(world: &mut ApplicationWorld) {
    world.key(ViewportPhysicalKey::Escape, false);
    settle(world);
}

#[when("I double-click the sheet-metal occurrence in the browser")]
fn when_double_click_sheet_metal(world: &mut ApplicationWorld) {
    let target = SCRATCH
        .with(|s| s.borrow().last_created_name.clone())
        .expect("expected sheet-metal occurrence name");
    let pos = pointer_pixels(find_browser_occurrence_run(world, &target).center());
    double_click_at(world, pos);
}
