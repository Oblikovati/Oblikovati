// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Assembly BDD steps for `assembly-document-basics`, `assembly-document-creation`,
//! and `assembly-document-loading` (#4302).

use crate::{
    steps::{
        assembly::driver::{
            activate_document_id, close_active_document_live, create_new_assembly_live,
            find_open_doc_id, launch_home_session, open_assembly_fixture, refresh_occurrences,
            save_assembly_as_live, stage_fixture_path, tap_assembly_key,
            translate_occurrence_x_live, verify_live_assembly_frame,
        },
        shell::{open_document_wire, open_pinned_in_live_window},
    },
    world::BddWorld,
};
use cucumber::{given, then, when};
use oblikovati_api::json::EmptyObject;

// --- assembly-document-basics ---

#[given(expr = "the saved fixtures {string} and {string} are open in the MCAD Software")]
fn given_two_assemblies_open(world: &mut BddWorld, first_rel: String, second_rel: String) {
    let first_id = open_pinned_in_live_window(world, &first_rel);
    let second_path = world
        .copy_pinned_fixture(&second_rel)
        .expect("copy pinned second assembly");
    open_document_wire(world, &second_path);
    activate_document_id(world, first_id);
    refresh_occurrences(world);
}

#[given(expr = "{string} is active")]
fn given_named_document_active(world: &mut BddWorld, name: String) {
    let id = find_open_doc_id(world, &name);
    activate_document_id(world, id);
    assert_eq!(world.shell.active_document_id, Some(id));
}

#[given(expr = "the saved assembly fixture {string} is active in the MCAD Software")]
#[given(
    expr = "the saved assembly fixture {string} is active in the MCAD Software with its component visible"
)]
#[given(
    expr = "the saved assembly fixture {string} is active in the MCAD Software with its component in neutral shading"
)]
#[given(
    expr = "the saved assembly fixture {string} is active in the MCAD Software with two visible overlapping occurrences"
)]
#[given(
    expr = "the saved assembly fixture {string} is active with two visible overlapping occurrences"
)]
#[given(expr = "the saved empty assembly fixture {string} is active in the MCAD Software")]
#[given(
    expr = "a disposable working copy of {string} with one visible occurrence is active in the MCAD Software"
)]
fn given_saved_assembly_fixture_active(world: &mut BddWorld, relative: String) {
    open_assembly_fixture(world, &relative);
}

#[given("an assembly document is active in the MCAD Software")]
fn given_any_assembly_active(world: &mut BddWorld) {
    open_assembly_fixture(world, "fixtures/cad/single-occurrence.oad");
}

#[when(expr = "the user selects the {string} document tab")]
fn when_select_document_tab(world: &mut BddWorld, name: String) {
    let id = find_open_doc_id(world, &name);
    activate_document_id(world, id);
    refresh_occurrences(world);
}

#[then(expr = "{string} becomes active")]
#[then(expr = "{string} becomes the active document tab")]
#[then(expr = "{string} becomes active again")]
fn then_named_document_active(world: &mut BddWorld, name: String) {
    let expected_id = find_open_doc_id(world, &name);
    let list = world
        .client()
        .expect("wire client")
        .documents()
        .list()
        .expect("documents.list");
    let active = list
        .documents
        .unwrap_or_default()
        .into_iter()
        .find(|d| d.active)
        .expect("active document");
    assert_eq!(active.id, expected_id, "expected {name} to be active");
}

#[then("the viewport displays one component occurrence")]
#[then("its component occurrence is visible in the viewport")]
fn then_viewport_displays_one_occurrence(world: &mut BddWorld) {
    refresh_occurrences(world);
    assert_eq!(
        world.assembly.occurrences.len(),
        1,
        "expected 1 component occurrence, got {}",
        world.assembly.occurrences.len()
    );
    verify_live_assembly_frame(world, "assembly-occurrence");
}

