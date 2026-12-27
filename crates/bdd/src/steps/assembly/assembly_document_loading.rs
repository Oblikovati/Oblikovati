// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for `features/assembly/assembly-document-loading` (#4302).

use crate::{
    steps::{
        assembly::helpers::{
            assert_widget_absent, capture_assembly_frame, click_widget_live,
            ensure_assembly_document, list_occurrences, record_wire, refresh_assembly_state,
            wait_for_widget, wait_for_widget_checked,
        },
        shell::open_document_wire,
    },
    world::BddWorld,
};
use cucumber::{given, then, when};
use oblikovati_api::wire::{CloseDocumentArgs, SaveDocumentArgs, TransformOccurrenceArgs};

const STAGED_ASSEMBLY_SRC: &str =
    "fixtures/cad/assembly-document-loading/native-express/unique/assembly-unique.oad";
const BLANK_DRAWING_FIXTURE: &str = "fixtures/cad/blank-drawing.odd";

fn staged_assembly_path(world: &BddWorld) -> std::path::PathBuf {
    world
        .scratch_dir
        .as_ref()
        .expect("staged fixture dir")
        .path()
        .join(STAGED_ASSEMBLY_SRC)
}

fn select_staged_file_in_open_dialog(world: &mut BddWorld) {
    let staged = staged_assembly_path(world);
    assert!(staged.is_file(), "expected staged assembly at {staged:?}");
    std::thread::sleep(std::time::Duration::from_millis(120));
    world
        .type_text(&staged.to_string_lossy())
        .expect("type staged assembly path");
    std::thread::sleep(std::time::Duration::from_millis(150));
}

fn close_active_doc_wire(world: &mut BddWorld) {
    let Some(id) = world.shell.active_document_id else {
        return;
    };
    record_wire(world, "documents.close");
    world
        .client()
        .expect("wire client")
        .documents()
        .close(&CloseDocumentArgs { id, force: true })
        .expect("documents.close should succeed");
    world.shell.active_document_id = None;
}

fn dismiss_open_dialog_if_present(world: &mut BddWorld) {
    if world.process.is_some() && world.find_widget("Load in Express Mode").is_ok() {
        let _ = click_widget_live(world, "Cancel");
        assert_widget_absent(world, "Load in Express Mode");
    }
}

#[given(
    "a disposable copy of `fixtures/cad/assembly-document-loading/native-express/unique/assembly-unique.oad` is staged with its relative `extrusion/extrusion-rect-8mm.opd` component"
)]
fn stage_disposable_express_assembly(world: &mut BddWorld) {
    dismiss_open_dialog_if_present(world);
    let staged = world
        .copy_pinned_fixture(STAGED_ASSEMBLY_SRC)
        .expect("copy staged express assembly");
    assert!(staged.is_file(), "expected staged assembly at {staged:?}");
    let comp_src = world
        .pinned_fixture("fixtures/cad/extrusion/extrusion-rect-8mm.opd")
        .expect("pinned extrusion-rect-8mm.opd");
    let comp_dst = staged
        .parent()
        .expect("staged assembly parent")
        .join("extrusion")
        .join("extrusion-rect-8mm.opd");
    if let Some(dir) = comp_dst.parent() {
        std::fs::create_dir_all(dir).expect("create relative extrusion dir");
    }
    std::fs::copy(&comp_src, &comp_dst).expect("copy relative extrusion-rect-8mm.opd");
}

fn translate_occurrence_x_wire(world: &mut BddWorld, occ_id: u64, delta_cm: f64) {
    let mut args = TransformOccurrenceArgs {
        id: occ_id,
        ..Default::default()
    };
    args.transform.cells = [
        1., 0., 0., delta_cm, 0., 1., 0., 0., 0., 0., 1., 0., 0., 0., 0., 1.,
    ];
    record_wire(world, "assembly.transform");
    world
        .client()
        .expect("wire client")
        .assembly()
        .transform(&args)
        .expect("assembly.transform should succeed");
}

#[given(
    "the user opens the staged assembly, moves its second occurrence 60 mm along X and saves it with a valid express presentation cache"
)]
fn open_move_and_save_express_cache(world: &mut BddWorld) {
    if world.process.is_none() {
        world.launch_app(&[]).expect("launch live window");
    }
    let staged = staged_assembly_path(world);
    let id = open_document_wire(world, &staged);
    refresh_assembly_state(world);
    let occs = list_occurrences(world);
    assert!(occs.len() >= 2, "expected at least 2 occurrences");
    translate_occurrence_x_wire(world, occs[1].id, 6.0);
    record_wire(world, "documents.save");
    world
        .client()
        .expect("wire client")
        .documents()
        .save(&SaveDocumentArgs { document: id })
        .expect("documents.save should succeed");
    refresh_assembly_state(world);
}

