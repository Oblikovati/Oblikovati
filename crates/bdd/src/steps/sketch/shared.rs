// SPDX-License-Identifier: GPL-2.0-only
//! Deduplicated black-box wire RPC, fixture, and OS-input helpers shared across all
//! 9 2D Sketch BDD step groups (#4306).

use crate::{
    KEYSYM_CONTROL_L, KEYSYM_SHIFT_L, mm_point,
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
        ActivateDocumentArgs, AddSketchEntityArgs, AllConstraintGlyphsVisibilityArgs,
        CloseDocumentArgs, CreateDocumentArgs, CreateSketchArgs, ExecuteCommandArgs,
        SaveDocumentAsArgs, SetOrientationArgs, SketchArgs,
    },
};

/// Time for the window to use one shortcut before the next key.
const KEY_TIME: std::time::Duration = std::time::Duration::from_millis(150);
/// A menu of the ribbon opens in this time.
const MENU_TIME: std::time::Duration = std::time::Duration::from_millis(500);
/// Time to write a small document to its file.
const SAVE_TIME: std::time::Duration = std::time::Duration::from_secs(5);

/// The position of the sketch that the scenario edits, else of the first sketch. Positions start
/// at 0, thus 0 is a sketch and not a missing value.
pub(crate) fn active_sketch_index(world: &BddWorld) -> i64 {
    if let Some(index) = world.sketch.active_sketch_index {
        return index;
    }
    let client = world.client().expect("wire client");
    let listed = client.sketch().list().expect("sketch.list").sketches;
    let first = listed.as_ref().and_then(|sketches| sketches.first());
    first
        .unwrap_or_else(|| {
            panic!("active sketch: expected a sketch in the document, got {listed:?}")
        })
        .index
}

pub(super) fn open_fixture(world: &mut BddWorld, relative: &str) {
    open_pinned_in_live_window(world, relative);
    world.sketch.active_sketch_index = None;
    let idx = resolve_or_create_sketch(world);
    edit_and_sync(world, idx);
}

