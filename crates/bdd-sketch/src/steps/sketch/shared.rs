// SPDX-License-Identifier: GPL-2.0-only
//! Deduplicated black-box wire RPC, fixture, and OS-input helpers shared across all
//! 9 2D Sketch BDD step groups (#4306).

use crate::{
    mm_point,
    steps::{
        expect,
        shell::{open_document_wire, open_pinned_in_live_window},
    },
    wait::wait_for,
    world::BddWorld,
};
use oblikovati_api::{
    types::{FRONT_VIEW_ORIENTATION, RIGHT_VIEW_ORIENTATION, TOP_VIEW_ORIENTATION},
    wire::{
        AddSketchEntityArgs, AllConstraintGlyphsVisibilityArgs, CloseDocumentArgs,
        SaveDocumentAsArgs, SetOrientationArgs, SketchArgs,
    },
};
pub(crate) use oblikovati_bdd_core::steps::sketch::shared::{
    active_sketch_index, click_ui, edit_and_sync, ensure_active_sketch, invoke_command,
    invoke_tool, open_ribbon_tool, resolve_or_create_sketch, restart_command, sync_sketch_metrics,
    tap_key, tap_key_step,
};

pub(super) use super::shared_keys::{
    press_ctrl, press_shift_f10, redo, redo_step, undo, undo_step,
};
use super::trace;

/// A menu of the ribbon opens in this time.
const MENU_TIME: std::time::Duration = std::time::Duration::from_millis(500);
/// Time to write a small document to its file.
const SAVE_TIME: std::time::Duration = std::time::Duration::from_secs(5);

pub(super) fn open_fixture(world: &mut BddWorld, relative: &str) {
    open_pinned_in_live_window(world, relative);
    world.sketch.active_sketch_index = None;
    let idx = resolve_or_create_sketch(world);
    edit_and_sync(world, idx);
    trace::note_start(world);
}

/// Finish the sketch with the ribbon, and save the document with Ctrl+S.
///
/// # Example
/// `finish_and_save(world)`
pub(super) fn finish_and_save(world: &mut BddWorld) {
    finish_sketch(world);
    press_ctrl(world, 's');
    let is_saved = |world: &BddWorld| {
        let client = world.client().expect("wire client");
        let listed = client.documents().list().expect("documents.list");
        let open = listed.documents.unwrap_or_default();
        open.iter().all(|document| !document.dirty)
    };
    let saved = wait_for(SAVE_TIME, || is_saved(world).then_some(()));
    saved.expect("documents: expected no change without a save after Ctrl+S");
}

fn finish_sketch(world: &mut BddWorld) {
    open_ribbon_tool(world, "Sketch", "Finish Sketch");
    expect::text_absent(world, &["Finish Sketch"]);
}

/// Finish the sketch, and save the document with the new file name `name` beside its old file.
///
/// # Example
/// `finish_and_save_as(world, "Part6.opd")`
pub(super) fn finish_and_save_as(world: &mut BddWorld, name: &str) {
    finish_sketch(world);
    let id = world.shell.active_document_id.expect("an open document");
    let path = world.shell.active_document_path.as_ref();
    let target = path.expect("the file of the document").with_file_name(name);
    save_document_copy(world, id, &target, name);
    world.shell.active_document_path = Some(target);
}

/// Close the saved document, open its file again, and edit the sketch named `sketch`.
///
/// # Example
/// `close_and_reopen(world, "Sketch1")`
pub(super) fn close_and_reopen(world: &mut BddWorld, sketch: &str) {
    close_document(world);
    open_closed_document(world);
    let index = sketch_index_named(world, sketch);
    edit_and_sync(world, index);
}

/// Close the saved document.
///
/// # Example
/// `close_document(world)`
pub(super) fn close_document(world: &mut BddWorld) {
    let id = world.shell.active_document_id.expect("an open document");
    let client = world.client().expect("wire client");
    let args = CloseDocumentArgs { id, force: false };
    client.documents().close(&args).expect("documents.close");
}

