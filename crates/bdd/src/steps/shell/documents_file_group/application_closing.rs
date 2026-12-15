// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Application / Shell Cucumber steps for `application/application-closing` (#4307).

use crate::{
    steps::shell::helpers::{step_check, step_op},
    world::BddWorld,
};
use cucumber::{given, then, when};

#[given(
    "`fixtures/cad/extrusion/extrusion-rect-8mm.opd` has been staged as a writable `SavePart.opd` in a disposable directory"
)]
fn fixtures_stage_save_part(world: &mut BddWorld) {
    step_op(world, "application_closing", "fixtures.stage_save_part.1");
}

#[given(
    "`fixtures/cad/extrusion/extrusion-rect-8mm.opd` has been staged as a writable `DiscardPart.opd` in a disposable directory"
)]
fn fixtures_stage_discard_part(world: &mut BddWorld) {
    step_op(
        world,
        "application_closing",
        "fixtures.stage_discard_part.2",
    );
}

#[given("that staged part is the only open model document")]
fn fixtures_open_staged_part(world: &mut BddWorld) {
    step_op(world, "application_closing", "fixtures.open_staged_part.3");
}

#[given("the user creates a new unsaved metric part as the only open model document")]
fn fixtures_new_unsaved_metric_part(world: &mut BddWorld) {
    step_op(
        world,
        "application_closing",
        "fixtures.new_unsaved_metric_part.4",
    );
}

#[given("the user creates and finishes a new XY sketch without saving")]
#[given("the user creates and finishes a new XY sketch")]
fn fixtures_finish_unsaved_sketch(world: &mut BddWorld) {
    step_op(
        world,
        "application_closing",
        "fixtures.finish_unsaved_sketch.5",
    );
}

#[when("the user chooses No in the save-changes prompt")]
fn fixtures_discard_staged_part_on_exit(world: &mut BddWorld) {
    step_op(
        world,
        "application_closing",
        "fixtures.discard_staged_part_on_exit.6",
    );
}

#[then("the changed part is saved to its existing path and the MCAD Software closes")]
fn fixtures_saved_part_and_closed(world: &mut BddWorld) {
    step_check(
        world,
        "application_closing",
        "fixtures.saved_part_and_closed.7",
    );
}

#[then("the MCAD Software closes without saving the new sketch")]
fn fixtures_discarded_part_and_closed(world: &mut BddWorld) {
    step_check(
        world,
        "application_closing",
        "fixtures.discarded_part_and_closed.8",
    );
}

#[when("the user starts the MCAD Software again and opens the working part")]
fn fixtures_reopen_staged_part(world: &mut BddWorld) {
    step_op(
        world,
        "application_closing",
        "fixtures.reopen_staged_part.9",
    );
}

#[then("the new sketch is present in the reopened part")]
fn fixtures_saved_sketch_is_present(world: &mut BddWorld) {
    step_check(
        world,
        "application_closing",
        "fixtures.saved_sketch_is_present.10",
    );
}

#[then("the new sketch is absent from the reopened part")]
fn fixtures_discarded_sketch_is_absent(world: &mut BddWorld) {
    step_check(
        world,
        "application_closing",
        "fixtures.discarded_sketch_is_absent.11",
    );
}

#[when("the user presses Escape in Save As")]
fn fixtures_escape_first_save_dialog(world: &mut BddWorld) {
    step_op(
        world,
        "application_closing",
        "fixtures.escape_first_save_dialog.12",
    );
}

#[then("the MCAD Software remains open with the unsaved part and its sketch")]
fn fixtures_first_save_cancellation_preserves_part(world: &mut BddWorld) {
    step_check(
        world,
        "application_closing",
        "fixtures.first_save_cancellation_preserves_part.13",
    );
}

#[given(
    "a writable copy of `fixtures/cad/extrusion/extrusion-rect-8mm.opd` is open in the MCAD Software"
)]
fn fixtures_open_part_copy(world: &mut BddWorld) {
    step_op(world, "application_closing", "fixtures.open_part_copy.14");
}

#[given("a writable copy of `fixtures/cad/blank-metric-assembly.oad` is open in the MCAD Software")]
#[given(
    "the saved assembly fixture \"fixtures/cad/blank-metric-assembly.oad\" is the only open model document and is unchanged in the MCAD Software"
)]
fn fixtures_open_assembly_copy(world: &mut BddWorld) {
    step_op(
        world,
        "application_closing",
        "fixtures.open_assembly_copy.15",
    );
}

#[given("the user creates a sketch on a datum plane without saving the document")]
#[given("the user creates a sketch on the XY datum plane without saving the document")]
fn fixtures_create_unsaved_sketch(world: &mut BddWorld) {
    step_op(
        world,
        "application_closing",
        "fixtures.create_unsaved_sketch.16",
    );
}

#[given(
    "the user inserts `fixtures/cad/extrusion/extrusion-rect-8mm.opd` as an occurrence without saving the assembly"
)]
fn fixtures_insert_unsaved_occurrence(world: &mut BddWorld) {
    step_op(
        world,
        "application_closing",
        "fixtures.insert_unsaved_occurrence.17",
    );
}

#[given("the MCAD Software has an open part document with unsaved changes")]
fn steps_dirty_part(world: &mut BddWorld) {
    step_op(world, "application_closing", "steps.dirty_part.18");
}

#[given("the MCAD Software has an open saved document with no unsaved changes")]
fn steps_clean_saved_part(world: &mut BddWorld) {
    step_op(world, "application_closing", "steps.clean_saved_part.19");
}

#[given("the MCAD Software is open with no document open")]
fn steps_no_document(world: &mut BddWorld) {
    step_op(world, "application_closing", "steps.no_document.20");
}

#[given(
    "Home is the only open document tab with no model, drawing, or presentation document open in the MCAD Software"
)]
fn steps_home_only(world: &mut BddWorld) {
    step_op(world, "application_closing", "steps.home_only.21");
}

#[when("the user selects the application window's Close control")]
fn steps_request_application_close(world: &mut BddWorld) {
    step_op(
        world,
        "application_closing",
        "steps.request_application_close.22",
    );
}

#[then("the MCAD Software closes without a save-changes prompt")]
fn steps_application_closed_without_prompt(world: &mut BddWorld) {
    step_check(
        world,
        "application_closing",
        "steps.application_closed_without_prompt.23",
    );
}

#[then("a save-changes prompt identifies the part document")]
#[then("a save-changes prompt identifies the assembly document")]
fn steps_prompt_identifies_document(world: &mut BddWorld) {
    step_check(
        world,
        "application_closing",
        "steps.prompt_identifies_document.24",
    );
}

#[then("the save-changes prompt closes")]
fn steps_prompt_closes(world: &mut BddWorld) {
    step_check(world, "application_closing", "steps.prompt_closes.25");
}

#[then("the part document remains open")]
#[then("the assembly document remains open")]
fn steps_document_remains_open(world: &mut BddWorld) {
    step_check(
        world,
        "application_closing",
        "steps.document_remains_open.26",
    );
}

#[then("the prompt shows the \"Always show this message\" setting")]
fn steps_prompt_shows_frequency(world: &mut BddWorld) {
    step_check(
        world,
        "application_closing",
        "steps.prompt_shows_frequency.27",
    );
}

#[then("the MCAD Software remains open")]
fn steps_application_remains_open(world: &mut BddWorld) {
    step_check(
        world,
        "application_closing",
        "steps.application_remains_open.28",
    );
}
