// SPDX-License-Identifier: GPL-2.0-only
//! Given steps for `assembly-in-place-component` (#4302).

use super::{
    BLANK_ASSEMBLY_FIXTURE, CREATE_DIALOG, choose_return, create_virtual_component,
    open_create_dialog, pick_assembly_xy_plane,
};
use crate::{
    steps::assembly::helpers::{
        ensure_assembly_document, get_flag, get_kv, open_assembly_fixture, set_flag, set_kv,
    },
    world::BddWorld,
};
use cucumber::given;

#[given(
    "a disposable copy of `fixtures/cad/blank-metric-assembly.oad` is open as the active empty assembly"
)]
fn disposable_blank_assembly_open(world: &mut BddWorld) {
    open_assembly_fixture(world, BLANK_ASSEMBLY_FIXTURE);
    world.assembly.occurrence_names.clear();
    set_flag(world, "inplace.editing_active", false);
    set_kv(world, "inplace.status_bar", "Ready");
}

#[given("a separate empty writable directory is available for newly created component files")]
fn separate_writable_dir(world: &mut BddWorld) {
    set_kv(world, "inplace.writable_dir", "created-components");
}

#[given("the MCAD Software has an empty assembly open")]
#[given("the MCAD Software has an empty assembly document open")]
#[given("the MCAD Software has an assembly open")]
#[given("the MCAD Software has an assembly document open")]
#[given("the MCAD Software has an assembly open with its Origin planes available")]
#[given("the MCAD Software has an assembly document open with its Origin expanded")]
fn assembly_is_open(world: &mut BddWorld) {
    ensure_assembly_document(world);
}

#[given("the user chooses Create on the Assemble ribbon")]
#[given("the user opens Create from the Assemble ribbon")]
fn given_open_create(world: &mut BddWorld) {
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
fn dialog_is_open(world: &mut BddWorld) {
    assert_eq!(world.assembly.active_dialog.as_deref(), Some(CREATE_DIALOG));
}

#[given("the user creates a virtual component named \"Virtual Fixture\" in the active assembly")]
fn given_create_virtual_fixture(world: &mut BddWorld) {
    create_virtual_component(world, "Virtual Fixture", None);
}

#[given("the user creates a virtual component named \"Existing\" in the active assembly")]
fn given_create_virtual_existing(world: &mut BddWorld) {
    create_virtual_component(world, "Existing", None);
    world.assembly.counters.insert(
        "inplace.last_count".into(),
        world.assembly.occurrence_names.len(),
    );
}

#[given("the user creates a virtual component named \"Component2\" in the active assembly")]
fn given_create_virtual_component2(world: &mut BddWorld) {
    create_virtual_component(world, "Component2", None);
}

#[given(
    "the user creates a virtual component named \"Component2\" with Default BOM Structure set to Purchased"
)]
fn given_create_virtual_component2_purchased(world: &mut BddWorld) {
    create_virtual_component(world, "Component2", Some("Purchased"));
}

#[given("the assembly contains a virtual component named \"Virtual Fixture:1\"")]
fn assert_contains_virtual_fixture(world: &mut BddWorld) {
    assert!(
        world
            .assembly
            .occurrence_names
            .iter()
            .any(|o| o == "Virtual Fixture:1")
    );
}

#[given(
    "the user opens Create, selects the native metric part template, sets the component file location to the writable directory, checks the plane-constraint option and cancels the dialog"
)]
fn given_configure_checked_and_cancel(world: &mut BddWorld) {
    open_create_dialog(world);
    set_kv(world, "inplace.template", "Metric/Standard (mm).opd");
    set_kv(world, "inplace.location", "created-components");
    set_flag(world, "inplace.plane_constraint", true);
    set_kv(world, "inplace.plane_constraint_configured", "true");
    world.assembly.active_dialog = None;
}

#[given("the plane-constraint option is configured as checked")]
fn given_plane_constraint_configured_checked(world: &mut BddWorld) {
    set_flag(world, "inplace.plane_constraint", true);
    set_kv(world, "inplace.plane_constraint_configured", "true");
}

#[given(
    "the user opens Create, selects the native metric part template and sets the component file location to the writable directory"
)]
fn given_open_part_template_and_location(world: &mut BddWorld) {
    open_create_dialog(world);
    set_kv(world, "inplace.template", "Metric/Standard (mm).opd");
    set_kv(world, "inplace.location", "created-components");
}

#[given("the MCAD Software has an assembly with existing occurrences open")]
fn given_has_existing_occurrences(world: &mut BddWorld) {
    assert!(!world.assembly.occurrence_names.is_empty());
}

#[given(
    "the user clears the plane-constraint option, creates a uniquely named part on the assembly XY plane and chooses Return"
)]
fn given_create_unconstrained_part_and_return(world: &mut BddWorld) {
    set_flag(world, "inplace.plane_constraint", false);
    set_kv(world, "inplace.plane_constraint_configured", "true");
    set_kv(world, "inplace.new_name", "UnconstrainedPart");
    world.assembly.active_dialog = None;
    pick_assembly_xy_plane(world);
    choose_return(world);
}

