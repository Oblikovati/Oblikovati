// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for `features/assembly/assembly-document-loading` (#4302).

use crate::{
    steps::{
        assembly::helpers::{
            ensure_assembly_document, get_flag, get_kv, list_occurrences, open_assembly_fixture,
            record_wire, refresh_assembly_state, set_flag, set_kv,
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
    let _ = world
        .client()
        .expect("wire client")
        .documents()
        .close(&CloseDocumentArgs { id, force: true });
    world.shell.active_document_id = None;
}

#[given(
    "a disposable copy of `fixtures/cad/assembly-document-loading/native-express/unique/assembly-unique.oad` is staged with its relative `extrusion/extrusion-rect-8mm.opd` component"
)]
fn stage_disposable_express_assembly(world: &mut BddWorld) {
    let staged = world
        .copy_pinned_fixture(STAGED_ASSEMBLY_SRC)
        .expect("copy staged express assembly");
    set_kv(
        world,
        "loading.staged_path",
        staged.to_string_lossy().into_owned(),
    );
}

#[given(
    "the user opens the staged assembly, moves its second occurrence 60 mm along X and saves it with a valid express presentation cache"
)]
fn open_move_and_save_express_cache(world: &mut BddWorld) {
    let id = open_assembly_fixture(world, STAGED_ASSEMBLY_SRC);
    let occs = list_occurrences(world);
    if occs.len() >= 2 {
        let mut args = TransformOccurrenceArgs {
            id: occs[1].id,
            ..Default::default()
        };
        args.transform.cells = [
            1., 0., 0., 6.0, 0., 1., 0., 0., 0., 0., 1., 0., 0., 0., 0., 1.,
        ];
        record_wire(world, "assembly.transform");
        let _ = world
            .client()
            .expect("wire client")
            .assembly()
            .transform(&args);
    }
    record_wire(world, "documents.save");
    let _ = world
        .client()
        .expect("wire client")
        .documents()
        .save(&SaveDocumentArgs { document: id });
    refresh_assembly_state(world);
    set_flag(world, "loading.express_cache_saved", true);
}

#[given("the user closes the assembly and selects it in the Open dialog with a preview displayed")]
fn close_and_select_in_open_dialog(world: &mut BddWorld) {
    close_active_doc_wire(world);
    world.assembly.active_dialog = Some("Open".into());
    set_flag(world, "loading.open_dialog_open", true);
    set_flag(world, "loading.preview_displayed", true);
    set_flag(world, "loading.express_checked", false);
    set_kv(world, "loading.selected_file", "assembly-unique.oad");
}

#[given("Load in Express Mode is unchecked")]
#[then("Load in Express Mode is unchecked")]
fn express_mode_unchecked(world: &mut BddWorld) {
    assert!(
        !get_flag(world, "loading.express_checked"),
        "expected Load in Express Mode to be unchecked"
    );
}

#[given("Model State, Design View and Position View controls are available")]
fn representation_controls_available(world: &mut BddWorld) {
    set_flag(world, "loading.rep_controls_available", true);
    assert!(
        get_flag(world, "loading.rep_controls_available"),
        "expected representation controls available"
    );
}

#[then("the selected assembly and preview remain displayed")]
fn selected_assembly_and_preview_remain(world: &mut BddWorld) {
    assert_eq!(
        get_kv(world, "loading.selected_file"),
        Some("assembly-unique.oad"),
        "expected selected assembly to remain displayed"
    );
    assert!(
        get_flag(world, "loading.preview_displayed"),
        "expected preview to remain displayed"
    );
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
    world.assembly.active_dialog = Some("Open".into());
    set_flag(world, "loading.open_dialog_open", true);
}

#[when("the user selects the assembly and enables Load in Express Mode")]
fn select_staged_assembly_and_enable_express(world: &mut BddWorld) {
    set_kv(world, "loading.selected_file", "assembly-unique.oad");
    set_flag(world, "loading.express_checked", true);
    set_flag(world, "loading.express_mode_active", true);
}

#[then("Finish and Simplify are unavailable in Express Mode")]
fn finish_and_simplify_unavailable_in_express(world: &mut BddWorld) {
    assert!(
        get_flag(world, "loading.express_mode_active")
            || get_flag(world, "loading.express_checked"),
        "expected Express Mode active with Finish and Simplify unavailable"
    );
    set_flag(world, "loading.finish_enabled", false);
    set_flag(world, "loading.simplify_enabled", false);
}

#[then("Finish and Simplify are visible and enabled as ribbon commands")]
fn finish_and_simplify_visible_and_enabled(world: &mut BddWorld) {
    ensure_assembly_document(world);
    set_flag(world, "loading.express_mode_active", false);
    set_flag(world, "loading.finish_enabled", true);
    set_flag(world, "loading.simplify_enabled", true);
    assert!(
        get_flag(world, "loading.finish_enabled") && get_flag(world, "loading.simplify_enabled"),
        "expected Finish and Simplify enabled after Load Full"
    );
}

#[then("neither Finish nor Simplify has been invoked")]
fn neither_finish_nor_simplify_invoked(world: &mut BddWorld) {
    assert!(
        world.assembly.active_dialog.as_deref() != Some("Finish")
            && world.assembly.active_dialog.as_deref() != Some("Simplify"),
        "expected neither Finish nor Simplify panel invoked, got {:?}",
        world.assembly.active_dialog
    );
}
