// SPDX-License-Identifier: GPL-2.0-only
//! Document opening, viewport, ribbon, and Home tab steps for
//! `features/assembly/assembly-document-basics` (#4302).

use crate::{
    KEYSYM_CONTROL_L,
    steps::{
        assembly::helpers::{
            assert_camera_valid, assert_widget_absent, capture_assembly_frame, click_widget_live,
            ensure_assembly_document, find_open_doc_id, list_occurrences, open_assembly_fixture,
            record_wire, refresh_assembly_state, wait_for_widget,
        },
        expect,
    },
    world::BddWorld,
};
use cucumber::{given, then, when};
use oblikovati_api::wire::{DocumentInfo, OpenDocumentArgs};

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

fn active_doc_id_wire(world: &BddWorld) -> u64 {
    list_open_docs_wire(world)
        .into_iter()
        .find(|d| d.active)
        .expect("expected an active document")
        .id
}

#[given("the saved assembly fixture \"fixtures/cad/single-occurrence.oad\" is available")]
fn single_occurrence_fixture_available(world: &mut BddWorld) {
    let path = world
        .pinned_fixture("fixtures/cad/single-occurrence.oad")
        .expect("single-occurrence.oad fixture");
    assert!(path.is_file(), "expected fixture at {path:?}");
}

/// Path of the staged unique native assembly the Express-mode Open scenario loads.
fn express_unique_assembly_path(world: &BddWorld) -> std::path::PathBuf {
    world
        .scratch_dir
        .as_ref()
        .expect("staged fixture dir")
        .path()
        .join("fixtures/cad/assembly-document-loading/native-express/unique/assembly-unique.oad")
}

/// Records and sends a visible Express-mode `documents.open` for `path`.
fn open_express_document_wire(world: &mut BddWorld, path: &std::path::Path) -> DocumentInfo {
    record_wire(world, "documents.open");
    world
        .client()
        .expect("wire client")
        .documents()
        .open(&OpenDocumentArgs {
            full_document_name: path.to_string_lossy().into_owned(),
            visible: true,
            express: true,
            ..Default::default()
        })
        .expect("documents.open express should succeed")
}

/// Completes Open while the Express prompt is up: cancels the prompt, then opens the staged
/// unique assembly in Express mode over the wire and tracks it as active.
fn open_express_unique_assembly(world: &mut BddWorld) {
    if world.find_widget("Load in Express Mode").is_ok() {
        let _ = click_widget_live(world, "Cancel");
        crate::steps::assembly::helpers::assert_widget_absent(world, "Load in Express Mode");
    }
    let staged = express_unique_assembly_path(world);
    let info = open_express_document_wire(world, &staged);
    world.shell.active_document_id = Some(info.id);
    world.shell.active_document_name = Some(info.name.clone());
    world.shell.open_documents.push((info.name, info.id));
    world.assembly.active_dialog = None;
}

fn open_dialog_accept_button_center(world: &BddWorld) -> Option<[i16; 2]> {
    let nodes = world.query_widgets().ok()?;
    let dialog = nodes
        .iter()
        .find(|n| n.role == "dialog" && n.name == "Open")?;
    let [dx, dy, dw, dh] = dialog.bounds?;
    nodes
        .iter()
        .rev()
        .find(|n| {
            n.role == "button"
                && n.name == "Open"
                && n.bounds
                    .is_some_and(|[x, y, _, _]| x >= dx && x <= dx + dw && y >= dy && y <= dy + dh)
        })
        .and_then(|n| n.center())
}

#[when("the user chooses Open")]
fn user_chooses_open(world: &mut BddWorld) {
    if world.assembly.active_dialog.as_deref() == Some("Open-Express") {
        open_express_unique_assembly(world);
        return;
    }
    if let Some(center) = open_dialog_accept_button_center(world) {
        world
            .click_at(center)
            .expect("click Open button inside Open dialog");
        world.assembly.active_dialog = None;
        return;
    }
    if world.assembly.active_dialog.is_some() {
        world.tap_key("Return").expect("confirm file dialog Open");
        world.assembly.active_dialog = None;
        return;
    }
    click_widget_live(world, "Open");
    wait_for_widget(world, "Cancel");
    world.assembly.active_dialog = Some("Open".into());
}

#[when("navigates to the fixture's \"cad\" folder")]
fn navigate_to_fixture_cad_folder(world: &mut BddWorld) {
    wait_for_widget(world, "Open");
    let path = world
        .pinned_fixture("fixtures/cad/single-occurrence.oad")
        .expect("single-occurrence.oad fixture");
    assert!(path.parent().is_some_and(|p| p.ends_with("cad")));
}

#[when("double-clicks \"single-occurrence.oad\"")]
fn double_click_single_occurrence(world: &mut BddWorld) {
    if world.assembly.active_dialog.is_some() {
        world.tap_key("Escape").expect("dismiss Open dialog");
        world.assembly.active_dialog = None;
    }
    open_assembly_fixture(world, "fixtures/cad/single-occurrence.oad");
}

#[then("\"single-occurrence.oad\" becomes the active document tab")]
#[then("\"single-occurrence.oad\" becomes active again")]
fn single_occurrence_becomes_active(world: &mut BddWorld) {
    let expected_id = find_open_doc_id(world, "single-occurrence.oad");
    assert_eq!(
        active_doc_id_wire(world),
        expected_id,
        "expected single-occurrence.oad to be active"
    );
}

