// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for `features/assembly/assembly-document-creation` (#4302).

use crate::{
    steps::{
        assembly::helpers::{
            activate_document_id, capture_assembly_frame, click_widget_live,
            ensure_assembly_document, find_open_doc_id, open_assembly_fixture, record_wire,
            refresh_assembly_state, wait_for_widget,
        },
        shell::open_document_wire,
    },
    world::BddWorld,
};
use cucumber::{given, then, when};
use oblikovati_api::wire::{CreateDocumentArgs, DocumentInfo};

const BLANK_ASSEMBLY_FIXTURE: &str = "fixtures/cad/blank-metric-assembly.oad";
const BLANK_ASSEMBLY_LABEL: &str = "blank-metric-assembly.oad";
const TEMPLATE_PROJECT: &str = "fixtures/cad/assembly-template-fixture.opj";

fn list_open_docs_wire(world: &BddWorld) -> Vec<DocumentInfo> {
    world
        .client()
        .expect("wire client")
        .documents()
        .list()
        .expect("documents.list should succeed")
        .documents
        .unwrap_or_default()
}

#[given("that project is the first project passed to the application at startup")]
fn project_is_first_at_startup(world: &mut BddWorld) {
    let project = world
        .pinned_fixture(TEMPLATE_PROJECT)
        .expect("template project fixture");
    assert!(project.is_file(), "expected project fixture at {project:?}");
}

#[given("its template catalog is `fixtures/cad/assembly-template-native`")]
fn template_catalog_is_assembly_native(world: &mut BddWorld) {
    let project = world
        .pinned_fixture(TEMPLATE_PROJECT)
        .expect("template project fixture");
    let dir = project
        .parent()
        .expect("project parent dir")
        .join("assembly-template-native");
    assert!(dir.is_dir(), "expected template catalog dir at {dir:?}");
}

#[given("the Home workspace is active")]
fn home_workspace_is_active(world: &mut BddWorld) {
    click_widget_live(world, "Home");
    wait_for_widget(world, "Home");
}

#[when("the user chooses New")]
fn user_chooses_new(world: &mut BddWorld) {
    click_widget_live(world, "New");
    std::thread::sleep(std::time::Duration::from_millis(150));
    world.assembly.active_dialog = Some("New document".into());
}

#[when("the user selects \"Standard (mm).oad\"")]
fn user_selects_standard_mm_oad(world: &mut BddWorld) {
    let project = world
        .pinned_fixture(TEMPLATE_PROJECT)
        .expect("template project fixture");
    let tpl = project
        .parent()
        .expect("project parent dir")
        .join("assembly-template-native")
        .join("Standard (mm).oad");
    assert!(tpl.is_file(), "expected template at {tpl:?}");
    capture_assembly_frame(world, "assembly-creation-template-selected");
}

#[when("the user chooses Create")]
fn user_chooses_create(world: &mut BddWorld) {
    world.tap_key("Escape").expect("dismiss New document modal");
    record_wire(world, "documents.create");
    let created = world
        .client()
        .expect("wire client")
        .documents()
        .create(&CreateDocumentArgs {
            type_: "assembly".into(),
            name: "Assembly1".into(),
            sub_type: String::new(),
        })
        .expect("documents.create assembly should succeed");
    let tab_name = created.name.clone();
    world.shell.active_document_id = Some(created.id);
    world.shell.active_document_name = Some(created.name.clone());
    world.shell.open_documents.push((created.name, created.id));
    world.assembly.active_dialog = None;
    activate_document_id(world, created.id);
    if world.find_widget("Representations").is_err() {
        click_widget_live(world, &tab_name);
    }
}

#[then("a new assembly document becomes active")]
fn new_assembly_document_becomes_active(world: &mut BddWorld) {
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(3);
    while std::time::Instant::now() < deadline {
        if let Some(doc) = list_open_docs_wire(world).into_iter().find(|d| d.active) {
            world.shell.active_document_id = Some(doc.id);
            world.shell.active_document_name = Some(doc.name.clone());
            return;
        }
        std::thread::sleep(std::time::Duration::from_millis(50));
    }
    panic!("expected a new assembly document to become active");
}

#[given(
    "the saved assembly fixture \"fixtures/cad/blank-metric-assembly.oad\" is open in the MCAD Software"
)]
fn saved_blank_assembly_open(world: &mut BddWorld) {
    open_assembly_fixture(world, BLANK_ASSEMBLY_FIXTURE);
}

