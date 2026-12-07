// SPDX-License-Identifier: GPL-2.0-only
//! Live Wayland Cucumber step bindings for `assembly/assembly-document-creation`.
use super::*;
use cucumber::{given, then, when};
use oblikovati_gui::GuiTemplateKind;
use std::path::PathBuf;

const BLANK_ASSEMBLY_FIXTURE: &str = "fixtures/cad/blank-metric-assembly.oad";
const BLANK_ASSEMBLY_LABEL: &str = "blank-metric-assembly.oad";
const TEMPLATE_PROJECT: &str = "fixtures/cad/assembly-template-fixture.opj";
const TEMPLATE_CATALOG_DIR: &str = "fixtures/cad/assembly-template-native";
const STANDARD_MM_TITLE: &str = "Standard (mm)";
const STANDARD_MM_FILE: &str = "Standard (mm).oad";
const CHOOSER_WINDOW: &str = "New document";
const HOME_WINDOW: &str = "##home-workspace";

fn settle(world: &mut ApplicationWorld) {
    world.pump(Vec::new());
    world.pump(Vec::new());
}

fn norm(text: &str) -> String {
    text.chars().filter(|ch| !ch.is_whitespace()).collect()
}

fn fixture_path(relative: &str) -> PathBuf {
    let path = scenario_root().join(relative);
    assert!(path.is_file(), "expected published fixture at {path:?}");
    path
}

fn open_blank_assembly(world: &mut ApplicationWorld) -> u64 {
    let path = fixture_path(BLANK_ASSEMBLY_FIXTURE);
    world.open_fixture(&path);
    settle(world);
    let id = world.active_id();
    world.previous_document = Some(id);
    if !world.parts.contains(&id) {
        world.parts.push(id);
    }
    assembly_document_basics::assert_tab_active(world, BLANK_ASSEMBLY_LABEL);
    id
}

fn gallery_template_run<'a>(
    world: &'a ApplicationWorld,
    title: &str,
) -> Option<&'a diagnostics::RenderedRun> {
    let details_x = world.run("Template details").minimum[0];
    let assembly_y = world.run_in_window(CHOOSER_WINDOW, "Assembly").center()[1];
    let wanted = norm(title);
    world.frame.runs.iter().find(|run| {
        run.minimum[0] < details_x && run.center()[1] > assembly_y && norm(&run.text) == wanted
    })
}

fn expect_details_contains(world: &ApplicationWorld, expected: &str) {
    let details_x = world.run("Template details").minimum[0];
    let wanted = norm(expected);
    let shown: String = world
        .frame
        .runs
        .iter()
        .filter(|run| run.minimum[0] >= details_x)
        .map(|run| run.text.as_str())
        .collect();
    assert!(
        norm(&shown).contains(&wanted),
        "expected {expected:?} in template details pane; saw {shown:?}"
    );
}

#[given("that project is the first project passed to the application at startup")]
fn project_is_first_at_startup(world: &mut ApplicationWorld) {
    let expected = scenario_root()
        .join(TEMPLATE_PROJECT)
        .canonicalize()
        .expect("canonical template project path");
    let state = world.state();
    let first = state
        .projects
        .first()
        .expect("expected startup project loaded first");
    assert!(
        first.active,
        "expected first startup project to be active: {first:?}"
    );
    assert_eq!(
        std::path::Path::new(&first.location),
        expected.as_path(),
        "expected {expected:?} as first startup project"
    );
}

#[given("its template catalog is `fixtures/cad/assembly-template-native`")]
fn template_catalog_is_assembly_native(world: &mut ApplicationWorld) {
    let expected_dir = scenario_root()
        .join(TEMPLATE_CATALOG_DIR)
        .canonicalize()
        .expect("canonical template catalog directory");
    let state = world.state();
    assert!(
        state.project_template_issue.is_none(),
        "unexpected project template catalog issue: {:?}",
        state.project_template_issue
    );
    let active = state
        .projects
        .iter()
        .find(|project| project.active)
        .expect("expected active project");
    assert_eq!(active.settings.templates, "assembly-template-native");
    assert!(
        !state.project_templates.is_empty(),
        "expected non-empty project template catalog in {expected_dir:?}"
    );
    for entry in state.project_templates.iter() {
        let canonical = entry
            .path
            .canonicalize()
            .expect("canonical project template path");
        assert!(
            canonical.starts_with(&expected_dir),
            "expected template {canonical:?} under {expected_dir:?}"
        );
    }
}

