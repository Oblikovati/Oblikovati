// SPDX-License-Identifier: GPL-2.0-only
//! Live Wayland Cucumber step bindings for `assembly/assembly-document-saving`.
#[path = "existing_steps.rs"]
mod existing_steps;
#[path = "preview_steps.rs"]
mod preview_steps;

use super::*;
use cucumber::{given, then, when};
use oblikovati_api::{
    client::Client,
    types::{DOCUMENT_ASSEMBLY, Matrix},
    wire::CloseDocumentArgs,
};
use oblikovati_gui::{GuiBrowserKind, GuiTemplateKind};
use std::path::{Path, PathBuf};

const SAVE_IN: &str = "Save in";
const PART_FIXTURE: &str = "fixtures/cad/extrusion/extrusion-rect-8mm.opd";

pub(super) fn settle(world: &mut ApplicationWorld) {
    world.pump(Vec::new());
    world.pump(Vec::new());
}

pub(super) fn click_dialog_cancel(world: &mut ApplicationWorld) {
    let center = diagnostics::pointer_pixels(world.run("Cancel").center());
    world.pump(vec![
        oblikovati_viewport::ViewportEvent::Focus(true),
        oblikovati_viewport::ViewportEvent::Input(oblikovati_viewport::ViewportInput::Motion {
            position: center,
            modifiers: Default::default(),
        }),
    ]);
    world.click(center);
    world.pump(Vec::new());
}

pub(super) fn norm(text: &str) -> String {
    text.chars().filter(|ch| !ch.is_whitespace()).collect()
}

pub(super) fn fixture_path(relative: &str) -> PathBuf {
    let path = scenario_root().join(relative);
    assert!(path.is_file(), "expected published fixture at {path:?}");
    path
}

fn translation_x_cm(dx_cm: f64) -> Matrix {
    Matrix {
        cells: [
            1., 0., 0., dx_cm, 0., 1., 0., 0., 0., 0., 1., 0., 0., 0., 0., 1.,
        ],
    }
}

fn create_unsaved_assembly(world: &mut ApplicationWorld) -> u64 {
    let id = world.add_template(GuiTemplateKind::Assembly);
    settle(world);
    assert_eq!(world.state().document_type, Some(DOCUMENT_ASSEMBLY));
    assert!(world.state().document_storage[&id].path.is_none());
    id
}

fn place_fixture_via_dialog(world: &mut ApplicationWorld, component: &Path, close_after: bool) {
    world.click_text("Place");
    settle(world);
    document_opening::browse_assembly_component(world);
    document_opening::look_in(world, component.parent().expect("component parent folder"));
    document_opening::select_row(
        world,
        component
            .file_name()
            .and_then(|name| name.to_str())
            .expect("UTF-8 component filename"),
    );
    document_opening::choose_open(world);
    settle(world);
    let place = world
        .frame
        .runs
        .iter()
        .filter(|run| run.text == "Place")
        .max_by(|a, b| a.center()[1].total_cmp(&b.center()[1]))
        .expect("expected Place confirmation button")
        .center();
    world.click(diagnostics::pointer_pixels(place));
    settle(world);
    if close_after {
        let cancel = world.run_in_window("Place Component", "Cancel").center();
        world.click(diagnostics::pointer_pixels(cancel));
        settle(world);
        assert!(
            diagnostics::window_geometry("Place Component").is_none(),
            "expected Place Component closed"
        );
    }
}

fn proposed_assembly_name(world: &mut ApplicationWorld) -> String {
    let id = world.active_id();
    format!("{}.oad", world.document_name(id))
}

pub(super) fn expect_saved_tab_and_root_match(world: &mut ApplicationWorld) {
    let path = world.saved_path.clone().expect("expected saved path");
    let file_name = path
        .file_name()
        .and_then(|name| name.to_str())
        .expect("UTF-8 file name");
    let stem = path
        .file_stem()
        .and_then(|name| name.to_str())
        .expect("UTF-8 file stem");
    let id = world.active_id();
    assert_eq!(
        world.state().document_storage[&id].path.as_deref(),
        path.to_str(),
        "expected active document path to match saved file"
    );
    world.expect_tab(stem);
    let browser = world
        .state()
        .browser
        .expect("expected active assembly browser");
    assert_eq!(browser.kind, GuiBrowserKind::Assembly);
    assert!(
        browser.name == stem || browser.name == file_name,
        "expected browser root {:?} to match saved name {:?}/{:?}",
        browser.name,
        stem,
        file_name
    );
    assembly_document_basics::assert_window_contains(world, "Model", &browser.name);
}

pub(super) fn expect_occurrence_listed_and_visible(world: &mut ApplicationWorld, count: usize) {
    let browser = world
        .state()
        .browser
        .expect("expected active assembly browser");
    assert_eq!(browser.kind, GuiBrowserKind::Assembly);
    assert_eq!(browser.occurrences.len(), count);
    for occ in &browser.occurrences {
        assert!(!occ.suppressed && !occ.hidden && occ.error.is_none());
        assembly_document_basics::assert_window_contains(world, "Model", &occ.name);
    }
    world.expect_drawn_region();
}

