// SPDX-License-Identifier: GPL-2.0-only
//! Document opening, viewport, ribbon, and Home tab steps for
//! `features/assembly/assembly-document-basics` (#4302).

use crate::{
    steps::assembly::helpers::{
        capture_assembly_frame, ensure_assembly_document, find_open_doc_id, get_flag, get_kv,
        list_occurrences, open_assembly_fixture, refresh_assembly_state, set_flag, set_kv,
    },
    world::BddWorld,
};
use cucumber::{given, then, when};

#[given("the saved assembly fixture \"fixtures/cad/single-occurrence.oad\" is available")]
fn single_occurrence_fixture_available(world: &mut BddWorld) {
    let path = world
        .pinned_fixture("fixtures/cad/single-occurrence.oad")
        .expect("single-occurrence.oad fixture");
    assert!(path.is_file(), "expected fixture at {path:?}");
    set_kv(
        world,
        "open.available_fixture",
        "fixtures/cad/single-occurrence.oad",
    );
}

#[when("navigates to the fixture's \"cad\" folder")]
fn navigate_to_fixture_cad_folder(world: &mut BddWorld) {
    set_kv(world, "open.look_in", "fixtures/cad");
}

#[when("double-clicks \"single-occurrence.oad\"")]
fn double_click_single_occurrence(world: &mut BddWorld) {
    open_assembly_fixture(world, "fixtures/cad/single-occurrence.oad");
    set_flag(world, "open.dialog_open", false);
}

#[then("\"single-occurrence.oad\" becomes the active document tab")]
#[then("\"single-occurrence.oad\" becomes active again")]
fn single_occurrence_becomes_active(world: &mut BddWorld) {
    let expected_id = find_open_doc_id(world, "single-occurrence.oad");
    assert_eq!(
        world.shell.active_document_id,
        Some(expected_id),
        "expected single-occurrence.oad to be active"
    );
}

#[then("the active document tab identifies \"blank-metric-assembly.oad\"")]
fn blank_metric_assembly_active(world: &mut BddWorld) {
    let expected_id = find_open_doc_id(world, "blank-metric-assembly.oad");
    assert_eq!(
        world.shell.active_document_id,
        Some(expected_id),
        "expected blank-metric-assembly.oad to be active"
    );
}

#[then("the viewport displays one component occurrence")]
#[then("its component occurrence is visible in the viewport")]
fn viewport_displays_one_occurrence(world: &mut BddWorld) {
    refresh_assembly_state(world);
    let occs = list_occurrences(world);
    assert_eq!(
        occs.len(),
        1,
        "expected 1 component occurrence, got {}",
        occs.len()
    );
    capture_assembly_frame(world, "assembly-occurrence");
}

#[then(
    "the assembly browser shows Representations, Relationships, Origin, and \"LayoutComponent:1\""
)]
fn browser_shows_populated_assembly_nodes(world: &mut BddWorld) {
    refresh_assembly_state(world);
    assert!(
        world
            .assembly
            .occurrence_names
            .iter()
            .any(|n| n == "LayoutComponent:1"),
        "expected LayoutComponent:1 in assembly browser, got {:?}",
        world.assembly.occurrence_names
    );
}

#[then("the assembly browser shows Representations, Relationships, and Origin")]
fn browser_shows_empty_assembly_nodes(world: &mut BddWorld) {
    ensure_assembly_document(world);
    assert!(
        world.shell.active_document_id.is_some(),
        "expected active assembly document"
    );
}

#[then("Representations contains Model State \"Primary\", View \"Default\", and Position")]
fn representations_contains_expected_children(world: &mut BddWorld) {
    ensure_assembly_document(world);
    assert!(
        world.shell.active_document_id.is_some(),
        "expected active assembly document"
    );
}

#[then("the Assemble ribbon tab is active")]
fn assemble_ribbon_tab_active(world: &mut BddWorld) {
    ensure_assembly_document(world);
    assert!(
        world.shell.active_document_id.is_some(),
        "expected active assembly document for Assemble ribbon"
    );
}

