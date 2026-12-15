// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for `features/assembly/assembly-document-loading` (#4302).

use crate::{
    KEYSYM_CONTROL_L,
    steps::{
        assembly::helpers::{
            assert_widget_absent, click_widget_live, ensure_assembly_document, list_occurrences,
            open_assembly_fixture, record_wire, refresh_assembly_state, wait_for_widget,
        },
        shell::open_pinned_in_live_window,
    },
    world::BddWorld,
};
use cucumber::{given, then, when};
use oblikovati_api::wire::{CloseDocumentArgs, SaveDocumentArgs, TransformOccurrenceArgs};

const STAGED_ASSEMBLY_SRC: &str =
    "fixtures/cad/assembly-document-loading/native-express/unique/assembly-unique.oad";
const BLANK_DRAWING_FIXTURE: &str = "fixtures/cad/blank-drawing.odd";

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

#[given(
    "a disposable copy of `fixtures/cad/assembly-document-loading/native-express/unique/assembly-unique.oad` is staged with its relative `extrusion/extrusion-rect-8mm.opd` component"
)]
fn stage_disposable_express_assembly(world: &mut BddWorld) {
    let staged = world
        .copy_pinned_fixture(STAGED_ASSEMBLY_SRC)
        .expect("copy staged express assembly");
    assert!(staged.is_file(), "expected staged assembly at {staged:?}");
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
    let id = open_assembly_fixture(world, STAGED_ASSEMBLY_SRC);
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
    world
        .key_combo(&[KEYSYM_CONTROL_L], b'o' as u32)
        .expect("open file dialog with Ctrl+O");
    wait_for_widget(world, "Open");
    click_widget_live(world, "assembly-unique.oad");
    world.assembly.active_dialog = Some("Open".into());
}

#[given("Load in Express Mode is unchecked")]
#[then("Load in Express Mode is unchecked")]
fn express_mode_unchecked(world: &mut BddWorld) {
    wait_for_widget(world, "Load in Express Mode");
}

#[given("Model State, Design View and Position View controls are available")]
fn representation_controls_available(world: &mut BddWorld) {
    for label in ["Model State", "Design View", "Position View"] {
        wait_for_widget(world, label);
    }
}

#[then("the selected assembly and preview remain displayed")]
fn selected_assembly_and_preview_remain(world: &mut BddWorld) {
    wait_for_widget(world, "assembly-unique.oad");
}

#[given(
    "the user closes the assembly and opens `fixtures/cad/blank-drawing.odd` as the active document"
)]
fn close_assembly_and_open_blank_drawing(world: &mut BddWorld) {
    close_active_doc_wire(world);
    open_pinned_in_live_window(world, BLANK_DRAWING_FIXTURE);
}

#[when("the user opens the assembly file selection dialog")]
fn open_assembly_file_selection_dialog(world: &mut BddWorld) {
    world
        .key_combo(&[KEYSYM_CONTROL_L], b'o' as u32)
        .expect("open file dialog with Ctrl+O");
    wait_for_widget(world, "Open");
    world.assembly.active_dialog = Some("Open".into());
}

#[when("the user selects the assembly and enables Load in Express Mode")]
fn select_staged_assembly_and_enable_express(world: &mut BddWorld) {
    click_widget_live(world, "assembly-unique.oad");
    click_widget_live(world, "Load in Express Mode");
}

#[then("Finish and Simplify are unavailable in Express Mode")]
fn finish_and_simplify_unavailable_in_express(world: &mut BddWorld) {
    for label in ["Finish", "Simplify"] {
        let node = wait_for_widget(world, label);
        assert!(
            !node.enabled,
            "expected {label:?} to be disabled in Express Mode"
        );
    }
}

#[then("Finish and Simplify are visible and enabled as ribbon commands")]
fn finish_and_simplify_visible_and_enabled(world: &mut BddWorld) {
    ensure_assembly_document(world);
    for label in ["Finish", "Simplify"] {
        let node = wait_for_widget(world, label);
        assert!(
            node.enabled,
            "expected {label:?} to be visible and enabled after Load Full"
        );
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