/// Finish the sketch with the ribbon, and save the document with Ctrl+S.
///
/// # Example
/// `finish_and_save(world)`
pub(super) fn finish_and_save(world: &mut BddWorld) {
    open_ribbon_tool(world, "Sketch", "Finish Sketch");
    expect::text_absent(world, &["Finish Sketch"]);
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

/// Close the saved document, open its file again, and edit the sketch named `sketch`.
///
/// # Example
/// `close_and_reopen(world, "Sketch1")`
pub(super) fn close_and_reopen(world: &mut BddWorld, sketch: &str) {
    let path = world.shell.active_document_path.clone();
    let path = path.expect("the file of the open document");
    let id = world.shell.active_document_id.expect("an open document");
    let client = world.client().expect("wire client");
    let args = CloseDocumentArgs { id, force: false };
    client.documents().close(&args).expect("documents.close");
    open_document_wire(world, &path);
    world.sketch.active_sketch_index = None;
    let index = sketch_index_named(world, sketch);
    edit_and_sync(world, index);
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

fn edit_and_sync(world: &mut BddWorld, idx: i64) {
    world
        .client()
        .expect("wire client")
        .sketch()
        .edit(&SketchArgs { sketch_index: idx })
        .expect("sketch.edit");
    sync_sketch_metrics(world, idx);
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

pub(super) fn ensure_active_sketch(world: &mut BddWorld) -> i64 {
    if world.process.is_none() {
        world.launch_app(&[]).expect("launch live oblikovati");
    }
    ensure_part_document(world);
    let idx = resolve_or_create_sketch(world);
    edit_and_sync(world, idx);
    idx
}

/// A sketch needs an active Part document. The application starts at Home, a reused process has
/// no document, and another document type (Assembly/Drawing) cannot host a 2D sketch.
fn ensure_part_document(world: &mut BddWorld) {
    let client = world.client().expect("wire client");
    let open = client
        .documents()
        .list()
        .expect("documents.list")
        .documents
        .unwrap_or_default();
    if open
        .iter()
        .any(|doc| doc.active && doc.type_.eq_ignore_ascii_case("part"))
    {
        return;
    }
    if let Some(part) = open
        .iter()
        .find(|doc| doc.type_.eq_ignore_ascii_case("part"))
    {
        client
            .documents()
            .activate(&ActivateDocumentArgs { id: part.id })
            .expect("documents.activate(part)");
        world.shell.active_document_id = Some(part.id);
        world.sketch.active_sketch_index = None;
        return;
    }
    create_sketch_part(world);
}

fn create_sketch_part(world: &mut BddWorld) {
    let part = CreateDocumentArgs {
        type_: "part".into(),
        name: "SketchPart".into(),
        ..Default::default()
    };
    let created = world
        .client()
        .expect("wire client")
        .documents()
        .create(&part)
        .unwrap_or_else(|e| panic!("documents.create({part:?}) failed: {e}"));
    world.shell.active_document_id = Some(created.id);
    world.sketch.active_sketch_index = None;
}

pub(super) fn resolve_or_create_sketch(world: &mut BddWorld) -> i64 {
    if world.process.is_none() {
        world.launch_app(&[]).expect("launch live oblikovati");
    }
    ensure_part_document(world);
    let client = world.client().expect("wire client");
    let listed = client.sketch().list().expect("sketch.list");
    let sketches = listed.sketches.as_deref().unwrap_or_default();
    if let Some(idx) = world
        .sketch
        .active_sketch_index
        .filter(|idx| sketches.iter().any(|s| s.index == *idx))
    {
        return idx;
    }
    if let Some(first) = sketches.first() {
        return first.index;
    }
    client
        .sketch()
        .create(&CreateSketchArgs {
            plane: "xy".into(),
            ..Default::default()
        })
        .expect("sketch.create(xy)")
        .sketch_index
}

pub(super) fn sync_sketch_metrics(world: &mut BddWorld, idx: i64) {
    let client = world.client().expect("wire client");
    let entities = client
        .sketch()
        .entities(&SketchArgs { sketch_index: idx })
        .expect("sketch.entities");
    let status = client
        .sketch()
        .constraint_status(&SketchArgs { sketch_index: idx })
        .expect("sketch.constraintStatus");
    world.sketch.active_sketch_index = Some(idx);
    world.sketch.entity_count = entities.entities.as_deref().map_or(0, <[_]>::len);
    world.sketch.last_dof = Some(status.dof);
}

pub(super) fn invoke_command(world: &mut BddWorld, id: &str) {
    ensure_active_sketch(world);
    world
        .client()
        .expect("wire client")
        .commands()
        .execute(&ExecuteCommandArgs { id: id.into() })
        .unwrap_or_else(|e| panic!("commands.execute({id:?}) failed: {e}"));
}

pub(super) fn invoke_tool(world: &mut BddWorld, command_id: &str) {
    invoke_command(world, command_id);
}

/// Open the ribbon tab `tab` and click the button `button`, as the user does.
///
/// # Example
/// `open_ribbon_tool(world, "Constrain", "Dimension")`
pub(super) fn open_ribbon_tool(world: &mut BddWorld, tab: &str, button: &str) {
    expect::text_shown(world, &[tab]);
    click_ui(world, tab);
    expect::text_shown(world, &[button]);
    click_ui(world, button);
}

/// Click `button` of the tab Sketch. A narrow window folds its panel into the button `panel`, and
/// the arrow of a panel shows its additional commands.
///
/// # Example
/// `open_folded_tool(world, "Format", "Region Properties")`
pub(super) fn open_folded_tool(world: &mut BddWorld, panel: &str, button: &str) {
    click_ui(world, "Sketch");
    for opener in [panel, &format!("More {panel} commands")] {
        if !is_on_screen(world, button) && is_on_screen(world, opener) {
            click_ui(world, opener);
            std::thread::sleep(MENU_TIME);
        }
    }
    expect::text_shown(world, &[button]);
    click_ui(world, button);
}

fn is_on_screen(world: &BddWorld, name: &str) -> bool {
    let nodes = world.query_widgets().expect("query widgets");
    nodes.iter().any(|node| node.name == name)
}

pub(super) fn click_ui(world: &mut BddWorld, label: &str) {
    world
        .click_widget(label)
        .unwrap_or_else(|e| panic!("click_widget({label:?}) failed: {e}"));
}

pub(super) fn tap_key(world: &mut BddWorld, key: &str) {
    world
        .tap_key(key)
        .unwrap_or_else(|e| panic!("tap_key({key:?}) failed: {e}"));
}

pub(super) fn tap_key_step(world: &mut BddWorld, key: &str) {
    tap_key(world, key);
}

pub(super) fn type_value(world: &mut BddWorld, text: &str) {
    world
        .type_text(text)
        .unwrap_or_else(|e| panic!("type_text({text:?}) failed: {e}"));
}

/// Press Ctrl+Z in the live window.
///
/// # Example
/// `undo(world)`
pub(super) fn undo(world: &mut BddWorld) {
    press_ctrl(world, 'z');
}

/// Press Shift+F10 in the live window.
///
/// # Example
/// `press_shift_f10(world)`
pub(super) fn press_shift_f10(world: &mut BddWorld) {
    let f10 = crate::named_key_keysym("F10").expect("F10");
    let pressed = world.key_combo(&[KEYSYM_SHIFT_L], f10);
    pressed.expect("press Shift+F10");
}

/// Press Ctrl and the letter `key`.
///
/// # Example
/// `press_ctrl(world, 'a')`
pub(super) fn press_ctrl(world: &mut BddWorld, key: char) {
    world
        .key_combo(&[KEYSYM_CONTROL_L], key as u32)
        .unwrap_or_else(|cause| panic!("press Ctrl+{key}: {cause}"));
    std::thread::sleep(KEY_TIME);
}

pub(super) fn undo_step(world: &mut BddWorld) {
    undo(world);
}

/// Press Ctrl+Y in the live window.
///
/// # Example
/// `redo(world)`
pub(super) fn redo(world: &mut BddWorld) {
    press_ctrl(world, 'y');
}

pub(super) fn redo_step(world: &mut BddWorld) {
    redo(world);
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

pub(super) fn collect_entity_ids(world: &BddWorld, idx: i64) -> Vec<u64> {
    let listed = world
        .client()
        .expect("wire client")
        .sketch()
        .entities(&SketchArgs { sketch_index: idx })
        .expect("sketch.entities");
    listed
        .entities
        .unwrap_or_default()
        .into_iter()
        .map(|e| e.id)
        .collect()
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