/// Open the file of the document that `close_document` closed.
///
/// # Example
/// `open_closed_document(world)`
pub(super) fn open_closed_document(world: &mut BddWorld) {
    let path = world.shell.active_document_path.clone();
    let path = path.expect("the file of the closed document");
    open_document_wire(world, &path);
    world.sketch.active_sketch_index = None;
}

/// Put a copy of a file that is not a document, such as a line type file, in the folder of the
/// scenario. The application opens it only through a file dialog.
///
/// # Example
/// `stage_file(world, "fixtures/cad/geometry-format/scenario-lines.lin")`
pub(super) fn stage_file(world: &mut BddWorld, relative: &str) {
    ensure_active_sketch(world);
    let copied = world.copy_pinned_fixture(relative);
    copied.unwrap_or_else(|cause| panic!("copy {relative:?}: {cause}"));
}

/// Open the pinned fixture `relative` and edit the sketch the step names, failing when
/// the fixture has no sketch of that name (the step text is the contract, not "first sketch").
///
/// # Example
/// `open_fixture_on_sketch(world, "fixtures/cad/bridge-curve/two-splines.opd", "Sketch2")`
pub(super) fn open_fixture_on_sketch(world: &mut BddWorld, relative: &str, sketch: &str) -> i64 {
    open_pinned_in_live_window(world, relative);
    world.sketch.active_sketch_index = None;
    let idx = sketch_index_named(world, sketch);
    edit_and_sync(world, idx);
    trace::note_start(world);
    idx
}

/// Open the pinned fixture, save it under `target_name` beside the working copy, reopen
/// that saved `.opd`, and edit its first sketch.
pub(super) fn open_fixture_saved_as(world: &mut BddWorld, relative: &str, target_name: &str) {
    let doc = open_pinned_in_live_window(world, relative);
    world.sketch.active_sketch_index = None;
    let target = world
        .copy_pinned_fixture(relative)
        .expect("copy pinned fixture")
        .with_file_name(target_name);
    save_document_copy(world, doc, &target, target_name);
    let _ = open_document_wire(world, &target);
    let idx = resolve_or_create_sketch(world);
    edit_and_sync(world, idx);
    trace::note_start(world);
}

fn save_document_copy(world: &mut BddWorld, doc: u64, target: &std::path::Path, target_name: &str) {
    let req = SaveDocumentAsArgs {
        document: doc,
        new_full_document_name: target.to_string_lossy().into_owned(),
    };
    let saved = world
        .client()
        .expect("wire client")
        .documents()
        .save_as(&req)
        .unwrap_or_else(|e| panic!("documents.saveAs({target:?}) failed: {e}"));
    assert!(
        saved.full_document_name.ends_with(target_name),
        "saved as {:?}: expected a document named {target_name:?}",
        saved.full_document_name
    );
}

/// Index of the sketch called `name` in the active document.
pub(super) fn sketch_index_named(world: &BddWorld, name: &str) -> i64 {
    let listed = world
        .client()
        .expect("wire client")
        .sketch()
        .list()
        .expect("sketch.list")
        .sketches
        .unwrap_or_default();
    let names: Vec<&str> = listed.iter().map(|s| s.name.as_str()).collect();
    listed
        .iter()
        .find(|s| s.name == name)
        .map(|s| s.index)
        .unwrap_or_else(|| {
            panic!("sketch {name:?}: expected in the open document, found {names:?}")
        })
}

/// Apply the optional ` in RIGHT view` / `FRONT` / `TOP` part of a fixture step; an empty
/// capture means the step names no view.
pub(super) fn apply_view_capture(world: &BddWorld, capture: &str) {
    let view = ["RIGHT", "FRONT", "TOP"]
        .into_iter()
        .find(|v| capture.contains(v));
    match (capture.trim().is_empty(), view) {
        (true, _) => {}
        (false, Some(view)) => set_view_orientation(world, view),
        (false, None) => panic!("view capture {capture:?}: expected RIGHT, FRONT, or TOP"),
    }
}

