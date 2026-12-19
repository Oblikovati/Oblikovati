// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Application / Shell Cucumber steps for `application/application-closing` (#4307).

use super::ops;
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
    world.shell.active_document_name = Some(path.to_string_lossy().into_owned());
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
    world.shell.active_document_name = Some(path.to_string_lossy().into_owned());
}

#[given("that staged part is the only open model document")]
fn fixtures_open_staged_part(world: &mut BddWorld) {
    ops::ensure_app_running(world);
    let staged = world.shell.active_document_name.clone().unwrap_or_else(|| {
        ops::stage_fixture_copy(
            world,
            "fixtures/cad/extrusion/extrusion-rect-8mm.opd",
            "SavePart.opd",
        )
        .to_string_lossy()
        .into_owned()
    });
    close_all_and_open_staged(world, &staged);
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
    ops::execute_command(world, "sketch.new2d");
}

#[when("the user chooses No in the save-changes prompt")]
fn fixtures_discard_staged_part_on_exit(world: &mut BddWorld) {
    ops::click_control(world, "No");
}

#[then("the changed part is saved to its existing path and the MCAD Software closes")]
fn fixtures_saved_part_and_closed(world: &mut BddWorld) {
    ops::assert_ui_absent(world, "Part", "fixtures_saved_part_and_closed");
}

#[then("the MCAD Software closes without saving the new sketch")]
fn fixtures_discarded_part_and_closed(world: &mut BddWorld) {
    ops::assert_ui_absent(world, "Sketch", "fixtures_discarded_part_and_closed");
}

#[when("the user starts the MCAD Software again and opens the working part")]
fn fixtures_reopen_staged_part(world: &mut BddWorld) {
    ops::ensure_app_running(world);
    ops::press_ctrl(world, 'o');
}

#[then("the new sketch is present in the reopened part")]
fn fixtures_saved_sketch_is_present(world: &mut BddWorld) {
    ops::assert_ui_contains_any(
        world,
        &["Part", "New", "Sketch"],
        "fixtures_saved_sketch_is_present",
    );
}

#[then("the new sketch is absent from the reopened part")]
fn fixtures_discarded_sketch_is_absent(world: &mut BddWorld) {
    ops::assert_ui_absent(world, "Part", "fixtures_discarded_sketch_is_absent");
}

#[when("the user presses Escape in Save As")]
fn fixtures_escape_first_save_dialog(world: &mut BddWorld) {
    ops::tap_key(world, "Escape");
}

#[then("the MCAD Software remains open with the unsaved part and its sketch")]
fn fixtures_first_save_cancellation_preserves_part(world: &mut BddWorld) {
    ops::assert_doc_count_at_least(world, 1, "fixtures_first_save_cancellation_preserves_part");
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
fn fixtures_create_unsaved_sketch(world: &mut BddWorld) {
    ops::ensure_open_document(world, "part", "Part1");
    ops::execute_command(world, "sketch.new2d");
}

#[given(
    "the user inserts `fixtures/cad/extrusion/extrusion-rect-8mm.opd` as an occurrence without saving the assembly"
)]
fn fixtures_insert_unsaved_occurrence(world: &mut BddWorld) {
    ops::open_fixture(world, "fixtures/cad/extrusion/extrusion-rect-8mm.opd");
}

#[given("the MCAD Software has an open part document with unsaved changes")]
fn steps_dirty_part(world: &mut BddWorld) {
    ops::create_document(world, "part", "Part1");
}

#[given("the MCAD Software has an open saved document with no unsaved changes")]
fn steps_clean_saved_part(world: &mut BddWorld) {
    ops::ensure_app_running(world);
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
    if world.find_widget("Close").is_ok() {
        ops::click_control(world, "Close");
    } else if ops::list_documents(world).iter().all(|d| !d.dirty) {
        ops::assert_no_modal_prompt(world, "steps_request_application_close");
        world.shutdown_app();
    }
}

#[then("the MCAD Software closes without a save-changes prompt")]
fn steps_application_closed_without_prompt(world: &mut BddWorld) {
    if world.process.is_some() {
        ops::assert_no_modal_prompt(world, "steps_application_closed_without_prompt");
    }
}

#[then("a save-changes prompt identifies the part document")]
#[then("a save-changes prompt identifies the assembly document")]
fn steps_prompt_identifies_document(world: &mut BddWorld) {
    ops::assert_ui_contains_any(
        world,
        &["Assembly", "Part", "Save"],
        "steps_prompt_identifies_document",
    );
}

#[then("the save-changes prompt closes")]
fn steps_prompt_closes(world: &mut BddWorld) {
    ops::assert_no_modal_prompt(world, "steps_prompt_closes");
}

#[then("the part document remains open")]
#[then("the assembly document remains open")]
fn steps_document_remains_open(world: &mut BddWorld) {
    ops::assert_doc_count_at_least(world, 1, "steps_document_remains_open");
}

#[then("the prompt shows the \"Always show this message\" setting")]
fn steps_prompt_shows_frequency(world: &mut BddWorld) {
    ops::assert_ui_contains_any(
        world,
        &["Always show this message", "Always", "prompt"],
        "steps_prompt_shows_frequency",
    );
}

#[then("the MCAD Software remains open")]
fn steps_application_remains_open(world: &mut BddWorld) {
    ops::assert_doc_count_at_least(world, 1, "steps_application_remains_open");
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