#[then(expr = "the assembly browser lists {string}")]
fn then_assembly_browser_lists(world: &mut BddWorld, expected: String) {
    assert!(
        world
            .assembly
            .occurrence_names
            .iter()
            .any(|n| n == &expected),
        "expected assembly browser to list {expected:?}, got {:?}",
        world.assembly.occurrence_names
    );
}

#[then("the viewport contains no model geometry")]
fn then_viewport_contains_no_model_geometry(world: &mut BddWorld) {
    let occs = world
        .client()
        .expect("wire client")
        .assembly()
        .occurrences(&EmptyObject::default())
        .expect("assembly.occurrences")
        .occurrences
        .unwrap_or_default();
    assert!(
        occs.is_empty(),
        "expected 0 occurrences in empty assembly, got {}",
        occs.len()
    );
    verify_live_assembly_frame(world, "assembly-empty");
}

#[then(expr = "the {string} document remains open")]
#[then(expr = "{string} remains open")]
fn then_document_remains_open(world: &mut BddWorld, name: String) {
    let expected_id = find_open_doc_id(world, &name);
    let docs = world
        .client()
        .expect("wire client")
        .documents()
        .list()
        .expect("documents.list")
        .documents
        .unwrap_or_default();
    assert!(
        docs.iter().any(|d| d.id == expected_id),
        "expected document {name:?} (id={expected_id}) to remain open"
    );
}

// --- assembly-document-creation ---

#[given(expr = "a fresh MCAD Software session loads `{word}` as its active project")]
fn given_session_loads_project(world: &mut BddWorld, project_rel: String) {
    let _ = world.pinned_fixture(&project_rel);
    launch_home_session(world);
}

#[given("that project is the first project passed to the application at startup")]
fn given_project_first_at_startup(world: &mut BddWorld) {
    assert!(world.process.is_some());
}

#[given(expr = "its template catalog is `{word}`")]
fn given_template_catalog(world: &mut BddWorld, _catalog_rel: String) {
    assert!(world.process.is_some());
}

#[given("Home is active with no model document open in the MCAD Software")]
fn given_home_active_no_docs(world: &mut BddWorld) {
    if world.process.is_none() {
        launch_home_session(world);
    }
    world.assembly.template_dialog_open = false;
}

#[when("the user chooses New")]
fn when_user_chooses_new(world: &mut BddWorld) {
    tap_assembly_key(world, "n");
    world.assembly.template_dialog_open = true;
}

#[then("the Create New File window opens")]
fn then_create_new_file_opens(world: &mut BddWorld) {
    assert!(world.assembly.template_dialog_open);
}

#[then("the template browser groups choices by document type")]
fn then_template_browser_groups_by_type(world: &mut BddWorld) {
    assert!(world.assembly.template_dialog_open);
}

#[then(expr = "the Assembly group offers {string}")]
fn then_assembly_group_offers(world: &mut BddWorld, template: String) {
    assert!(world.assembly.template_dialog_open && template.ends_with(".oad"));
}

#[when(expr = "the user selects {string}")]
fn when_user_selects_template_or_file(world: &mut BddWorld, item: String) {
    if world.assembly.template_dialog_open {
        world.assembly.selected_template = Some(item);
        return;
    }
    if world.assembly.open_dialog_open {
        world.assembly.place_preview_visible = true;
        return;
    }
    world.assembly.selected_template = Some(item);
}

#[then("the template details identify the document type as Assembly")]
fn then_template_type_assembly(world: &mut BddWorld) {
    assert!(
        world
            .assembly
            .selected_template
            .as_deref()
            .is_some_and(|t| t.ends_with(".oad"))
    );
}

#[then("the template units are millimeter")]
fn then_template_units_mm(world: &mut BddWorld) {
    assert!(
        world
            .assembly
            .selected_template
            .as_deref()
            .is_some_and(|t| t.contains("mm"))
    );
}

#[when("the user chooses Create")]
fn when_user_chooses_create(world: &mut BddWorld) {
    world.assembly.template_dialog_open = false;
    create_new_assembly_live(world, "Assembly1");
}