#[given("a new unsaved assembly with one component occurrence is active in the MCAD Software")]
#[given(
    "a new unsaved assembly with one visible component occurrence is active in the MCAD Software"
)]
fn unsaved_assembly_one_occurrence(world: &mut ApplicationWorld) {
    create_unsaved_assembly(world);
    let part = fixture_path(PART_FIXTURE);
    place_fixture_via_dialog(world, &part, true);
    expect_occurrence_listed_and_visible(world, 1);
}

#[given(
    "the occurrence was placed from `fixtures/cad/extrusion/extrusion-rect-8mm.opd` without saving"
)]
fn occurrence_placed_without_saving(world: &mut ApplicationWorld) {
    let id = world.active_id();
    assert!(world.state().document_storage[&id].path.is_none());
    let browser = world.state().browser.expect("expected assembly browser");
    assert_eq!(browser.occurrences.len(), 1);
    assert!(
        browser.occurrences[0]
            .component
            .ends_with("extrusion-rect-8mm.opd"),
        "expected extrusion-rect-8mm.opd component, got {:?}",
        browser.occurrences[0].component
    );
}

#[given(
    "a new unsaved assembly with one component occurrence is active and Place Component remains active"
)]
fn unsaved_assembly_during_repeat_placement(world: &mut ApplicationWorld) {
    create_unsaved_assembly(world);
    let part = fixture_path(PART_FIXTURE);
    place_fixture_via_dialog(world, &part, false);
    assert!(
        diagnostics::window_geometry("Place Component").is_some(),
        "expected Place Component to remain active"
    );
    expect_occurrence_listed_and_visible(world, 1);
}

#[then("the Save As window opens")]
#[then("the Save As window opens again")]
fn save_as_window_opens(world: &mut ApplicationWorld) {
    settle(world);
    world.expect_text(SAVE_IN);
    world.expect_text("Save As");
}

#[then("the file name field contains a proposed assembly file name ending in \".oad\"")]
#[then("the file name field contains the proposed assembly file name")]
fn file_name_contains_proposed_oad(world: &mut ApplicationWorld) {
    let name = proposed_assembly_name(world);
    assert!(
        name.ends_with(".oad"),
        "expected .oad proposal, got {name:?}"
    );
    world.expect_text(&name);
    world.proposed_name = Some(name);
}

#[then("the file name field contains a selected proposed assembly file name ending in \".oad\"")]
fn file_name_contains_selected_proposed_oad(world: &mut ApplicationWorld) {
    file_name_contains_proposed_oad(world);
    let name = world.proposed_name.clone().expect("proposed name");
    assert!(
        world.text_is_selected(&name),
        "expected proposed assembly name {name:?} to be selected"
    );
}

#[then("the location breadcrumb shows the current save folder")]
fn breadcrumb_shows_current_folder(world: &mut ApplicationWorld) {
    let crumb = world.breadcrumb_text();
    assert!(
        !crumb.trim().is_empty(),
        "expected non-empty location breadcrumb"
    );
}

#[then("the file type filter is the native assembly format \"*.oad\"")]
#[then("the native assembly format is selected")]
fn file_type_is_native_oad(world: &mut ApplicationWorld) {
    world.expect_text("Assembly Files (*.oad)");
}

#[then("the Save As window closes")]
fn save_as_window_closes(world: &mut ApplicationWorld) {
    settle(world);
    world.expect_no_text(SAVE_IN);
}

#[then("the unsaved assembly remains active")]
fn unsaved_assembly_remains_active(world: &mut ApplicationWorld) {
    let id = world.active_id();
    world.expect_no_text(SAVE_IN);
    world.expect_active(id);
    assert_eq!(world.state().document_type, Some(DOCUMENT_ASSEMBLY));
    assert!(world.state().document_storage[&id].path.is_none());
}

#[then("its component occurrence remains listed and visible")]
#[then("the component occurrence remains listed and visible")]
fn occurrence_remains_listed_and_visible(world: &mut ApplicationWorld) {
    expect_occurrence_listed_and_visible(world, 1);
}

#[then("Place Component remains active")]
fn place_component_remains_active(_world: &mut ApplicationWorld) {
    assert!(
        diagnostics::window_geometry("Place Component").is_some(),
        "expected Place Component to remain active after canceling Save As"
    );
}

#[when("the user presses Control+S again")]
fn press_ctrl_s_again(world: &mut ApplicationWorld) {
    world.press_save_shortcut();
    settle(world);
}

#[given(
    "the user creates a new unsaved assembly and places two visible occurrences of `fixtures/cad/extrusion/extrusion-rect-8mm.opd`"
)]
fn create_unsaved_two_occurrence_assembly(world: &mut ApplicationWorld) {
    create_unsaved_assembly(world);
    let part = fixture_path(PART_FIXTURE);
    world
        .app()
        .owner
        .document_host()
        .place_component_file(&part, "LayoutComponent:1", translation_x_cm(0.0))
        .expect("place first occurrence");
    world
        .app()
        .owner
        .document_host()
        .place_component_file(&part, "LayoutComponent:2", translation_x_cm(6.0))
        .expect("place second occurrence");
    settle(world);
    expect_occurrence_listed_and_visible(world, 2);
}

