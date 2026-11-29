// SPDX-License-Identifier: GPL-2.0-only
//! Live Wayland Cucumber step bindings for `assembly/assembly-document-loading`.
use super::*;
use cucumber::{given, then, when};
use oblikovati_api::{
    client::Client,
    types::{DOCUMENT_DRAWING, Matrix},
    wire::{CloseDocumentArgs, SaveDocumentArgs, TransformOccurrenceArgs},
};
use std::path::PathBuf;

const STAGED_ASSEMBLY_SRC: &str =
    "fixtures/cad/assembly-document-loading/native-express/unique/assembly-unique.oad";
const STAGED_COMPONENT_SRC: &str =
    "fixtures/cad/assembly-document-loading/native-express/unique/extrusion/extrusion-rect-8mm.opd";
const BLANK_DRAWING_FIXTURE: &str = "fixtures/cad/blank-drawing.odd";
const STAGED_ASSEMBLY_FILE: &str = "assembly-unique.oad";
const STAGED_COMPONENT_REL: &str = "extrusion/extrusion-rect-8mm.opd";
const EXPRESS: &str = "Load in Express Mode";

fn settle(world: &mut ApplicationWorld) {
    world.pump(Vec::new());
    world.pump(Vec::new());
}

fn fixture_path(relative: &str) -> PathBuf {
    let path = scenario_root().join(relative);
    assert!(path.is_file(), "expected published fixture at {path:?}");
    path
}

fn staged_assembly_path(world: &ApplicationWorld) -> PathBuf {
    world
        .saved_path
        .clone()
        .expect("expected staged assembly path")
}

fn translation_x_cm(dx_cm: f64) -> Matrix {
    Matrix {
        cells: [
            1., 0., 0., dx_cm, 0., 1., 0., 0., 0., 0., 1., 0., 0., 0., 0., 1.,
        ],
    }
}

#[given(
    "a disposable copy of `fixtures/cad/assembly-document-loading/native-express/unique/assembly-unique.oad` is staged with its relative `extrusion/extrusion-rect-8mm.opd` component"
)]
fn stage_disposable_express_assembly(world: &mut ApplicationWorld) {
    let stage = world.scratch_folder().join("staged-express");
    let extrusion_dir = stage.join("extrusion");
    fs::create_dir_all(&extrusion_dir).expect("create staged express folder");
    let assembly_dst = stage.join(STAGED_ASSEMBLY_FILE);
    let component_dst = extrusion_dir.join("extrusion-rect-8mm.opd");
    fs::copy(fixture_path(STAGED_ASSEMBLY_SRC), &assembly_dst)
        .expect("copy assembly-unique.oad to disposable staging folder");
    fs::copy(fixture_path(STAGED_COMPONENT_SRC), &component_dst)
        .expect("copy extrusion-rect-8mm.opd to disposable staging folder");
    world.saved_path = Some(assembly_dst);
}

#[given(
    "the user opens the staged assembly, moves its second occurrence 60 mm along X and saves it with a valid express presentation cache"
)]
fn open_move_and_save_express_cache(world: &mut ApplicationWorld) {
    let path = staged_assembly_path(world);
    world.open_fixture(&path);
    settle(world);
    let assembly = world.active_id();
    let occurrences = Client::new(world.app().owner.document_host())
        .assembly()
        .occurrences(&Default::default())
        .expect("query staged assembly occurrences")
        .occurrences
        .expect("expected occurrences list");
    assert!(
        occurrences.len() >= 2,
        "expected at least 2 occurrences in staged assembly, got {occurrences:?}"
    );
    let second = &occurrences[1];
    let moved = Client::new(world.app().owner.document_host())
        .assembly()
        .transform(&TransformOccurrenceArgs {
            id: second.id,
            transform: translation_x_cm(6.0),
        })
        .expect("move second occurrence 60 mm along X")
        .occurrence;
    assert!(
        (moved.transform.cells[3] - 6.0).abs() < 1e-6,
        "expected 6.0 cm (60 mm) X translation, got {:?}",
        moved.transform.cells
    );
    settle(world);
    let part = world
        .app()
        .owner
        .documents()
        .document_reference(assembly, STAGED_COMPONENT_REL)
        .expect("resolve relative component document reference");
    for id in [part, assembly] {
        let saved = Client::new(world.app().owner.document_host())
            .documents()
            .save(&SaveDocumentArgs { document: id })
            .expect("save staged document for express cache");
        assert!(
            saved.warnings.unwrap_or_default().is_empty(),
            "unexpected save warnings while building express cache"
        );
    }
    settle(world);
    let bytes = fs::read(&path).expect("read saved staged assembly");
    let package =
        oblikovati_persistence::package::DocumentPackage::decode(&bytes).expect("decode package");
    let view = package
        .restore_saved_assembly_view()
        .expect("validate saved assembly view")
        .expect("expected valid express presentation cache after save");
    assert!(
        !view.triangles.is_empty(),
        "expected cached presentation triangles in express cache"
    );
}

