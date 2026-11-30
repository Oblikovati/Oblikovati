// SPDX-License-Identifier: GPL-2.0-only
//! Given steps for `assembly/assembly-in-place-component`.
use super::super::*;
use super::setup::*;
use cucumber::given;
use oblikovati_api::types::DOCUMENT_ASSEMBLY;
use std::fs;

#[given(
    "a disposable copy of `fixtures/cad/blank-metric-assembly.oad` is open as the active empty assembly"
)]
fn disposable_blank_assembly_open(world: &mut ApplicationWorld) {
    let scratch = tempfile::tempdir().expect("tempdir for in-place assembly");
    let dst = scratch.path().join("blank-metric-assembly.oad");
    fs::copy(
        scenario_root().join("fixtures/cad/blank-metric-assembly.oad"),
        &dst,
    )
    .expect("copy blank-metric-assembly.oad");
    world.open_fixture(&dst);
    let active = world.active_id();
    world.previous_document = Some(active);
    world.saved_path = Some(dst);
    world.scratch = Some(scratch);
    SCRATCH.with(|s| {
        *s.borrow_mut() = ScenarioScratch::default();
    });
    settle(world);
}

#[given("a separate empty writable directory is available for newly created component files")]
fn separate_writable_dir(world: &mut ApplicationWorld) {
    let dir = world
        .scratch
        .as_ref()
        .expect("expected scratch tempdir")
        .path()
        .join("created-components");
    fs::create_dir_all(&dir).expect("create writable component dir");
    SCRATCH.with(|s| {
        s.borrow_mut().writable_dir = Some(dir);
    });
}

#[given("the MCAD Software has an empty assembly open")]
#[given("the MCAD Software has an empty assembly document open")]
#[given("the MCAD Software has an assembly open")]
#[given("the MCAD Software has an assembly document open")]
#[given("the MCAD Software has an assembly open with its Origin planes available")]
#[given("the MCAD Software has an assembly document open with its Origin expanded")]
fn assembly_is_open(world: &mut ApplicationWorld) {
    assert_eq!(world.state().document_type, Some(DOCUMENT_ASSEMBLY));
}

#[given("the user chooses Create on the Assemble ribbon")]
#[given("the user opens Create from the Assemble ribbon")]
fn given_open_create(world: &mut ApplicationWorld) {
    open_create_dialog(world);
}

#[given("the Create In-Place Component dialog is open")]
#[given("the Create In-Place Component dialog is open for a file-backed part")]
#[given("the Create In-Place Component dialog is open for a file-backed component")]
#[given(
    "the Create In-Place Component dialog contains a component name, template and file location"
)]
#[given("the MCAD Software has the Create In-Place Component dialog open for a file-backed part")]
#[given(
    "the MCAD Software has the Create In-Place Component dialog open with the standard part template"
)]
fn dialog_is_open(_world: &mut ApplicationWorld) {
    assert!(
        diagnostics::window_geometry(CREATE_DIALOG).is_some(),
        "expected {CREATE_DIALOG} open"
    );
}

#[given("the user creates a virtual component named \"Virtual Fixture\" in the active assembly")]
fn given_create_virtual_fixture(world: &mut ApplicationWorld) {
    create_virtual_component_via_ui(world, "Virtual Fixture", None);
}

#[given("the user creates a virtual component named \"Existing\" in the active assembly")]
fn given_create_virtual_existing(world: &mut ApplicationWorld) {
    create_virtual_component_via_ui(world, "Existing", None);
    let count = occurrence_count(world);
    SCRATCH.with(|s| s.borrow_mut().last_occurrence_count = count);
}

#[given("the user creates a virtual component named \"Component2\" in the active assembly")]
fn given_create_virtual_component2(world: &mut ApplicationWorld) {
    create_virtual_component_via_ui(world, "Component2", None);
}

#[given(
    "the user creates a virtual component named \"Component2\" with Default BOM Structure set to Purchased"
)]
fn given_create_virtual_component2_purchased(world: &mut ApplicationWorld) {
    create_virtual_component_via_ui(world, "Component2", Some("Purchased"));
}

