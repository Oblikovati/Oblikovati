// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Application / Shell Cucumber steps for `application/application-closing` (#4307).

use super::ops;
use crate::steps::expect;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given(
    "`fixtures/cad/extrusion/extrusion-rect-8mm.opd` has been staged as a writable `SavePart.opd` in a disposable directory"
)]
fn fixtures_stage_save_part(world: &mut BddWorld) {
    ops::ensure_app_running(world);
    let path = ops::stage_fixture_copy(
        world,
        "fixtures/cad/extrusion/extrusion-rect-8mm.opd",
        "SavePart.opd",
    );
    world.shell.staged_document_path = Some(path);
}

#[given(
    "`fixtures/cad/extrusion/extrusion-rect-8mm.opd` has been staged as a writable `DiscardPart.opd` in a disposable directory"
)]
fn fixtures_stage_discard_part(world: &mut BddWorld) {
    ops::ensure_app_running(world);
    let path = ops::stage_fixture_copy(
        world,
        "fixtures/cad/extrusion/extrusion-rect-8mm.opd",
        "DiscardPart.opd",
    );
    world.shell.staged_document_path = Some(path);
}

#[given("that staged part is the only open model document")]
fn fixtures_open_staged_part(world: &mut BddWorld) {
    ops::ensure_app_running(world);
    let staged = world.shell.staged_document_path.clone().unwrap_or_else(|| {
        let path = ops::stage_fixture_copy(
            world,
            "fixtures/cad/extrusion/extrusion-rect-8mm.opd",
            "SavePart.opd",
        );
        world.shell.staged_document_path = Some(path.clone());
        path
    });
    close_all_and_open_staged(world, &staged.to_string_lossy());
    world.shell.baseline_sketch_count = Some(sketch_count(world));
}

fn close_all_and_open_staged(world: &mut BddWorld, staged_path: &str) {
    use oblikovati_api::wire::{CloseAllDocumentsArgs, OpenDocumentArgs};
    let client = world.client().expect("wire client");
    client
        .documents()
        .close_all(&CloseAllDocumentsArgs { force: true })
        .expect("documents.closeAll");
    let info = client
        .documents()
        .open(&OpenDocumentArgs {
            full_document_name: staged_path.to_owned(),
            visible: true,
            ..Default::default()
        })
        .expect("documents.open staged part");
    crate::steps::shell::shared::record_active_doc(world, &info);
}

#[given("the user creates a new unsaved metric part as the only open model document")]
fn fixtures_new_unsaved_metric_part(world: &mut BddWorld) {
    ops::create_document(world, "part", "Part1");
}

#[given("the user creates and finishes a new XY sketch without saving")]
#[given("the user creates and finishes a new XY sketch")]
fn fixtures_finish_unsaved_sketch(world: &mut BddWorld) {
    ops::ensure_open_document(world, "part", "Part1");
    if world.shell.baseline_sketch_count.is_none() {
        world.shell.baseline_sketch_count = Some(sketch_count(world));
    }
    create_xy_sketch(world);
    ops::click_control(world, "Finish Sketch");
    expect::text_absent(world, &["Finish Sketch"]);
}

#[when("the user chooses No in the save-changes prompt")]
fn fixtures_discard_staged_part_on_exit(world: &mut BddWorld) {
    ops::click_control(world, "No");
}

#[then("the changed part is saved to its existing path and the MCAD Software closes")]
fn fixtures_saved_part_and_closed(world: &mut BddWorld) {
    wait_for_app_exit(world, "fixtures_saved_part_and_closed");
}

#[then("the MCAD Software closes without saving the new sketch")]
fn fixtures_discarded_part_and_closed(world: &mut BddWorld) {
    wait_for_app_exit(world, "fixtures_discarded_part_and_closed");
}

#[when("the user starts the MCAD Software again and opens the working part")]
fn fixtures_reopen_staged_part(world: &mut BddWorld) {
    let staged = world
        .shell
        .staged_document_path
        .clone()
        .expect("fixtures_reopen_staged_part: expected staged_document_path from Given step");
    ops::ensure_app_running(world);
    close_all_and_open_staged(world, &staged.to_string_lossy());
}

#[then("the new sketch is present in the reopened part")]
fn fixtures_saved_sketch_is_present(world: &mut BddWorld) {
    let baseline = world.shell.baseline_sketch_count.unwrap_or(0);
    let count = sketch_count(world);
    assert!(
        count > baseline,
        "fixtures_saved_sketch_is_present: expected > {baseline} sketch(es) in reopened part, got {count}",
    );
}

#[then("the new sketch is absent from the reopened part")]
fn fixtures_discarded_sketch_is_absent(world: &mut BddWorld) {
    let baseline = world.shell.baseline_sketch_count.unwrap_or(0);
    let count = sketch_count(world);
    assert_eq!(
        count, baseline,
        "fixtures_discarded_sketch_is_absent: expected {baseline} sketch(es) in reopened part, got {count}",
    );
}