fn close_active_assembly(world: &mut ApplicationWorld) {
    let assembly = world.active_id();
    Client::new(world.app().owner.document_host())
        .documents()
        .close(&CloseDocumentArgs {
            id: assembly,
            force: true,
        })
        .expect("close staged assembly");
    settle(world);
}

#[given("the user closes the assembly and selects it in the Open dialog with a preview displayed")]
fn close_and_select_in_open_dialog(world: &mut ApplicationWorld) {
    close_active_assembly(world);
    let path = staged_assembly_path(world);
    let folder = path.parent().expect("staged assembly parent folder");
    document_opening::open_dialog(world);
    document_opening::look_in(world, folder);
    document_opening::select_row(world, STAGED_ASSEMBLY_FILE);
    settle(world);
    world.expect_no_text("No preview image");
}

#[given("Load in Express Mode is unchecked")]
#[then("Load in Express Mode is unchecked")]
fn express_mode_unchecked(world: &mut ApplicationWorld) {
    assert!(!world.checked(EXPRESS), "expected {EXPRESS:?} unchecked");
}

#[given("Model State, Design View and Position View controls are available")]
fn representation_controls_available(world: &mut ApplicationWorld) {
    assert!(
        world.run_is_enabled("Model State: Primary"),
        "expected Model State available"
    );
    assert!(
        world.run_is_enabled("Design View"),
        "expected Design View available"
    );
    assert!(
        world.run_is_enabled("Position View: Primary"),
        "expected Position View available"
    );
}

#[then("the selected assembly and preview remain displayed")]
fn selected_assembly_and_preview_remain(world: &mut ApplicationWorld) {
    world.expect_text("Look in");
    let shown = document_opening::file_name_shown(world);
    assert!(
        shown.contains(STAGED_ASSEMBLY_FILE),
        "expected filename field to identify {STAGED_ASSEMBLY_FILE:?}; saw {shown:?}"
    );
    world.expect_no_text("No preview image");
}

#[given(
    "the user closes the assembly and opens `fixtures/cad/blank-drawing.odd` as the active document"
)]
fn close_assembly_and_open_blank_drawing(world: &mut ApplicationWorld) {
    close_active_assembly(world);
    let drawing_path = fixture_path(BLANK_DRAWING_FIXTURE);
    world.open_fixture(&drawing_path);
    settle(world);
    let state = world.state();
    assert_eq!(
        state.document_type,
        Some(DOCUMENT_DRAWING),
        "expected blank-drawing.odd to open as an active drawing"
    );
    world.other_document = state.document;
}

#[when("the user opens the assembly file selection dialog")]
fn open_assembly_file_selection_dialog(world: &mut ApplicationWorld) {
    document_opening::open_dialog(world);
}

#[when("the user selects the assembly and enables Load in Express Mode")]
fn select_staged_assembly_and_enable_express(world: &mut ApplicationWorld) {
    let path = staged_assembly_path(world);
    let folder = path.parent().expect("staged assembly parent folder");
    document_opening::look_in(world, folder);
    document_opening::select_row(world, STAGED_ASSEMBLY_FILE);
    world.click_text(EXPRESS);
    settle(world);
    assert!(world.checked(EXPRESS), "expected {EXPRESS:?} checked");
}

#[then("Finish and Simplify are unavailable in Express Mode")]
fn finish_and_simplify_unavailable_in_express(world: &mut ApplicationWorld) {
    for label in ["Finish", "Simplify"] {
        world.expect_text(label);
        assert!(
            !world.run_is_enabled(label),
            "expected {label:?} to be disabled in Express Mode"
        );
    }
}

#[then("Finish and Simplify are visible and enabled as ribbon commands")]
fn finish_and_simplify_visible_and_enabled(world: &mut ApplicationWorld) {
    for label in ["Finish", "Simplify"] {
        world.expect_text(label);
        assert!(
            world.run_is_enabled(label),
            "expected {label:?} to be enabled after Load Full"
        );
    }
}

#[then("neither Finish nor Simplify has been invoked")]
fn neither_finish_nor_simplify_invoked(_world: &mut ApplicationWorld) {
    assert!(
        diagnostics::window_geometry("Finish").is_none(),
        "expected Finish panel not to have been invoked"
    );
    assert!(
        diagnostics::window_geometry("Simplify").is_none(),
        "expected Simplify panel not to have been invoked"
    );
}