#[given("the user closes the assembly and selects it in the Open dialog with a preview displayed")]
fn close_and_select_in_open_dialog(world: &mut BddWorld) {
    close_active_doc_wire(world);
    click_widget_live(world, "Open");
    std::thread::sleep(std::time::Duration::from_millis(120));
    select_staged_file_in_open_dialog(world);
    world.assembly.active_dialog = Some("Open".into());
}

#[given("Load in Express Mode is unchecked")]
#[then("Load in Express Mode is unchecked")]
fn express_mode_unchecked(world: &mut BddWorld) {
    assert!(
        !wait_for_widget(world, "Load in Express Mode").checked,
        "expected Load in Express Mode to be unchecked"
    );
    capture_assembly_frame(world, "assembly-loading-express-unchecked");
}

#[given("Model State, Design View and Position View controls are available")]
fn representation_controls_available(world: &mut BddWorld) {
    for label in ["Model State", "Design View", "Position View"] {
        assert!(
            wait_for_widget(world, label).enabled,
            "expected {label:?} control to be enabled"
        );
    }
    capture_assembly_frame(world, "assembly-loading-repr-controls");
}

fn wait_for_enabled_state(world: &BddWorld, query: &str, expected: bool) {
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(3);
    while std::time::Instant::now() < deadline {
        if let Ok(node) = world.find_widget(query)
            && node.enabled == expected
        {
            return;
        }
        std::thread::sleep(std::time::Duration::from_millis(50));
    }
    panic!("expected widget {query:?} to reach enabled={expected}");
}

#[when("the user selects Load in Express Mode")]
fn user_selects_load_in_express_mode(world: &mut BddWorld) {
    let _ = click_widget_live(world, "Load in Express Mode");
    let _ = wait_for_widget_checked(world, "Load in Express Mode", true);
    capture_assembly_frame(world, "assembly-loading-express-selected");
}

#[when("the user clears Load in Express Mode")]
fn user_clears_load_in_express_mode(world: &mut BddWorld) {
    let _ = click_widget_live(world, "Load in Express Mode");
    let _ = wait_for_widget_checked(world, "Load in Express Mode", false);
    capture_assembly_frame(world, "assembly-loading-express-cleared");
}

#[then("Design View and Position View become unavailable")]
fn design_and_position_view_unavailable(world: &mut BddWorld) {
    wait_for_enabled_state(world, "Design View", false);
    wait_for_enabled_state(world, "Position View", false);
    capture_assembly_frame(world, "assembly-loading-views-disabled");
}

#[then("Design View and Position View become available again")]
fn design_and_position_view_available_again(world: &mut BddWorld) {
    wait_for_enabled_state(world, "Design View", true);
    wait_for_enabled_state(world, "Position View", true);
    capture_assembly_frame(world, "assembly-loading-views-enabled");
}

#[then("Model State remains available")]
fn model_state_remains_available(world: &mut BddWorld) {
    assert!(
        wait_for_widget(world, "Model State").enabled,
        "expected Model State to remain enabled"
    );
    capture_assembly_frame(world, "assembly-loading-model-state-enabled");
}

#[then("the assembly preview remains displayed")]
#[then("the selected assembly and preview remain displayed")]
fn selected_assembly_and_preview_remain(world: &mut BddWorld) {
    let _ = wait_for_widget(world, "Open");
    let _ = wait_for_widget(world, "Cancel");
    let _ = wait_for_widget(world, "Load in Express Mode");
    assert_eq!(
        world.assembly.active_dialog.as_deref(),
        Some("Open"),
        "expected Open dialog with preview to remain active"
    );
    capture_assembly_frame(world, "assembly-loading-preview");
}

#[given(
    "the user closes the assembly and opens `fixtures/cad/blank-drawing.odd` as the active document"
)]
fn close_assembly_and_open_blank_drawing(world: &mut BddWorld) {
    close_active_doc_wire(world);
    let drawing = world
        .scratch_dir
        .as_ref()
        .expect("staged fixture dir")
        .path()
        .join(BLANK_DRAWING_FIXTURE);
    let _ = open_document_wire(world, &drawing);
}

#[when("the user opens the assembly file selection dialog")]
fn open_assembly_file_selection_dialog(world: &mut BddWorld) {
    click_widget_live(world, "Open");
    std::thread::sleep(std::time::Duration::from_millis(120));
    world.assembly.active_dialog = Some("Open".into());
}