#[given(
    "the saved assembly fixture \"fixtures/cad/blank-metric-assembly.oad\" is open in the MCAD Software"
)]
fn saved_blank_assembly_open(world: &mut ApplicationWorld) {
    open_blank_assembly(world);
}

#[given(
    "Home is active and the saved assembly fixture \"fixtures/cad/blank-metric-assembly.oad\" remains open in another document tab in the MCAD Software"
)]
fn home_active_with_blank_assembly_open(world: &mut ApplicationWorld) {
    open_blank_assembly(world);
    let home_center = world.expect_tab("Home").center();
    world.click(diagnostics::pointer_pixels(home_center));
    settle(world);
    assert!(
        diagnostics::window_geometry(HOME_WINDOW).is_some(),
        "expected Home workspace to be visible"
    );
    let id = assembly_document_basics::find_open_document(world, BLANK_ASSEMBLY_LABEL);
    let name = world.document_name(id);
    world.expect_tab(&name);
}

#[then("the Create New File window opens")]
fn create_new_file_window_opens(world: &mut ApplicationWorld) {
    settle(world);
    assert!(
        diagnostics::window_geometry(CHOOSER_WINDOW).is_some(),
        "expected Create New File window to open"
    );
    world.expect_text("Template folders");
}

#[then("the template browser groups choices by document type")]
fn template_browser_groups_by_type(world: &mut ApplicationWorld) {
    for heading in ["Part", "Assembly", "Drawing"] {
        world.run_in_window(CHOOSER_WINDOW, heading);
    }
}

#[then("the Assembly group offers \"Standard (mm).oad\"")]
fn assembly_group_offers_standard_mm(world: &mut ApplicationWorld) {
    let state = world.state();
    assert!(
        state.project_templates.iter().any(|entry| {
            entry.kind == GuiTemplateKind::Assembly
                && entry.title == STANDARD_MM_TITLE
                && entry.path.file_name().and_then(|name| name.to_str()) == Some(STANDARD_MM_FILE)
        }),
        "expected {STANDARD_MM_FILE} in Assembly templates; got {:?}",
        state.project_templates
    );
    assert!(
        gallery_template_run(world, STANDARD_MM_TITLE).is_some(),
        "expected {STANDARD_MM_TITLE:?} listed under Assembly in {CHOOSER_WINDOW:?}; saw {:?}",
        world.window_text(CHOOSER_WINDOW)
    );
}

pub(super) fn select_template_if_chooser_open(world: &mut ApplicationWorld, label: &str) -> bool {
    if diagnostics::window_geometry(CHOOSER_WINDOW).is_none() || label != STANDARD_MM_FILE {
        return false;
    }
    let center = gallery_template_run(world, STANDARD_MM_TITLE)
        .expect("expected Standard (mm) entry in Assembly group")
        .center();
    world.click(diagnostics::pointer_pixels(center));
    settle(world);
    true
}

#[then("\"Standard (mm).oad\" is selected in the Assembly group")]
fn standard_mm_selected_in_assembly_group(world: &mut ApplicationWorld) {
    assembly_group_offers_standard_mm(world);
    expect_details_contains(world, STANDARD_MM_TITLE);
}

#[then("the template details identify the document type as Assembly")]
fn template_details_identify_assembly(world: &mut ApplicationWorld) {
    expect_details_contains(world, "Document type: Assembly");
}

#[then("the template units are millimeter")]
fn template_units_are_millimeter(world: &mut ApplicationWorld) {
    expect_details_contains(world, "Length: millimeters (mm)");
}

