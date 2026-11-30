// SPDX-License-Identifier: GPL-2.0-only
//! Live Wayland Cucumber step bindings for `assembly/assembly-document-basics`.
#[path = "tabs_steps.rs"]
mod tabs_steps;

use super::*;
use cucumber::{given, then, when};
use oblikovati_gui::GuiBrowserKind;
use oblikovati_viewport::{
    ViewportButton, ViewportEvent, ViewportInput, ViewportModifiers, ViewportPhysicalKey,
};
use std::path::PathBuf;

pub(super) fn settle(world: &mut ApplicationWorld) {
    world.pump(Vec::new());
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

pub(super) fn double_click_point(world: &mut ApplicationWorld, position: [i32; 2]) {
    let modifiers = ViewportModifiers::default();
    let button = ViewportButton::Left;
    for _ in 0..2 {
        world.pump(vec![
            ViewportEvent::Focus(true),
            ViewportEvent::Input(ViewportInput::Motion {
                position,
                modifiers,
            }),
            ViewportEvent::Input(ViewportInput::Button {
                button,
                pressed: true,
                position,
                modifiers,
            }),
            ViewportEvent::Input(ViewportInput::Button {
                button,
                pressed: false,
                position,
                modifiers,
            }),
        ]);
    }
    settle(world);
}

pub(super) fn assert_active_occurrence_count(world: &mut ApplicationWorld, expected: usize) {
    let browser = world
        .state()
        .browser
        .expect("expected active assembly browser");
    assert_eq!(browser.kind, GuiBrowserKind::Assembly);
    assert_eq!(
        browser.occurrences.len(),
        expected,
        "expected {expected} component occurrences, got {:?}",
        browser.occurrences
    );
    for occ in &browser.occurrences {
        assert!(
            !occ.deferred && !occ.suppressed && occ.error.is_none(),
            "expected loaded occurrence, got {occ:?}"
        );
    }
}

pub(super) fn assert_window_contains(world: &ApplicationWorld, window: &str, expected: &str) {
    let text = norm(&world.window_text(window));
    assert!(
        text.contains(&norm(expected)),
        "expected {expected:?} in window {window:?}; saw {:?}",
        world.window_text(window)
    );
}

pub(super) fn document_matches(
    state: &oblikovati_gui::GuiCommandState,
    id: u64,
    expected_label: &str,
) -> bool {
    let wanted = norm(expected_label);
    let name_matches = state
        .documents
        .iter()
        .find(|row| row.id == id)
        .is_some_and(|row| norm(&row.name).contains(&wanted));
    let path_matches = state
        .document_storage
        .get(&id)
        .and_then(|storage| storage.path.as_deref())
        .and_then(|path| std::path::Path::new(path).file_name())
        .and_then(|file| file.to_str())
        .is_some_and(|file| norm(file) == wanted);
    name_matches || path_matches
}

pub(super) fn find_open_document(world: &mut ApplicationWorld, expected_label: &str) -> u64 {
    let state = world.state();
    state
        .documents
        .iter()
        .find(|row| document_matches(&state, row.id, expected_label))
        .map(|row| row.id)
        .unwrap_or_else(|| {
            panic!(
                "expected open document matching {expected_label:?}; open={:?}",
                state.documents
            )
        })
}

pub(super) fn assert_tab_active(world: &mut ApplicationWorld, expected_label: &str) {
    let id = world.active_id();
    let state = world.state();
    let name = world.document_name(id);
    assert!(
        document_matches(&state, id, expected_label),
        "active document {name:?} (path {:?}): expected {expected_label:?}",
        state
            .document_storage
            .get(&id)
            .and_then(|s| s.path.as_deref())
    );
    world.expect_tab(&name);
}

pub(super) fn assert_viewport_empty(world: &mut ApplicationWorld) {
    let capture = capture_framebuffer(&mut world.app().window.native);
    assert!(
        observe_orientation_solid(&capture).is_none(),
        "expected empty assembly viewport without solid geometry"
    );
}

#[given("the saved assembly fixture \"fixtures/cad/single-occurrence.oad\" is available")]
fn single_occurrence_fixture_available(world: &mut ApplicationWorld) {
    let path = fixture_path("fixtures/cad/single-occurrence.oad");
    let _ = fixture_path("fixtures/cad/extrusion/extrusion-rect-8mm.opd");
    world.saved_path = Some(path);
}

#[when("navigates to the fixture's \"cad\" folder")]
fn navigate_to_fixture_cad_folder(world: &mut ApplicationWorld) {
    world.expect_text("Look in");
    let folder = world
        .saved_path
        .as_ref()
        .and_then(|path| path.parent())
        .expect("expected saved fixture folder")
        .to_path_buf();
    world.enter_in_field("Look in", folder.to_str().expect("UTF-8 folder path"));
    settle(world);
}

#[when("double-clicks \"single-occurrence.oad\"")]
fn double_click_single_occurrence(world: &mut ApplicationWorld) {
    document_opening::select_row(world, "single-occurrence.oad");
    let list = diagnostics::child_scroll("Open", "##folder-listing")
        .expect("expected Open file listing")
        .list;
    let center = world
        .frame
        .runs
        .iter()
        .find(|run| run.list == list && norm(&run.text) == "single-occurrence.oad")
        .expect("expected single-occurrence.oad row in file listing")
        .center();
    double_click_point(world, diagnostics::pointer_pixels(center));
    world.pump(Vec::new());
}

#[then("\"single-occurrence.oad\" becomes the active document tab")]
#[then("\"single-occurrence.oad\" becomes active")]
#[then("\"single-occurrence.oad\" becomes active again")]
fn single_occurrence_becomes_active(world: &mut ApplicationWorld) {
    world.expect_no_text("Look in");
    assert_tab_active(world, "single-occurrence.oad");
}

#[then("the active document tab identifies \"blank-metric-assembly.oad\"")]
#[then("\"blank-metric-assembly.oad\" becomes active")]
fn blank_metric_assembly_active(world: &mut ApplicationWorld) {
    assert_tab_active(world, "blank-metric-assembly.oad");
}

#[then("the viewport displays one component occurrence")]
#[then("its component occurrence is visible in the viewport")]
fn viewport_displays_one_occurrence(world: &mut ApplicationWorld) {
    assert_active_occurrence_count(world, 1);
    world.expect_drawn_region();
}

#[then(
    "the assembly browser shows Representations, Relationships, Origin, and \"LayoutComponent:1\""
)]
fn browser_shows_populated_assembly_nodes(world: &mut ApplicationWorld) {
    for label in [
        "Representations",
        "Relationships",
        "Origin",
        "LayoutComponent:1",
    ] {
        assert_window_contains(world, "Model", label);
    }
}

