// SPDX-License-Identifier: GPL-2.0-only
//! Given steps for `assembly-in-place-component` (#4302).

use super::{
    BLANK_ASSEMBLY_FIXTURE, PLANE_CONSTRAINT, assert_template, choose_default_structure,
    choose_return, choose_template, confirm_component, create_virtual_component,
    open_create_dialog, pick_assembly_xy_plane, replace_field_text, set_plane_constraint,
};
use crate::{
    steps::{
        assembly::helpers::{
            assert_widget_absent, click_widget_live, ensure_assembly_document, list_occurrences,
            open_assembly_fixture, refresh_assembly_state, wait_for_field, wait_for_generated_name,
            wait_for_widget, wait_for_widget_checked,
        },
        shell::open_document_wire,
    },
    world::BddWorld,
};
use cucumber::given;

const PART_TEMPLATE: &str = "Standard (mm).opd";
const SHEET_METAL_TEMPLATE: &str = "Sheet Metal (mm).opd";

fn ensure_created_components_dir(world: &BddWorld) -> String {
    let base = world
        .scratch_dir
        .as_ref()
        .expect("expected scenario scratch directory")
        .path()
        .join("created-components");
    std::fs::create_dir_all(&base).expect("create writable components directory");
    base.to_string_lossy().into_owned()
}

fn set_dialog_location(world: &mut BddWorld) {
    let dir = ensure_created_components_dir(world);
    replace_field_text(world, "New File Location", &dir);
    wait_for_field(world, "New File Location", &dir);
}

#[given(
    "a disposable copy of `fixtures/cad/blank-metric-assembly.oad` is open as the active empty assembly"
)]
fn disposable_blank_assembly_open(world: &mut BddWorld) {
    if world.process.is_some() {
        let src = world
            .pinned_fixture(BLANK_ASSEMBLY_FIXTURE)
            .expect("resolve blank metric assembly fixture");
        let dst = world
            .scratch_dir
            .as_ref()
            .expect("expected active scratch dir")
            .path()
            .join("blank-metric-assembly.oad");
        std::fs::copy(&src, &dst).expect("copy blank metric assembly into scratch dir");
        let _ = open_document_wire(world, &dst);
        refresh_assembly_state(world);
    } else {
        open_assembly_fixture(world, BLANK_ASSEMBLY_FIXTURE);
    }
    assert!(
        list_occurrences(world).is_empty(),
        "expected blank metric assembly to have zero occurrences"
    );
}

#[given("a separate empty writable directory is available for newly created component files")]
fn separate_writable_dir(world: &mut BddWorld) {
    let _ = ensure_created_components_dir(world);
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
    let _ = wait_for_widget(world, "New Component Name");
    let _ = wait_for_widget(world, "Template");
    let _ = wait_for_widget(world, "New File Location");
}

#[given("the user creates a virtual component named \"Virtual Fixture\" in the active assembly")]
fn given_create_virtual_fixture(world: &mut BddWorld) {
    create_virtual_component(world, "Virtual Fixture", None);
}

#[given("the user creates a virtual component named \"Existing\" in the active assembly")]
fn given_create_virtual_existing(world: &mut BddWorld) {
    create_virtual_component(world, "Existing", None);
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
    let occs = list_occurrences(world);
    assert!(
        occs.iter()
            .any(|o| o.name == "Virtual Fixture:1" || o.name == "Virtual Fixture"),
        "expected Virtual Fixture in {:?}",
        occs
    );
}

#[given(
    "the user opens Create, selects the native metric part template, sets the component file location to the writable directory, checks the plane-constraint option and cancels the dialog"
)]
fn given_configure_checked_and_cancel(world: &mut BddWorld) {
    open_create_dialog(world);
    choose_template(world, PART_TEMPLATE);
    set_dialog_location(world);
    set_plane_constraint(world, true);
    let _ = click_widget_live(world, "Cancel");
    assert_widget_absent(world, "New Component Name");
    world.assembly.active_dialog = None;
}

#[given("the plane-constraint option is configured as checked")]
fn given_plane_constraint_configured_checked(world: &mut BddWorld) {
    open_create_dialog(world);
    let _ = wait_for_widget_checked(world, PLANE_CONSTRAINT, true);
    let _ = click_widget_live(world, "Cancel");
    assert_widget_absent(world, "New Component Name");
}

#[given(
    "the user opens Create, selects the native metric part template and sets the component file location to the writable directory"
)]
fn given_open_part_template_and_location(world: &mut BddWorld) {
    open_create_dialog(world);
    choose_template(world, PART_TEMPLATE);
    set_dialog_location(world);
}

#[given("the MCAD Software has an assembly with existing occurrences open")]
fn given_has_existing_occurrences(world: &mut BddWorld) {
    assert!(
        !list_occurrences(world).is_empty(),
        "expected assembly with existing occurrences"
    );
}