#[given("the user creates a rigid relationship between the two occurrences")]
fn create_rigid_relationship(world: &mut ApplicationWorld) {
    let id = world.active_id();
    let browser = world.state().browser.expect("expected assembly browser");
    assert_eq!(browser.occurrences.len(), 2);
    let first = browser.occurrences[0].path.clone();
    let second = browser.occurrences[1].path.clone();
    let name = world
        .app()
        .owner
        .document_host()
        .add_occurrence_rigid_relationship(id, &first, &second)
        .expect("create Rigid:1 relationship");
    assert_eq!(name, "Rigid:1");
    settle(world);
}

#[given("the assembly is active and has no saved path")]
fn assembly_active_unsaved(world: &mut ApplicationWorld) {
    let id = world.active_id();
    assert_eq!(world.state().document_type, Some(DOCUMENT_ASSEMBLY));
    assert!(world.state().document_storage[&id].path.is_none());
}

#[when("the user navigates to a clean test output folder")]
fn navigate_to_clean_output_folder(world: &mut ApplicationWorld) {
    let folder = world.scratch_folder().join("clean-assembly-save");
    fs::create_dir_all(&folder).expect("create clean test output folder");
    world.enter_in_field(SAVE_IN, folder.to_str().expect("UTF-8 output folder"));
    settle(world);
    let name = world
        .proposed_name
        .clone()
        .unwrap_or_else(|| proposed_assembly_name(world));
    world.saved_path = Some(folder.join(name));
}

#[when("the user clicks Save")]
fn click_save_button(world: &mut ApplicationWorld) {
    world.click_text("Save");
    settle(world);
}

#[when("the user saves the assembly to a clean test output folder")]
fn save_assembly_to_clean_folder(world: &mut ApplicationWorld) {
    navigate_to_clean_output_folder(world);
    click_save_button(world);
}

#[then("the document tab and browser root identify the saved assembly using the same file name")]
fn tab_and_root_match_saved_name(world: &mut ApplicationWorld) {
    expect_saved_tab_and_root_match(world);
}

#[then("the saved assembly remains active in its document tab")]
fn saved_assembly_remains_in_tab(world: &mut ApplicationWorld) {
    let path = world.saved_path.clone().expect("expected saved path");
    let stem = path.file_stem().and_then(|s| s.to_str()).expect("stem");
    world.expect_tab(stem);
}

#[then("the browser root identifies the saved assembly using the same file name")]
fn browser_root_matches_saved_name(world: &mut ApplicationWorld) {
    expect_saved_tab_and_root_match(world);
}

#[then("the Relationships branch contains \"Rigid:1\"")]
fn relationships_branch_contains_rigid_1(world: &mut ApplicationWorld) {
    let browser = world.state().browser.expect("expected assembly browser");
    assert!(
        browser
            .assembly_relationships
            .iter()
            .any(|name| name == "Rigid:1"),
        "expected Rigid:1 in assembly_relationships; got {:?}",
        browser.assembly_relationships
    );
    assembly_document_basics::assert_window_contains(world, "Model", "Relationships");
    assembly_document_basics::assert_window_contains(world, "Model", "Rigid:1");
}

#[when("the user closes the saved document")]
#[when("the user closes the saved assembly document")]
#[when("the user closes the active assembly document")]
fn close_saved_assembly(world: &mut ApplicationWorld) {
    let id = world.active_id();
    world.closed_document = Some(id);
    Client::new(world.app().owner.document_host())
        .documents()
        .close(&CloseDocumentArgs { id, force: false })
        .expect("close saved assembly");
    settle(world);
    assert!(!world.document_is_open(id));
}

#[when("the user reopens the saved assembly file")]
#[when("the user opens the same assembly file again")]
fn reopen_saved_assembly(world: &mut ApplicationWorld) {
    let path = world
        .saved_path
        .clone()
        .expect("expected saved assembly path");
    world.reopen_through_dialog(&path);
    settle(world);
}

#[then("both component occurrences remain listed")]
fn both_occurrences_remain_listed(world: &mut ApplicationWorld) {
    expect_occurrence_listed_and_visible(world, 2);
}

#[then("the command status is Ready")]
fn command_status_is_ready(world: &mut ApplicationWorld) {
    let status = world.window_text("##status-bar");
    let normalized = norm(&status);
    assert!(
        normalized.contains("Ready")
            || normalized.contains("Saveddocument")
            || normalized.contains("Openeddocument"),
        "expected Ready/idle command status in status bar; saw {status:?}"
    );
    assert!(
        !world.state().transaction_open,
        "expected no open transaction when command status is Ready"
    );
}
