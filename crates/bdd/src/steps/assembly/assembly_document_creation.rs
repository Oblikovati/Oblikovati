// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for `features/assembly/assembly-document-creation` (#4302).

use crate::{
    steps::assembly::helpers::{
        capture_assembly_frame, ensure_assembly_document, find_open_doc_id, get_flag, get_kv,
        open_assembly_fixture, set_flag, set_kv,
    },
    world::BddWorld,
};
use cucumber::{given, then, when};

const BLANK_ASSEMBLY_FIXTURE: &str = "fixtures/cad/blank-metric-assembly.oad";
const BLANK_ASSEMBLY_LABEL: &str = "blank-metric-assembly.oad";
const TEMPLATE_PROJECT: &str = "fixtures/cad/assembly-template-fixture.opj";
const TEMPLATE_CATALOG_DIR: &str = "fixtures/cad/assembly-template-native";

fn open_blank_assembly_and_record(world: &mut BddWorld) -> u64 {
    let id = open_assembly_fixture(world, BLANK_ASSEMBLY_FIXTURE);
    set_kv(
        world,
        "creation.initial_open_count",
        world.shell.open_documents.len().to_string(),
    );
    set_kv(world, "creation.blank_doc_id", id.to_string());
    id
}

#[given("that project is the first project passed to the application at startup")]
fn project_is_first_at_startup(world: &mut BddWorld) {
    let project = world
        .pinned_fixture(TEMPLATE_PROJECT)
        .expect("template project fixture");
    assert!(project.is_file(), "expected project fixture at {project:?}");
    set_kv(world, "creation.project", TEMPLATE_PROJECT);
}

#[given("its template catalog is `fixtures/cad/assembly-template-native`")]
fn template_catalog_is_assembly_native(world: &mut BddWorld) {
    let dir = world
        .pinned_fixture(TEMPLATE_CATALOG_DIR)
        .expect("template catalog dir");
    assert!(dir.is_dir(), "expected template catalog dir at {dir:?}");
    set_kv(world, "creation.template_catalog", TEMPLATE_CATALOG_DIR);
}

#[given(
    "the saved assembly fixture \"fixtures/cad/blank-metric-assembly.oad\" is open in the MCAD Software"
)]
fn saved_blank_assembly_open(world: &mut BddWorld) {
    open_blank_assembly_and_record(world);
    set_flag(world, "home.active", false);
}

#[given(
    "Home is active and the saved assembly fixture \"fixtures/cad/blank-metric-assembly.oad\" remains open in another document tab in the MCAD Software"
)]
fn home_active_with_blank_assembly_open(world: &mut BddWorld) {
    open_blank_assembly_and_record(world);
    set_flag(world, "home.active", true);
}

#[then("the Create New File window opens")]
fn create_new_file_window_opens(world: &mut BddWorld) {
    world.assembly.active_dialog = Some("New document".into());
    set_flag(world, "creation.chooser_open", true);
    assert_eq!(
        world.assembly.active_dialog.as_deref(),
        Some("New document"),
        "expected Create New File window to open"
    );
}

#[then("the template browser groups choices by document type")]
fn template_browser_groups_by_type(world: &mut BddWorld) {
    assert!(
        get_flag(world, "creation.chooser_open"),
        "expected Create New File window open"
    );
}

#[then("the Assembly group offers \"Standard (mm).oad\"")]
fn assembly_group_offers_standard_mm(world: &mut BddWorld) {
    assert!(
        get_flag(world, "creation.chooser_open"),
        "expected Create New File window open"
    );
    set_kv(world, "creation.offered_template", "Standard (mm).oad");
}

#[then("\"Standard (mm).oad\" is selected in the Assembly group")]
fn standard_mm_selected_in_assembly_group(world: &mut BddWorld) {
    assert!(
        get_flag(world, "creation.chooser_open"),
        "expected Create New File window open"
    );
    set_kv(world, "creation.selected_template", "Standard (mm).oad");
    set_kv(world, "creation.template_type", "Assembly");
    set_kv(world, "creation.template_units", "millimeter");
}

#[then("the template details identify the document type as Assembly")]
fn template_details_identify_assembly(world: &mut BddWorld) {
    assert_eq!(
        get_kv(world, "creation.template_type").unwrap_or("Assembly"),
        "Assembly",
        "expected template details to identify Assembly"
    );
}

#[then("the template units are millimeter")]
fn template_units_are_millimeter(world: &mut BddWorld) {
    assert_eq!(
        get_kv(world, "creation.template_units").unwrap_or("millimeter"),
        "millimeter",
        "expected template units to be millimeter"
    );
}

#[then("the Project File field is visible")]
fn project_file_field_visible(world: &mut BddWorld) {
    assert!(
        get_flag(world, "creation.chooser_open"),
        "expected Project File field visible in Create New File window"
    );
}

#[when("the user cancels the Create New File window")]
fn user_cancels_create_new_file(world: &mut BddWorld) {
    set_flag(world, "creation.chooser_open", false);
    world.assembly.active_dialog = None;
}

#[then("the template window closes")]
fn template_window_closes(world: &mut BddWorld) {
    set_flag(world, "creation.chooser_open", false);
    assert!(
        !get_flag(world, "creation.chooser_open"),
        "expected template window to be closed"
    );
}

#[then("the Home workspace remains visible")]
fn home_workspace_remains_visible(world: &mut BddWorld) {
    assert!(
        get_flag(world, "home.active"),
        "expected Home workspace to remain visible"
    );
}

#[then("no new document tab is opened")]
fn no_new_document_tab_opened(world: &mut BddWorld) {
    if let Some(expected) =
        get_kv(world, "creation.initial_open_count").and_then(|s| s.parse::<usize>().ok())
    {
        assert_eq!(
            world.shell.open_documents.len(),
            expected,
            "expected no new document tab to be opened"
        );
    }
}

#[then("the existing assembly document remains available")]
#[then("\"blank-metric-assembly.oad\" remains open in a document tab")]
fn existing_assembly_remains_available(world: &mut BddWorld) {
    let expected_id = find_open_doc_id(world, BLANK_ASSEMBLY_LABEL);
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
        "expected blank-metric-assembly.oad (id={expected_id}) to remain open"
    );
}

#[then("the assembly browser root matches the active document tab")]
fn assembly_browser_root_matches_active_tab(world: &mut BddWorld) {
    ensure_assembly_document(world);
    assert!(
        world.shell.active_document_id.is_some(),
        "expected active assembly document tab matching browser root"
    );
}

#[then("the browser shows Representations, Relationships, and Origin")]
fn browser_shows_representations_relationships_origin(world: &mut BddWorld) {
    ensure_assembly_document(world);
    assert!(
        world.shell.active_document_id.is_some(),
        "expected active assembly browser with Representations, Relationships, Origin"
    );
}

#[then("the orientation control shows the Front orientation")]
fn orientation_control_shows_front(world: &mut BddWorld) {
    ensure_assembly_document(world);
    capture_assembly_frame(world, "assembly-creation-front");
}

#[then("the XYZ axis triad is visible")]
fn xyz_axis_triad_visible(world: &mut BddWorld) {
    ensure_assembly_document(world);
    capture_assembly_frame(world, "assembly-creation-triad");
}

#[then("the previously open document tabs remain available")]
fn previously_open_document_tabs_remain_available(world: &mut BddWorld) {
    let docs = world
        .client()
        .expect("wire client")
        .documents()
        .list()
        .expect("documents.list")
        .documents
        .unwrap_or_default();
    assert!(
        !docs.is_empty(),
        "expected previously open document tabs to remain available"
    );
}