#[then("the assembly browser shows Representations, Relationships, and Origin")]
fn browser_shows_empty_assembly_nodes(world: &mut ApplicationWorld) {
    for label in ["Representations", "Relationships", "Origin"] {
        assert_window_contains(world, "Model", label);
    }
}

#[then("Representations contains Model State \"Primary\", View \"Default\", and Position")]
fn representations_contains_expected_children(world: &mut ApplicationWorld) {
    for label in ["Model State", "Primary", "View", "Default", "Position"] {
        assert_window_contains(world, "Model", label);
    }
}

#[then("the Assemble ribbon tab is active")]
fn assemble_ribbon_tab_active(world: &mut ApplicationWorld) {
    assert_window_contains(world, "##application-ribbon", "Assemble");
    assert_window_contains(world, "##application-ribbon", "COMPONENT");
}

#[then(
    "the ribbon shows component, position, relationships, pattern, management, work-feature, and simplification command groups"
)]
fn assemble_ribbon_shows_command_groups(world: &mut ApplicationWorld) {
    let ribbon = norm(&world.window_text("##application-ribbon")).to_ascii_lowercase();
    for group in [
        "component",
        "position",
        "relationships",
        "pattern",
        "manage",
        "workfeatures",
        "simplification",
    ] {
        assert!(
            ribbon.contains(group),
            "expected Assemble ribbon group {group:?}; saw {:?}",
            world.window_text("##application-ribbon")
        );
    }
}