#[when("the user presses Escape in Save As")]
fn fixtures_escape_first_save_dialog(world: &mut BddWorld) {
    ops::tap_key(world, "Escape");
}

#[then("the MCAD Software remains open with the unsaved part and its sketch")]
fn fixtures_first_save_cancellation_preserves_part(world: &mut BddWorld) {
    expect::dialog_absent(world, "Save As");
    expect::active_document(world, "part");
    let created = world.shell.baseline_sketch_count.unwrap_or(0) + 1;
    assert_eq!(sketch_count(world), created, "sketches of the unsaved part");
    let documents = ops::list_documents(world);
    let unsaved = documents.iter().any(|it| it.active && it.dirty);
    assert!(
        unsaved,
        "active document: expected unsaved changes, got {documents:?}"
    );
}

#[given(
    "a writable copy of `fixtures/cad/extrusion/extrusion-rect-8mm.opd` is open in the MCAD Software"
)]
fn fixtures_open_part_copy(world: &mut BddWorld) {
    ops::open_fixture(world, "fixtures/cad/extrusion/extrusion-rect-8mm.opd");
}

#[given("a writable copy of `fixtures/cad/blank-metric-assembly.oad` is open in the MCAD Software")]
#[given(
    "the saved assembly fixture \"fixtures/cad/blank-metric-assembly.oad\" is the only open model document and is unchanged in the MCAD Software"
)]
fn fixtures_open_assembly_copy(world: &mut BddWorld) {
    ops::open_fixture(world, "fixtures/cad/blank-metric-assembly.oad");
}

#[given("the user creates a sketch on a datum plane without saving the document")]
#[given("the user creates a sketch on the XY datum plane without saving the document")]
#[given("the user creates a sketch on the XY datum plane without saving the part")]
fn fixtures_create_unsaved_sketch(world: &mut BddWorld) {
    ops::ensure_open_document(world, "part", "Part1");
    create_xy_sketch(world);
}

#[given(
    "the user inserts `fixtures/cad/extrusion/extrusion-rect-8mm.opd` as an occurrence without saving the assembly"
)]
fn fixtures_insert_unsaved_occurrence(world: &mut BddWorld) {
    insert_part_occurrence_into_active_assembly(
        world,
        "fixtures/cad/extrusion/extrusion-rect-8mm.opd",
        "ExtrusionRect:1",
    );
}

#[given("the MCAD Software has an open part document with unsaved changes")]
fn steps_dirty_part(world: &mut BddWorld) {
    ops::create_document(world, "part", "Part1");
    create_xy_sketch(world);
}

#[given("the MCAD Software has an open saved document with no unsaved changes")]
fn steps_clean_saved_part(world: &mut BddWorld) {
    ops::open_fixture(world, "fixtures/cad/extrusion/extrusion-rect-8mm.opd");
}

#[given("the MCAD Software is open with no document open")]
fn steps_no_document(world: &mut BddWorld) {
    ops::ensure_app_running(world);
    close_all_open_documents(world);
}

#[given(
    "Home is the only open document tab with no model, drawing, or presentation document open in the MCAD Software"
)]
fn steps_home_only(world: &mut BddWorld) {
    ops::ensure_app_running(world);
    close_all_open_documents(world);
    ops::assert_zero_open_documents(world, "steps_home_only");
}

#[when("the user selects the application window's Close control")]
fn steps_request_application_close(world: &mut BddWorld) {
    request_native_window_close(world);
}

#[then("the MCAD Software closes without a save-changes prompt")]
fn steps_application_closed_without_prompt(world: &mut BddWorld) {
    let context = "steps_application_closed_without_prompt";
    ops::assert_no_modal_prompt_while_closing(world, context);
    wait_for_app_exit(world, context);
}

#[cfg(target_os = "linux")]
fn request_native_window_close(world: &mut BddWorld) {
    if let Some(win) = world.shell.os_window.as_ref() {
        crate::input::NativeOsInput::send_window_close(win.window_id)
            .unwrap_or_else(|e| panic!("send native WM_DELETE_WINDOW to {}: {e}", win.window_id));
        world
            .provenance
            .record(
                "window_close(WM_DELETE_WINDOW)",
                crate::input::InputChannelProvenance::NativeOsX11XTest,
            )
            .expect("record native OS window close provenance");
        return;
    }
    crate::steps::shell::shared::press_live_combo(world, "Alt", "F4");
}

#[cfg(target_os = "macos")]
fn request_native_window_close(world: &mut BddWorld) {
    crate::steps::shell::shared::press_live_combo(world, "Super", "q");
}