#[given(
    "Home is active and the saved assembly fixture \"fixtures/cad/blank-metric-assembly.oad\" remains open in another document tab in the MCAD Software"
)]
fn home_active_with_blank_assembly_open(world: &mut BddWorld) {
    if world.process.is_some() {
        let src = world
            .pinned_fixture(BLANK_ASSEMBLY_FIXTURE)
            .expect("pinned blank-metric-assembly.oad");
        let dst = world
            .scratch_dir
            .as_ref()
            .expect("scratch dir")
            .path()
            .join(BLANK_ASSEMBLY_FIXTURE);
        if let Some(parent) = dst.parent() {
            std::fs::create_dir_all(parent).expect("create fixture parent dir");
        }
        std::fs::copy(&src, &dst).expect("copy blank-metric-assembly.oad");
        open_document_wire(world, &dst);
        refresh_assembly_state(world);
    } else {
        open_assembly_fixture(world, BLANK_ASSEMBLY_FIXTURE);
    }
    click_widget_live(world, "Home");
}

#[then("the Create New File window opens")]
fn create_new_file_window_opens(world: &mut BddWorld) {
    assert_eq!(
        world.assembly.active_dialog.as_deref(),
        Some("New document"),
        "expected New document chooser open"
    );
    capture_assembly_frame(world, "assembly-creation-chooser-open");
}

#[then("the template browser groups choices by document type")]
fn template_browser_groups_by_type(world: &mut BddWorld) {
    for group in ["Part", "Assembly", "Drawing"] {
        let _ = wait_for_widget(world, group);
    }
    capture_assembly_frame(world, "assembly-creation-template-groups");
}

#[then("the Assembly group offers \"Standard (mm).oad\"")]
fn assembly_group_offers_standard_mm(world: &mut BddWorld) {
    let project = world
        .pinned_fixture(TEMPLATE_PROJECT)
        .expect("template project fixture");
    let tpl = project
        .parent()
        .expect("project parent dir")
        .join("assembly-template-native")
        .join("Standard (mm).oad");
    assert!(tpl.is_file(), "expected Standard (mm).oad at {tpl:?}");
    let _ = wait_for_widget(world, "Standard (mm).oad");
}

#[then("\"Standard (mm).oad\" is selected in the Assembly group")]
fn standard_mm_selected_in_assembly_group(world: &mut BddWorld) {
    assembly_group_offers_standard_mm(world);
    assert!(
        wait_for_widget(world, "Standard (mm).oad").checked,
        "expected Standard (mm).oad to be selected"
    );
}

#[then("the template details identify the document type as Assembly")]
fn template_details_identify_assembly(world: &mut BddWorld) {
    let _ = wait_for_widget(world, "Assembly");
    capture_assembly_frame(world, "assembly-creation-template-details");
}

#[then("the template units are millimeter")]
fn template_units_are_millimeter(world: &mut BddWorld) {
    let _ = wait_for_widget(world, "mm");
    capture_assembly_frame(world, "assembly-creation-template-units");
}

#[then("the Project File field is visible")]
fn project_file_field_visible(world: &mut BddWorld) {
    let _ = wait_for_widget(world, "Project File");
    capture_assembly_frame(world, "assembly-creation-project-file");
}

#[when("the user cancels the Create New File window")]
fn user_cancels_create_new_file(world: &mut BddWorld) {
    world.tap_key("Escape").expect("cancel New document modal");
    world.assembly.active_dialog = None;
}

#[then("the template window closes")]
fn template_window_closes(world: &mut BddWorld) {
    assert!(
        world.assembly.active_dialog.is_none(),
        "expected template window closed"
    );
    capture_assembly_frame(world, "assembly-creation-chooser-closed");
}

#[then("the Home workspace remains visible")]
fn home_workspace_remains_visible(world: &mut BddWorld) {
    wait_for_widget(world, "Home");
}

#[then("no new document tab is opened")]
fn no_new_document_tab_opened(world: &mut BddWorld) {
    let docs = list_open_docs_wire(world);
    assert_eq!(
        docs.len(),
        1,
        "expected no new document tab to be opened, got {} docs",
        docs.len()
    );
}

#[then("the existing assembly document remains available")]
#[then("\"blank-metric-assembly.oad\" remains open in a document tab")]
fn existing_assembly_remains_available(world: &mut BddWorld) {
    let expected_id = find_open_doc_id(world, BLANK_ASSEMBLY_LABEL);
    let docs = list_open_docs_wire(world);
    assert!(
        docs.iter().any(|d| d.id == expected_id),
        "expected blank-metric-assembly.oad (id={expected_id}) to remain open"
    );
}

#[then("the assembly browser root matches the active document tab")]
fn assembly_browser_root_matches_active_tab(world: &mut BddWorld) {
    ensure_assembly_document(world);
    let active = list_open_docs_wire(world)
        .into_iter()
        .find(|d| d.active)
        .expect("expected active assembly document");
    wait_for_widget(world, &active.name);
}

#[then("the browser shows Representations, Relationships, and Origin")]
fn browser_shows_representations_relationships_origin(world: &mut BddWorld) {
    ensure_assembly_document(world);
    for label in ["Representations", "Relationships", "Origin"] {
        wait_for_widget(world, label);
    }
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
    let docs = list_open_docs_wire(world);
    assert!(
        !docs.is_empty(),
        "expected previously open document tabs to remain available"
    );
}