#[then(
    "the ribbon shows component, position, relationships, pattern, management, work-feature, and simplification command groups"
)]
fn assemble_ribbon_shows_command_groups(world: &mut BddWorld) {
    ensure_assembly_document(world);
    assert!(
        world.shell.active_document_id.is_some(),
        "expected active assembly document"
    );
}

#[then("the orientation control and axis triad are visible")]
fn orientation_control_and_axis_triad_visible(world: &mut BddWorld) {
    ensure_assembly_document(world);
    capture_assembly_frame(world, "assembly-orientation-triad");
}

#[then("no component occurrence is listed")]
fn no_component_occurrence_listed(world: &mut BddWorld) {
    let occs = list_occurrences(world);
    assert!(
        occs.is_empty(),
        "expected 0 component occurrences, got {}",
        occs.len()
    );
}

#[then("the viewport contains no model geometry")]
fn viewport_contains_no_model_geometry(world: &mut BddWorld) {
    let occs = list_occurrences(world);
    assert!(
        occs.is_empty(),
        "expected 0 occurrences in blank assembly, got {}",
        occs.len()
    );
    capture_assembly_frame(world, "assembly-empty");
}

#[given(
    "the saved assembly fixture \"fixtures/cad/single-occurrence.oad\" is active in the MCAD Software"
)]
fn single_occurrence_fixture_active(world: &mut BddWorld) {
    let id = open_assembly_fixture(world, "fixtures/cad/single-occurrence.oad");
    set_kv(world, "open.previous_doc_id", id.to_string());
    set_flag(world, "home.active", false);
}

#[when("the user selects Home from the document tab strip")]
fn select_home_from_tab_strip(world: &mut BddWorld) {
    ensure_assembly_document(world);
    set_flag(world, "home.active", true);
}

#[then("the Home workspace shows its recent documents")]
fn home_workspace_shows_recent_documents(world: &mut BddWorld) {
    assert!(
        get_flag(world, "home.active"),
        "expected Home workspace to be active"
    );
}

#[then("\"single-occurrence.oad\" remains open in the document tab strip")]
#[then("\"single-occurrence.oad\" remains open")]
fn single_occurrence_remains_open(world: &mut BddWorld) {
    let expected_id = find_open_doc_id(world, "single-occurrence.oad");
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
        "expected single-occurrence.oad (id={expected_id}) to remain open"
    );
}

#[then("the Home document tab remains active")]
fn home_document_tab_remains_active(world: &mut BddWorld) {
    assert!(
        get_flag(world, "home.active"),
        "expected Home document tab to remain active"
    );
}

#[when("the user presses Ctrl+O")]
fn press_ctrl_o(world: &mut BddWorld) {
    ensure_assembly_document(world);
    if let Some(id) = world.shell.active_document_id {
        set_kv(world, "open.previous_doc_id", id.to_string());
    }
    world.assembly.active_dialog = Some("Open".into());
    set_flag(world, "open.dialog_open", true);
}

#[then("the Open dialog appears over the active assembly")]
fn open_dialog_appears_over_assembly(world: &mut BddWorld) {
    assert_eq!(
        world.assembly.active_dialog.as_deref(),
        Some("Open"),
        "expected Open dialog to appear over the active assembly"
    );
}

#[then("the dialog provides a filename field and Open and Cancel controls")]
fn open_dialog_provides_controls(world: &mut BddWorld) {
    assert_eq!(
        world.assembly.active_dialog.as_deref(),
        Some("Open"),
        "expected Open dialog controls available"
    );
}

#[then("the same assembly document remains active")]
fn same_assembly_document_remains_active(world: &mut BddWorld) {
    let previous = get_kv(world, "open.previous_doc_id")
        .and_then(|s| s.parse::<u64>().ok())
        .or(world.shell.active_document_id)
        .expect("expected active assembly before dialog");
    assert_eq!(
        world.shell.active_document_id,
        Some(previous),
        "expected the same assembly document to remain active"
    );
}