#[cfg(not(any(target_os = "linux", target_os = "macos")))]
fn request_native_window_close(world: &mut BddWorld) {
    crate::steps::shell::shared::press_live_combo(world, "Alt", "F4");
}

fn wait_for_app_exit(world: &mut BddWorld, context: &str) {
    let timeout = std::time::Duration::from_secs(5);
    let proc = world
        .process
        .as_mut()
        .unwrap_or_else(|| panic!("{context}: expected a spawned application process, got none"));
    let pid = proc.pid();
    let status = proc
        .wait_for_exit(timeout)
        .unwrap_or_else(|e| panic!("{context}: polling exit for pid {pid} failed: {e}"));
    assert!(
        status.is_some(),
        "{context}: application pid {pid} did not exit within {timeout:?} after close request"
    );
    world.process = None;
    world.shell.os_window = None;
}

#[then("a save-changes prompt identifies the part document")]
#[then("a save-changes prompt identifies the assembly document")]
fn steps_prompt_identifies_document(world: &mut BddWorld) {
    let document = expected_dirty_document_stem(world);
    let question = format!("Save changes to {document} before closing?");
    expect::text_shown(world, &[&question]);
}

#[then("the save-changes prompt closes")]
fn steps_prompt_closes(world: &mut BddWorld) {
    expect::dialog_absent(world, "Save changes");
}

#[then("the part document remains open")]
fn steps_document_remains_open(world: &mut BddWorld) {
    expect::active_document(world, "part");
}

#[then("the assembly document remains open")]
fn steps_document_remains_open_2(world: &mut BddWorld) {
    expect::active_document(world, "assembly");
}

#[then("the prompt shows the \"Always show this message\" setting")]
fn steps_prompt_shows_frequency(world: &mut BddWorld) {
    expect::field_value(world, "Show this message", "Always show this message");
}

#[then("the MCAD Software remains open")]
fn steps_application_remains_open(world: &mut BddWorld) {
    let process = world.process.as_mut().expect("application process");
    let exited = process.has_exited().expect("state of the process");
    assert!(!exited, "application: expected it to run, but it closed");
}

fn sketch_count(world: &BddWorld) -> usize {
    world
        .client()
        .expect("wire client")
        .sketch()
        .list()
        .expect("sketch.list")
        .sketches
        .map_or(0, |s| s.len())
}

fn expected_dirty_document_stem(world: &BddWorld) -> String {
    let raw = world
        .shell
        .active_document_name
        .clone()
        .or_else(|| {
            ops::list_documents(world)
                .into_iter()
                .find(|d| d.active)
                .map(|d| d.name)
        })
        .expect("steps_prompt_identifies_document: expected an active dirty document name");
    std::path::Path::new(&raw)
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or(&raw)
        .to_ascii_lowercase()
}

fn close_all_open_documents(world: &BddWorld) {
    let args = oblikovati_api::wire::CloseAllDocumentsArgs { force: true };
    world
        .client()
        .expect("wire client")
        .documents()
        .close_all(&args)
        .expect("documents.closeAll");
}

fn create_xy_sketch(world: &mut BddWorld) {
    let args = oblikovati_api::wire::CreateSketchArgs {
        plane: "xy".into(),
        ..Default::default()
    };
    let res = world
        .client()
        .expect("wire client")
        .sketch()
        .create(&args)
        .expect("sketch.create(xy)");
    world.sketch.active_sketch_index = Some(res.sketch_index);
}

fn open_hidden_part_fixture(world: &mut BddWorld, relative: &str) -> u64 {
    let path = world
        .copy_pinned_fixture(relative)
        .expect("copy part fixture");
    world
        .client()
        .expect("wire client")
        .documents()
        .open(&oblikovati_api::wire::OpenDocumentArgs {
            full_document_name: path.to_string_lossy().into_owned(),
            visible: false,
            ..Default::default()
        })
        .expect("documents.open part for assembly occurrence")
        .id
}

fn insert_part_occurrence_into_active_assembly(world: &mut BddWorld, relative: &str, name: &str) {
    use oblikovati_api::wire::{ActivateDocumentArgs, PlaceOccurrenceArgs};
    let asm_id = ops::active_document_id(world);
    let part_id = open_hidden_part_fixture(world, relative);
    let client = world.client().expect("wire client");
    client
        .documents()
        .activate(&ActivateDocumentArgs { id: asm_id })
        .expect("documents.activate assembly");
    let mut place = PlaceOccurrenceArgs {
        document: part_id,
        name: name.to_owned(),
        ..Default::default()
    };
    place.transform.cells = [
        1., 0., 0., 0., 0., 1., 0., 0., 0., 0., 1., 0., 0., 0., 0., 1.,
    ];
    client.assembly().place(&place).expect("assembly.place");
}