#[then("the orientation control and axis triad are visible")]
fn orientation_control_and_axis_triad_visible(_world: &mut ApplicationWorld) {
    assert!(
        diagnostics::window_geometry("##orientation-control").is_some(),
        "expected orientation control to be visible"
    );
    assert!(
        diagnostics::window_geometry("##viewport-axis-triad").is_some(),
        "expected axis triad to be visible"
    );
}

#[then("no component occurrence is listed")]
fn no_component_occurrence_listed(world: &mut ApplicationWorld) {
    assert_active_occurrence_count(world, 0);
}

#[then("the viewport contains no model geometry")]
fn viewport_contains_no_model_geometry(world: &mut ApplicationWorld) {
    assert_active_occurrence_count(world, 0);
    assert_viewport_empty(world);
}

#[then("the assembly browser lists \"LayoutComponent:1\"")]
fn assembly_browser_lists_layout_component_1(world: &mut ApplicationWorld) {
    assert_active_occurrence_count(world, 1);
    assert_window_contains(world, "Model", "LayoutComponent:1");
}

#[given(
    "the saved assembly fixture \"fixtures/cad/single-occurrence.oad\" is active in the MCAD Software"
)]
fn single_occurrence_fixture_active(world: &mut ApplicationWorld) {
    let path = fixture_path("fixtures/cad/single-occurrence.oad");
    world.open_fixture(&path);
    settle(world);
    assert_tab_active(world, "single-occurrence.oad");
}

#[when("the user selects Home from the document tab strip")]
fn select_home_from_tab_strip(world: &mut ApplicationWorld) {
    let center = world.expect_tab("Home").center();
    world.click(diagnostics::pointer_pixels(center));
    settle(world);
}

#[then("the Home workspace shows its recent documents")]
fn home_workspace_shows_recent_documents(world: &mut ApplicationWorld) {
    assert!(
        diagnostics::window_geometry("##home-workspace").is_some(),
        "expected Home workspace to be visible"
    );
    assert_window_contains(world, "##home-workspace", "Recent");
}

#[then("\"single-occurrence.oad\" remains open in the document tab strip")]
#[then("the \"single-occurrence.oad\" document remains open")]
#[then("\"single-occurrence.oad\" remains open")]
fn single_occurrence_remains_open(world: &mut ApplicationWorld) {
    let id = find_open_document(world, "single-occurrence.oad");
    let name = world.document_name(id);
    world.expect_tab(&name);
}

#[then("the Home document tab remains active")]
fn home_document_tab_remains_active(world: &mut ApplicationWorld) {
    assert!(
        diagnostics::window_geometry("##home-workspace").is_some(),
        "expected Home workspace to remain active"
    );
    world.expect_tab("Home");
}

#[when("the user presses Ctrl+O")]
fn press_ctrl_o(world: &mut ApplicationWorld) {
    world.key(ViewportPhysicalKey::O, true);
    settle(world);
}

#[then("the Open dialog appears over the active assembly")]
fn open_dialog_appears_over_assembly(world: &mut ApplicationWorld) {
    assert!(
        diagnostics::window_geometry("Open").is_some(),
        "expected Open dialog window"
    );
    world.expect_text("Look in");
}

#[then("the dialog provides a filename field and Open and Cancel controls")]
fn open_dialog_provides_controls(world: &mut ApplicationWorld) {
    assert_window_contains(world, "Open", "File name");
    assert_window_contains(world, "Open", "Open");
    assert_window_contains(world, "Open", "Cancel");
}

#[then("the same assembly document remains active")]
fn same_assembly_document_remains_active(world: &mut ApplicationWorld) {
    world.expect_no_text("Look in");
    let previous = world
        .previous_document
        .expect("expected active assembly before Ctrl+O");
    world.expect_active(previous);
}