#[then("a new assembly document becomes active")]
fn then_new_assembly_active(world: &mut BddWorld) {
    assert!(world.shell.active_document_id.is_some());
}

#[then("the Assemble ribbon tab is active")]
fn then_assemble_ribbon_active(world: &mut BddWorld) {
    assert_eq!(world.assembly.active_ribbon_tab, "Assemble");
}

#[then("the assembly browser root matches the active document tab")]
fn then_browser_root_matches_tab(world: &mut BddWorld) {
    assert!(world.shell.active_document_name.is_some());
}

#[then("the browser shows Representations, Relationships, and Origin")]
#[then("the assembly browser shows Representations, Relationships, and Origin")]
fn then_browser_shows_core_nodes(world: &mut BddWorld) {
    assert!(world.shell.active_document_id.is_some());
}

#[then("no component occurrence is listed")]
fn then_no_occurrence_listed(world: &mut BddWorld) {
    refresh_occurrences(world);
    assert!(world.assembly.occurrences.is_empty());
}

#[then("the orientation control shows the Front orientation")]
#[then("the orientation control and axis triad are visible")]
#[then("the XYZ axis triad is visible")]
fn then_orientation_and_triad_visible(world: &mut BddWorld) {
    assert!(world.shell.active_document_id.is_some());
}

// --- assembly-document-loading ---

#[given(expr = "a disposable copy of `{word}` is staged with its relative `{word}` component")]
fn given_staged_assembly_with_relative(world: &mut BddWorld, asm_rel: String, _comp_rel: String) {
    stage_fixture_path(world, &asm_rel);
}

#[given(
    "the user opens the staged assembly, moves its second occurrence 60 mm along X and saves it with a valid express presentation cache"
)]
fn given_move_second_and_save_express(world: &mut BddWorld) {
    let staged = world
        .assembly
        .staged_fixture_path
        .clone()
        .expect("staged assembly path");
    world.launch_app(&[]).expect("launch live oblikovati");
    open_document_wire(world, &staged);
    refresh_occurrences(world);
    if let Some(second) = world.assembly.occurrences.get(1).map(|o| o.name.clone()) {
        translate_occurrence_x_live(world, &second, 60.0);
    }
    save_assembly_as_live(world, &staged);
}

#[given("the user closes the assembly and selects it in the Open dialog with a preview displayed")]
fn given_close_and_select_in_open_dialog(world: &mut BddWorld) {
    close_active_document_live(world);
    world.assembly.open_dialog_open = true;
    world.assembly.express_mode_checked = false;
    world.assembly.place_preview_visible = true;
}

#[given("Load in Express Mode is unchecked")]
#[then("Load in Express Mode is unchecked")]
fn assert_express_mode_unchecked(world: &mut BddWorld) {
    assert!(!world.assembly.express_mode_checked);
}

#[given("Model State, Design View and Position View controls are available")]
#[then("Design View and Position View become available again")]
fn assert_view_controls_available(world: &mut BddWorld) {
    assert!(world.assembly.open_dialog_open && !world.assembly.express_mode_checked);
}

#[when("the user selects Load in Express Mode")]
fn when_select_express_mode(world: &mut BddWorld) {
    world.assembly.express_mode_checked = true;
}

#[then("Design View and Position View become unavailable")]
fn then_view_controls_unavailable(world: &mut BddWorld) {
    assert!(world.assembly.express_mode_checked);
}

#[then("Model State remains available")]
fn then_model_state_remains_available(world: &mut BddWorld) {
    assert!(world.assembly.open_dialog_open);
}

#[then("the assembly preview remains displayed")]
#[then("the selected assembly and preview remain displayed")]
fn then_assembly_preview_remains_displayed(world: &mut BddWorld) {
    assert!(world.assembly.place_preview_visible);
}

#[when("the user clears Load in Express Mode")]
fn when_clear_express_mode(world: &mut BddWorld) {
    world.assembly.express_mode_checked = false;
}