#[when("the user selects the assembly and enables Load in Express Mode")]
fn select_staged_assembly_and_enable_express(world: &mut BddWorld) {
    select_staged_file_in_open_dialog(world);
    let _ = click_widget_live(world, "Load in Express Mode");
    let _ = wait_for_widget_checked(world, "Load in Express Mode", true);
    world.assembly.active_dialog = Some("Open-Express".into());
    capture_assembly_frame(world, "assembly-loading-enable-express");
}

#[then("the assembly opens in a new active document tab")]
fn assembly_opens_in_new_active_tab(world: &mut BddWorld) {
    let docs = world
        .client()
        .expect("wire client")
        .documents()
        .list()
        .expect("documents.list should succeed")
        .documents
        .unwrap_or_default();
    let active = docs
        .into_iter()
        .find(|d| d.active)
        .expect("expected active assembly document tab");
    assert_eq!(
        active.type_, "assembly",
        "expected active tab to be an assembly, got {}",
        active.type_
    );
    world.shell.active_document_id = Some(active.id);
    world.shell.active_document_name = Some(active.name);
}

#[then("its component geometry is visible in the viewport")]
fn component_geometry_is_visible(world: &mut BddWorld) {
    wait_for_widget(world, "LayoutComponent:1");
    let occs = list_occurrences(world);
    assert!(
        occs.iter()
            .any(|o| o.name == "LayoutComponent:1" && o.visible),
        "expected visible LayoutComponent:1 occurrence, got {occs:?}"
    );
    capture_assembly_frame(world, "assembly-loading-express-geometry");
}

#[then("the assembly browser lists its components")]
fn assembly_browser_lists_components(world: &mut BddWorld) {
    wait_for_widget(world, "LayoutComponent:1");
    wait_for_widget(world, "LayoutComponent:2");
}

#[then("the assembly ribbon offers Load Full")]
fn assembly_ribbon_offers_load_full(world: &mut BddWorld) {
    wait_for_widget(world, "Load Full");
}

#[then("the drawing tab remains available")]
fn drawing_tab_remains_available(world: &mut BddWorld) {
    let docs = world
        .client()
        .expect("wire client")
        .documents()
        .list()
        .expect("documents.list should succeed")
        .documents
        .unwrap_or_default();
    assert!(
        docs.len() >= 2,
        "expected drawing tab to remain open alongside assembly, got {} docs",
        docs.len()
    );
}

#[when("the user chooses Load Full")]
fn user_chooses_load_full(world: &mut BddWorld) {
    click_widget_live(world, "Load Full");
}

#[then("the assembly remains active with its component geometry displayed")]
fn assembly_remains_active_with_geometry(world: &mut BddWorld) {
    assert_widget_absent(world, "Load Full");
    assert!(!list_occurrences(world).is_empty(), "expected occurrences");
    capture_assembly_frame(world, "assembly-loading-full-geometry");
}

#[then("Load Full is no longer displayed in the ribbon")]
fn load_full_no_longer_displayed(world: &mut BddWorld) {
    assert_widget_absent(world, "Load Full");
}

fn assert_ribbon_command_enabled(
    world: &mut BddWorld,
    label: &str,
    collapsed_group: &str,
    expected_enabled: bool,
    context: &str,
) {
    let opened_popup = crate::steps::assembly::shared_dialog::open_ribbon_group_if_collapsed(
        world,
        label,
        collapsed_group,
    );
    let node = wait_for_widget(world, label);
    assert_eq!(
        node.enabled, expected_enabled,
        "expected {label:?} enabled={expected_enabled} {context}"
    );
    if opened_popup {
        world.tap_key("Escape").expect("dismiss ribbon group popup");
    }
}

#[then("Finish and Simplify are unavailable in Express Mode")]
fn finish_and_simplify_unavailable_in_express(world: &mut BddWorld) {
    for (label, group) in [("Finish", "Appearance"), ("Simplify", "Simplification")] {
        assert_ribbon_command_enabled(world, label, group, false, "in Express Mode");
    }
}

#[then("Finish and Simplify are visible and enabled as ribbon commands")]
fn finish_and_simplify_visible_and_enabled(world: &mut BddWorld) {
    ensure_assembly_document(world);
    for (label, group) in [("Finish", "Appearance"), ("Simplify", "Simplification")] {
        assert_ribbon_command_enabled(world, label, group, true, "after Load Full");
    }
}

#[then("neither Finish nor Simplify has been invoked")]
fn neither_finish_nor_simplify_invoked(world: &mut BddWorld) {
    assert_widget_absent(world, "Export all Finish Parameters");
    assert!(
        world.assembly.active_dialog.as_deref() != Some("Finish")
            && world.assembly.active_dialog.as_deref() != Some("Simplify"),
        "expected neither Finish nor Simplify panel invoked, got {:?}",
        world.assembly.active_dialog
    );
}