#[then("the Project File field is visible")]
fn project_file_field_visible(world: &mut ApplicationWorld) {
    let state = world.state();
    let active = state
        .projects
        .iter()
        .find(|project| project.active)
        .expect("expected active project");
    let expected = format!("Project: {}", active.name);
    assembly_document_basics::assert_window_contains(world, CHOOSER_WINDOW, &expected);
}

#[when("the user cancels the Create New File window")]
fn user_cancels_create_new_file(world: &mut ApplicationWorld) {
    settle(world);
    let cancel = world.run_in_window(CHOOSER_WINDOW, "Cancel").center();
    world.click(diagnostics::pointer_pixels(cancel));
    settle(world);
}

#[then("the template window closes")]
fn template_window_closes(world: &mut ApplicationWorld) {
    if super::assembly_in_place_component::handle_template_window_closes(world) {
        return;
    }
    assert!(
        diagnostics::window_geometry(CHOOSER_WINDOW).is_none(),
        "expected Create New File window to be closed"
    );
    world.expect_no_text("Template folders");
}

#[then("the Home workspace remains visible")]
fn home_workspace_remains_visible(_world: &mut ApplicationWorld) {
    assert!(
        diagnostics::window_geometry(HOME_WINDOW).is_some(),
        "expected Home workspace to remain visible"
    );
}

#[then("no new document tab is opened")]
fn no_new_document_tab_opened(world: &mut ApplicationWorld) {
    let state = world.state();
    assert_eq!(
        state.documents.len(),
        world.parts.len(),
        "expected no new document tab; open={:?}",
        state.documents
    );
}

#[then("the existing assembly document remains available")]
#[then("\"blank-metric-assembly.oad\" remains open in a document tab")]
fn existing_assembly_remains_available(world: &mut ApplicationWorld) {
    let id = assembly_document_basics::find_open_document(world, BLANK_ASSEMBLY_LABEL);
    let name = world.document_name(id);
    world.expect_tab(&name);
}

#[then("the assembly browser root matches the active document tab")]
fn assembly_browser_root_matches_active_tab(world: &mut ApplicationWorld) {
    let id = world.active_id();
    let name = world.document_name(id);
    world.expect_tab(&name);
    let state = world.state();
    assert!(
        state.document_storage[&id].path.is_none(),
        "expected newly created assembly {name:?} to remain unsaved"
    );
    let browser = state.browser.expect("expected active assembly browser");
    assert_eq!(
        browser.name, name,
        "expected assembly browser root {:?} to match active tab {:?}",
        browser.name, name
    );
    assembly_document_basics::assert_window_contains(world, "Model", &name);
}

#[then("the browser shows Representations, Relationships, and Origin")]
fn browser_shows_representations_relationships_origin(world: &mut ApplicationWorld) {
    for label in ["Representations", "Relationships", "Origin"] {
        assembly_document_basics::assert_window_contains(world, "Model", label);
    }
}

#[then("the orientation control shows the Front orientation")]
fn orientation_control_shows_front(world: &mut ApplicationWorld) {
    assert!(
        diagnostics::window_geometry("##orientation-control").is_some(),
        "expected orientation control to be visible"
    );
    viewport_orientation::expect_control_shows(world, "Front");
}

#[then("the XYZ axis triad is visible")]
fn xyz_axis_triad_visible(_world: &mut ApplicationWorld) {
    assert!(
        diagnostics::window_geometry("##viewport-axis-triad").is_some(),
        "expected XYZ axis triad to be visible"
    );
}

#[then("the previously open document tabs remain available")]
fn previously_open_document_tabs_remain_available(world: &mut ApplicationWorld) {
    assert!(
        !world.parts.is_empty(),
        "expected at least one previously open document"
    );
    let previous = world.parts.clone();
    let state = world.state();
    for id in previous {
        assert!(
            state.documents.iter().any(|row| row.id == id),
            "expected previously open document {id} to remain open; open={:?}",
            state.documents
        );
        let name = world.document_name(id);
        world.expect_tab(&name);
    }
}