#[given("the assembly contains a virtual component named \"Virtual Fixture:1\"")]
fn assert_contains_virtual_fixture(world: &mut ApplicationWorld) {
    let state = world.state();
    let occs = &state.browser.as_ref().expect("browser").occurrences;
    assert!(
        occs.iter()
            .any(|o| o.name == "Virtual Fixture:1" && o.virtual_),
        "expected Virtual Fixture:1 in browser"
    );
}

#[given(
    "the user opens Create, selects the native metric part template, sets the component file location to the writable directory, checks the plane-constraint option and cancels the dialog"
)]
fn given_configure_checked_and_cancel(world: &mut ApplicationWorld) {
    open_create_dialog(world);
    select_template(world, "Standard (mm)");
    set_location_to_writable(world);
    set_dialog_checkbox(world, PLANE_CONSTRAINT_LABEL, true);
    click_in_window(world, CREATE_DIALOG, "Cancel");
    settle(world);
}

#[given("the plane-constraint option is configured as checked")]
fn given_plane_constraint_configured_checked(_world: &mut ApplicationWorld) {}

#[given(
    "the user opens Create, selects the native metric part template and sets the component file location to the writable directory"
)]
fn given_open_part_template_and_location(world: &mut ApplicationWorld) {
    open_create_dialog(world);
    select_template(world, "Standard (mm)");
    set_location_to_writable(world);
}

#[given("the MCAD Software has an assembly with existing occurrences open")]
fn given_has_existing_occurrences(world: &mut ApplicationWorld) {
    assert!(occurrence_count(world) > 0, "expected existing occurrences");
}

#[given(
    "the user clears the plane-constraint option, creates a uniquely named part on the assembly XY plane and chooses Return"
)]
fn given_create_unconstrained_part_and_return(world: &mut ApplicationWorld) {
    set_dialog_checkbox(world, PLANE_CONSTRAINT_LABEL, false);
    let name = next_unique_name("UnconstrainedPart");
    replace_input_below_label(world, CREATE_DIALOG, "New Component Name", &name);
    click_in_window(world, CREATE_DIALOG, "OK");
    pick_assembly_xy_plane(world);
    choose_return(world);
}

#[given("I created an in-place component with the plane-constraint option unchecked")]
fn given_created_unconstrained(world: &mut ApplicationWorld) {
    assert!(occurrence_count(world) > 0);
}

#[given("the user opens Create and sets the component file location to the writable directory")]
fn given_open_create_and_location(world: &mut ApplicationWorld) {
    open_create_dialog(world);
    set_location_to_writable(world);
}

#[given(
    "the MCAD Software has an assembly containing a virtual component named \"Component2\" with default BOM structure Purchased"
)]
#[given(
    "the MCAD Software has an assembly with one virtual component named \"Component2\" and default BOM structure Purchased"
)]
#[given("the MCAD Software has an assembly with a newly created virtual component")]
#[given(
    "the MCAD Software has an assembly with one purchased virtual component named \"Component2\""
)]
fn given_has_component2(world: &mut ApplicationWorld) {
    let state = world.state();
    let occs = &state.browser.as_ref().expect("browser").occurrences;
    assert!(
        occs.iter().any(|o| o.name == "Component2:1" && o.virtual_),
        "expected Component2:1 virtual occurrence"
    );
}

#[given("the user opens Create from the Assemble ribbon and checks Virtual Component")]
fn given_open_and_check_virtual(world: &mut ApplicationWorld) {
    open_create_dialog(world);
    set_dialog_checkbox(world, "Virtual Component", true);
}

#[given("the Create In-Place Component dialog has Virtual Component checked")]
fn given_virtual_checked(world: &mut ApplicationWorld) {
    assert!(world.checked("Virtual Component"));
}

#[given("I configure a new file-backed part with a valid generated name")]
fn given_valid_generated_name(world: &mut ApplicationWorld) {
    let name = current_name_field_text(world);
    assert!(!name.trim().is_empty(), "expected non-empty generated name");
    let count = occurrence_count(world);
    SCRATCH.with(|s| s.borrow_mut().last_occurrence_count = count);
}