/// Orient the live viewport to a named standard view through `view.setOrientation`.
pub(super) fn set_view_orientation(world: &BddWorld, view: &str) {
    let orientation = match view {
        "RIGHT" => RIGHT_VIEW_ORIENTATION,
        "FRONT" => FRONT_VIEW_ORIENTATION,
        "TOP" => TOP_VIEW_ORIENTATION,
        other => panic!("view {other:?}: expected RIGHT, FRONT, or TOP"),
    };
    world
        .client()
        .expect("wire client")
        .view()
        .set_orientation(&SetOrientationArgs {
            orientation,
            fit: true,
            ..Default::default()
        })
        .unwrap_or_else(|e| panic!("view.setOrientation({view}) failed: {e}"));
    // The orientation frames the whole model, and a click needs the sketch at a good size.
    super::pick::look_at_sketch(world);
}

pub(super) fn open_sketch_fixture(world: &mut BddWorld, relative: &str) -> i64 {
    open_fixture(world, relative);
    active_sketch_index(world)
}

/// Open the sketch fixture and apply the optional view part of the step text.
///
/// # Example
/// `open_sketch_fixture_in_view(world, "fixtures/cad/slot-arc/a.opd", " in RIGHT view")`
pub(super) fn open_sketch_fixture_in_view(world: &mut BddWorld, relative: &str, view: &str) {
    open_sketch_fixture(world, relative);
    apply_view_capture(world, view);
}

/// Click `button` of the tab Sketch. A narrow window folds its panel into the button `panel`, and
/// the arrow of a panel shows its additional commands.
///
/// # Example
/// `open_folded_tool(world, "Format", "Region Properties")`
pub(super) fn open_folded_tool(world: &mut BddWorld, panel: &str, button: &str) {
    trace::note_start(world);
    unfold_tool(world, panel, button);
    click_ui(world, button);
}

/// Show `button` of the tab Sketch as [`open_folded_tool`] does, without a click on it.
///
/// # Example
/// `unfold_tool(world, "Constrain", "Smooth (G2)")`
pub(super) fn unfold_tool(world: &mut BddWorld, panel: &str, button: &str) {
    click_ui(world, "Sketch");
    for opener in [panel, &format!("More {panel} commands")] {
        if !is_on_screen(world, button) && is_on_screen(world, opener) {
            click_ui(world, opener);
            std::thread::sleep(MENU_TIME);
        }
    }
    expect::text_shown(world, &[button]);
}

fn is_on_screen(world: &BddWorld, name: &str) -> bool {
    let nodes = world.query_widgets().expect("query widgets");
    nodes.iter().any(|node| node.name == name)
}

pub(super) fn type_value(world: &mut BddWorld, text: &str) {
    world
        .type_text(text)
        .unwrap_or_else(|e| panic!("type_text({text:?}) failed: {e}"));
}

pub(super) fn solve_active(world: &mut BddWorld) {
    let idx = ensure_active_sketch(world);
    let solved = world
        .client()
        .expect("wire client")
        .sketch()
        .solve(&SketchArgs { sketch_index: idx })
        .expect("sketch.solve");
    world.sketch.last_dof = Some(solved.dof);
}

pub(super) fn seed_line(world: &mut BddWorld, p0: [f64; 2], p1: [f64; 2]) -> u64 {
    let sid = ensure_active_sketch(world);
    let reply = world
        .client()
        .expect("wire client")
        .sketch()
        .add_entity(&AddSketchEntityArgs {
            sketch_index: sid,
            kind: "line".into(),
            points: Some(vec![mm_point(p0), mm_point(p1)]),
            ..Default::default()
        })
        .expect("sketch.addEntity(line)");
    world.sketch.entity_count += 1;
    reply.entity_id
}

pub(super) fn set_sketch_glyphs_visible(world: &mut BddWorld, visible: bool) {
    let sid = ensure_active_sketch(world);
    world
        .client()
        .expect("wire client")
        .constrain()
        .set_all_glyphs_visible(&AllConstraintGlyphsVisibilityArgs {
            sketch_index: sid,
            visible,
        })
        .expect("constrain.setAllGlyphsVisible");
}