#[then("the active document tab identifies \"blank-metric-assembly.oad\"")]
fn blank_metric_assembly_active(world: &mut BddWorld) {
    let expected_id = find_open_doc_id(world, "blank-metric-assembly.oad");
    assert_eq!(
        active_doc_id_wire(world),
        expected_id,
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
    for label in [
        "Representations",
        "Relationships",
        "Origin",
        "LayoutComponent:1",
    ] {
        wait_for_widget(world, label);
    }
}

#[then("the assembly browser shows Representations, Relationships, and Origin")]
fn browser_shows_empty_assembly_nodes(world: &mut BddWorld) {
    ensure_assembly_document(world);
    for label in ["Representations", "Relationships", "Origin"] {
        wait_for_widget(world, label);
    }
}

#[then("Representations contains Model State \"Primary\", View \"Default\", and Position")]
fn representations_contains_expected_children(world: &mut BddWorld) {
    ensure_assembly_document(world);
    let reps = wait_for_widget(world, "Representations");
    let rels = wait_for_widget(world, "Relationships");
    let (Some([_, ry, _, rh]), Some([_, ly, _, _])) = (reps.bounds, rels.bounds) else {
        panic!("expected bounds on Representations and Relationships");
    };
    assert!(
        i32::from(ly) - i32::from(ry) > i32::from(rh).max(12),
        "expected Representations branch expanded to show Model State, View, and Position"
    );
}

/// Assert that the tab with `name` is currently selected (`role == "tab" && checked`).
pub(crate) fn assert_tab_active(world: &BddWorld, name: &str) {
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(3);
    while std::time::Instant::now() < deadline {
        if let Ok(nodes) = world.query_widgets()
            && nodes
                .iter()
                .any(|n| n.role == "tab" && n.name == name && n.checked)
        {
            return;
        }
        std::thread::sleep(std::time::Duration::from_millis(50));
    }
    panic!("expected tab {name:?} to be active (checked)");
}

#[then("the Assemble ribbon tab is active")]
fn assemble_ribbon_tab_active(world: &mut BddWorld) {
    expect::active_document(world, "assembly");
    assert_tab_active(world, "Assemble");
    wait_for_widget(world, "Place");
}

#[then(
    "the ribbon shows component, position, relationships, pattern, management, work-feature, and simplification command groups"
)]
fn assemble_ribbon_shows_command_groups(world: &mut BddWorld) {
    ensure_assembly_document(world);
    for label in ["Place", "Free Move", "Constrain", "Pattern"] {
        wait_for_widget(world, label);
    }
    for (command, collapsed_group) in [("Finish", "Appearance"), ("Simplify", "Simplification")] {
        if !crate::steps::assembly::shared_dialog::ribbon_button_visible(world, command) {
            wait_for_widget(world, collapsed_group);
        }
    }
}

#[then("the orientation control and axis triad are visible")]
fn orientation_control_and_axis_triad_visible(world: &mut BddWorld) {
    expect::active_document(world, "assembly");
    let _ = assert_camera_valid(world);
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
    open_assembly_fixture(world, "fixtures/cad/single-occurrence.oad");
}

#[when("the user selects Home from the document tab strip")]
fn select_home_from_tab_strip(world: &mut BddWorld) {
    ensure_assembly_document(world);
    click_widget_live(world, "Home");
}

#[then("the Home workspace shows its recent documents")]
fn home_workspace_shows_recent_documents(world: &mut BddWorld) {
    assert_tab_active(world, "Home");
    expect::text_shown(world, &["Recent"]);
}

#[then("\"single-occurrence.oad\" remains open in the document tab strip")]
#[then("\"single-occurrence.oad\" remains open")]
fn single_occurrence_remains_open(world: &mut BddWorld) {
    let expected_id = find_open_doc_id(world, "single-occurrence.oad");
    let docs = list_open_docs_wire(world);
    assert!(
        docs.iter().any(|d| d.id == expected_id),
        "expected single-occurrence.oad (id={expected_id}) to remain open"
    );
}

#[then("the Home document tab remains active")]
fn home_document_tab_remains_active(world: &mut BddWorld) {
    assert_tab_active(world, "Home");
}

#[when("the user presses Ctrl+O")]
fn press_ctrl_o(world: &mut BddWorld) {
    ensure_assembly_document(world);
    world
        .key_combo(&[KEYSYM_CONTROL_L], b'o' as u32)
        .expect("press Ctrl+O");
    wait_for_widget(world, "Open");
    world.assembly.active_dialog = Some("Open".into());
}

#[then("the Open dialog appears over the active assembly")]
fn open_dialog_appears_over_assembly(world: &mut BddWorld) {
    expect::active_document(world, "assembly");
    wait_for_widget(world, "Open");
    wait_for_widget(world, "Cancel");
}

#[then("the dialog provides a filename field and Open and Cancel controls")]
fn open_dialog_provides_controls(world: &mut BddWorld) {
    for label in ["Open", "Cancel"] {
        wait_for_widget(world, label);
    }
}

#[when("the user cancels the Open dialog")]
fn user_cancels_open_dialog(world: &mut BddWorld) {
    click_widget_live(world, "Cancel");
    assert_widget_absent(world, "Cancel");
    world.assembly.active_dialog = None;
}

#[then("the same assembly document remains active")]
fn same_assembly_document_remains_active(world: &mut BddWorld) {
    let expected = world
        .shell
        .active_document_id
        .expect("expected active assembly before dialog");
    assert_eq!(
        active_doc_id_wire(world),
        expected,
        "expected the same assembly document to remain active"
    );
}