#[given("Constrain sketch plane to selected face or plane is unchecked")]
fn given_plane_constraint_unchecked(world: &mut ApplicationWorld) {
    set_dialog_checkbox(world, PLANE_CONSTRAINT_LABEL, false);
}

#[given(
    "the user opens Create, selects the native metric part template, sets the component file location to the writable directory, sets BOM Structure to Purchased and checks the plane-constraint option"
)]
fn given_open_part_purchased_checked(world: &mut ApplicationWorld) {
    open_create_dialog(world);
    select_template(world, "Standard (mm)");
    set_location_to_writable(world);
    select_combo_below_label(world, "Default BOM Structure", "Purchased");
    set_dialog_checkbox(world, PLANE_CONSTRAINT_LABEL, true);
    let name = current_name_field_text(world);
    SCRATCH.with(|s| s.borrow_mut().saved_part_name = Some(name));
}

#[given("the generated part name is displayed")]
fn given_generated_part_name_displayed(world: &mut ApplicationWorld) {
    let name = current_name_field_text(world);
    assert!(
        name.starts_with("Part"),
        "expected generated part name, got {name:?}"
    );
}

#[given("Default BOM Structure is Purchased")]
fn given_default_bom_purchased(world: &mut ApplicationWorld) {
    assert!(
        window_shows(world, CREATE_DIALOG, "Purchased"),
        "expected Purchased in dialog"
    );
}

#[given("Constrain sketch plane to selected face or plane is checked")]
#[given("the plane constraint option is checked")]
fn given_plane_constraint_checked(world: &mut ApplicationWorld) {
    assert!(world.checked(PLANE_CONSTRAINT_LABEL));
}

#[given(
    "the user expands Origin, opens Create, selects the native metric sheet-metal template, sets the component file location to the writable directory and checks the plane-constraint option"
)]
fn given_open_sheet_metal_checked(world: &mut ApplicationWorld) {
    open_create_dialog(world);
    select_template(world, "Sheet Metal (mm)");
    set_location_to_writable(world);
    set_dialog_checkbox(world, PLANE_CONSTRAINT_LABEL, true);
}

#[given("the Create In-Place Component dialog has the sheet-metal part template selected")]
fn given_sheet_metal_selected(world: &mut ApplicationWorld) {
    assert!(
        window_shows(world, CREATE_DIALOG, "Sheet Metal"),
        "expected Sheet Metal template selected"
    );
}

#[given(
    "the user opens Create, selects the native metric sheet-metal template and sets the component file location to the writable directory"
)]
fn given_open_sheet_metal_and_location(world: &mut ApplicationWorld) {
    open_create_dialog(world);
    select_template(world, "Sheet Metal (mm)");
    set_location_to_writable(world);
}

#[given(
    "the user checks the plane-constraint option, creates a uniquely named sheet-metal component on the assembly XY plane and chooses Return"
)]
fn given_create_sheet_metal_and_return(world: &mut ApplicationWorld) {
    set_dialog_checkbox(world, PLANE_CONSTRAINT_LABEL, true);
    let name = next_unique_name("SheetMetalPart");
    replace_input_below_label(world, CREATE_DIALOG, "New Component Name", &name);
    SCRATCH.with(|s| s.borrow_mut().last_created_name = Some(format!("{name}:1")));
    click_in_window(world, CREATE_DIALOG, "OK");
    pick_assembly_xy_plane(world);
    choose_return(world);
}

#[given("the MCAD Software has an assembly with a newly created in-place sheet-metal occurrence")]
fn given_has_sheet_metal_occurrence(world: &mut ApplicationWorld) {
    assert!(occurrence_count(world) > 0);
}

#[given("I have returned to the parent assembly")]
fn given_returned_to_parent(world: &mut ApplicationWorld) {
    assert!(
        world
            .state()
            .assembly_in_place
            .as_ref()
            .and_then(|s| s.editing_occurrence.as_ref())
            .is_none()
    );
}