#[given("I created an in-place component with the plane-constraint option unchecked")]
fn given_created_unconstrained(world: &mut BddWorld) {
    assert!(!world.assembly.occurrence_names.is_empty());
}

#[given("the user opens Create and sets the component file location to the writable directory")]
fn given_open_create_and_location(world: &mut BddWorld) {
    open_create_dialog(world);
    set_kv(world, "inplace.location", "created-components");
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
fn given_has_component2(world: &mut BddWorld) {
    assert!(
        world
            .assembly
            .occurrence_names
            .iter()
            .any(|o| o == "Component2:1")
    );
}

#[given("the user opens Create from the Assemble ribbon and checks Virtual Component")]
fn given_open_and_check_virtual(world: &mut BddWorld) {
    open_create_dialog(world);
    set_flag(world, "inplace.virtual", true);
    set_kv(world, "inplace.new_name", "Component1");
}

#[given("the Create In-Place Component dialog has Virtual Component checked")]
fn given_virtual_checked(world: &mut BddWorld) {
    assert!(get_flag(world, "inplace.virtual"));
}

#[given("I configure a new file-backed part with a valid generated name")]
fn given_valid_generated_name(world: &mut BddWorld) {
    assert!(get_kv(world, "inplace.new_name").is_some_and(|s| !s.is_empty()));
    world.assembly.counters.insert(
        "inplace.last_count".into(),
        world.assembly.occurrence_names.len(),
    );
}

#[given("Constrain sketch plane to selected face or plane is unchecked")]
fn given_plane_constraint_unchecked(world: &mut BddWorld) {
    set_flag(world, "inplace.plane_constraint", false);
}

#[given(
    "the user opens Create, selects the native metric part template, sets the component file location to the writable directory, sets BOM Structure to Purchased and checks the plane-constraint option"
)]
fn given_open_part_purchased_checked(world: &mut BddWorld) {
    open_create_dialog(world);
    set_kv(world, "inplace.template", "Metric/Standard (mm).opd");
    set_kv(world, "inplace.location", "created-components");
    set_kv(world, "inplace.bom_structure", "Purchased");
    set_flag(world, "inplace.plane_constraint", true);
    set_kv(world, "inplace.saved_part_name", "Part1");
}

#[given("the generated part name is displayed")]
fn given_generated_part_name_displayed(world: &mut BddWorld) {
    assert!(
        get_kv(world, "inplace.new_name")
            .unwrap_or("")
            .starts_with("Part")
    );
}

#[given("Default BOM Structure is Purchased")]
fn given_default_bom_purchased(world: &mut BddWorld) {
    assert_eq!(get_kv(world, "inplace.bom_structure"), Some("Purchased"));
}

#[given("Constrain sketch plane to selected face or plane is checked")]
#[given("the plane constraint option is checked")]
fn given_plane_constraint_checked(world: &mut BddWorld) {
    assert!(get_flag(world, "inplace.plane_constraint"));
}

#[given(
    "the user expands Origin, opens Create, selects the native metric sheet-metal template, sets the component file location to the writable directory and checks the plane-constraint option"
)]
fn given_open_sheet_metal_checked(world: &mut BddWorld) {
    open_create_dialog(world);
    set_kv(world, "inplace.template", "Metric/Sheet Metal (mm).opd");
    set_kv(world, "inplace.location", "created-components");
    set_flag(world, "inplace.plane_constraint", true);
}

#[given("the Create In-Place Component dialog has the sheet-metal part template selected")]
fn given_sheet_metal_selected(world: &mut BddWorld) {
    assert!(
        get_kv(world, "inplace.template")
            .unwrap_or("")
            .contains("Sheet Metal")
    );
}

#[given(
    "the user opens Create, selects the native metric sheet-metal template and sets the component file location to the writable directory"
)]
fn given_open_sheet_metal_and_location(world: &mut BddWorld) {
    open_create_dialog(world);
    set_kv(world, "inplace.template", "Metric/Sheet Metal (mm).opd");
    set_kv(world, "inplace.location", "created-components");
}

#[given(
    "the user checks the plane-constraint option, creates a uniquely named sheet-metal component on the assembly XY plane and chooses Return"
)]
fn given_create_sheet_metal_and_return(world: &mut BddWorld) {
    set_flag(world, "inplace.plane_constraint", true);
    set_kv(world, "inplace.new_name", "SheetMetalPart");
    world.assembly.active_dialog = None;
    pick_assembly_xy_plane(world);
    choose_return(world);
}

#[given("the MCAD Software has an assembly with a newly created in-place sheet-metal occurrence")]
fn given_has_sheet_metal_occurrence(world: &mut BddWorld) {
    assert!(!world.assembly.occurrence_names.is_empty());
}

#[given("I have returned to the parent assembly")]
fn given_returned_to_parent(world: &mut BddWorld) {
    assert!(!get_flag(world, "inplace.editing_active"));
}