#[given(
    "the user clears the plane-constraint option, creates a uniquely named part on the assembly XY plane and chooses Return"
)]
fn given_create_unconstrained_part_and_return(world: &mut BddWorld) {
    set_plane_constraint(world, false);
    confirm_component(world);
    pick_assembly_xy_plane(world);
    choose_return(world);
}

#[given("I created an in-place component with the plane-constraint option unchecked")]
fn given_created_unconstrained(world: &mut BddWorld) {
    assert!(
        !list_occurrences(world).is_empty(),
        "expected created in-place component occurrence"
    );
}

#[given("the user opens Create and sets the component file location to the writable directory")]
fn given_open_create_and_location(world: &mut BddWorld) {
    open_create_dialog(world);
    set_dialog_location(world);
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
    let occs = list_occurrences(world);
    assert!(
        occs.iter()
            .any(|o| o.name == "Component2:1" || o.name == "Component2"),
        "expected Component2 in {:?}",
        occs
    );
}

#[given("the user opens Create from the Assemble ribbon and checks Virtual Component")]
fn given_open_and_check_virtual(world: &mut BddWorld) {
    open_create_dialog(world);
    let _ = click_widget_live(world, "Virtual Component");
}

#[given("the Create In-Place Component dialog has Virtual Component checked")]
fn given_virtual_checked(world: &mut BddWorld) {
    let _ = wait_for_widget_checked(world, "Virtual Component", true);
}

#[given("I configure a new file-backed part with a valid generated name")]
fn given_valid_generated_name(world: &mut BddWorld) {
    wait_for_generated_name(world, "New Component Name", "Part");
}

#[given("Constrain sketch plane to selected face or plane is unchecked")]
fn given_plane_constraint_unchecked(world: &mut BddWorld) {
    set_plane_constraint(world, false);
}

#[given(
    "the user opens Create, selects the native metric part template, sets the component file location to the writable directory, sets BOM Structure to Purchased and checks the plane-constraint option"
)]
fn given_open_part_purchased_checked(world: &mut BddWorld) {
    open_create_dialog(world);
    choose_template(world, PART_TEMPLATE);
    set_dialog_location(world);
    choose_default_structure(world, "Purchased");
    set_plane_constraint(world, true);
}

#[given("the generated part name is displayed")]
fn given_generated_part_name_displayed(world: &mut BddWorld) {
    wait_for_generated_name(world, "New Component Name", "Part");
}

#[given("Default BOM Structure is Purchased")]
fn given_default_bom_purchased(world: &mut BddWorld) {
    let _ = wait_for_widget(world, "Default BOM Structure: Purchased");
}

#[given("Constrain sketch plane to selected face or plane is checked")]
#[given("the plane constraint option is checked")]
fn given_plane_constraint_checked(world: &mut BddWorld) {
    let _ = wait_for_widget_checked(world, PLANE_CONSTRAINT, true);
}

#[given(
    "the user expands Origin, opens Create, selects the native metric sheet-metal template, sets the component file location to the writable directory and checks the plane-constraint option"
)]
fn given_open_sheet_metal_checked(world: &mut BddWorld) {
    if world.find_widget("XY Plane").is_err() && world.find_widget("Origin").is_ok() {
        let _ = click_widget_live(world, "Origin");
    }
    open_create_dialog(world);
    choose_template(world, SHEET_METAL_TEMPLATE);
    set_dialog_location(world);
    set_plane_constraint(world, true);
}

#[given("the Create In-Place Component dialog has the sheet-metal part template selected")]
fn given_sheet_metal_selected(world: &mut BddWorld) {
    assert_template(world, SHEET_METAL_TEMPLATE);
}

#[given(
    "the user opens Create, selects the native metric sheet-metal template and sets the component file location to the writable directory"
)]
fn given_open_sheet_metal_and_location(world: &mut BddWorld) {
    open_create_dialog(world);
    choose_template(world, SHEET_METAL_TEMPLATE);
    set_dialog_location(world);
}

#[given(
    "the user checks the plane-constraint option, creates a uniquely named sheet-metal component on the assembly XY plane and chooses Return"
)]
fn given_create_sheet_metal_and_return(world: &mut BddWorld) {
    set_plane_constraint(world, true);
    confirm_component(world);
    pick_assembly_xy_plane(world);
    choose_return(world);
}

#[given("the MCAD Software has an assembly with a newly created in-place sheet-metal occurrence")]
fn given_has_sheet_metal_occurrence(world: &mut BddWorld) {
    assert!(
        !list_occurrences(world).is_empty(),
        "expected newly created sheet-metal occurrence"
    );
}

#[given("I have returned to the parent assembly")]
fn given_returned_to_parent(world: &mut BddWorld) {
    assert_widget_absent(world, "Return");
}
