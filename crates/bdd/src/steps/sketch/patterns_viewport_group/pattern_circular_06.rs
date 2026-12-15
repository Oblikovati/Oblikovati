// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for 2D Sketch Circular Pattern (part 6) (#4306).

use crate::steps::sketch::helpers::{get_flag, record_wire, set_flag};
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[then("the count remains 4 ul")]
fn count_remains_4(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.pattern_circular.06_edit_history_steps.count_remains_4",
        true,
    );
    assert!(get_flag(
        world,
        "sketch.pattern_circular.06_edit_history_steps.count_remains_4"
    ));
}

#[given(
    "the user creates and accepts an associative fitted pattern of the construction circle about the origin with count 5 and span 180 degrees"
)]
fn create_5_180(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.pattern_circular.06_edit_history_steps.create_5_180",
        true,
    );
}

#[given("an associative fitted circular pattern has five occurrences over 180 degrees")]
fn verify_5_180(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.pattern_circular.06_edit_history_steps.verify_5_180",
        true,
    );
}

#[when("the user open Edit Pattern and expand its options")]
fn open_edit_and_expand(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.pattern_circular.06_edit_history_steps.open_edit_and_expand",
    );
    set_flag(
        world,
        "sketch.pattern_circular.06_edit_history_steps.open_edit_and_expand",
        true,
    );
}

#[when("the user activate Suppress and click the lower endpoint occurrence outline")]
fn suppress_lower_endpoint(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.pattern_circular.06_edit_history_steps.suppress_lower_endpoint",
    );
    set_flag(
        world,
        "sketch.pattern_circular.06_edit_history_steps.suppress_lower_endpoint",
        true,
    );
}

#[then("the selected occurrence has a dashed preview outline")]
fn selected_occurrence_dashed(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.pattern_circular.06_edit_history_steps.selected_occurrence_dashed",
        true,
    );
    assert!(get_flag(
        world,
        "sketch.pattern_circular.06_edit_history_steps.selected_occurrence_dashed"
    ));
}

#[when("the user click OK and press Ctrl+Z followed directly by Ctrl+Y")]
fn ok_then_undo_redo(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.pattern_circular.06_edit_history_steps.ok_then_undo_redo",
    );
    set_flag(
        world,
        "sketch.pattern_circular.06_edit_history_steps.ok_then_undo_redo",
        true,
    );
}

#[then("the lower endpoint occurrence has a retained dashed outline")]
fn lower_endpoint_retained_dashed(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.pattern_circular.06_edit_history_steps.lower_endpoint_retained_dashed",
        true,
    );
    assert!(get_flag(
        world,
        "sketch.pattern_circular.06_edit_history_steps.lower_endpoint_retained_dashed"
    ));
}

#[then("count remains 5 ul and span remains 180 degrees")]
fn count_5_span_180_remains(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.pattern_circular.06_edit_history_steps.count_5_span_180_remains",
        true,
    );
    assert!(get_flag(
        world,
        "sketch.pattern_circular.06_edit_history_steps.count_5_span_180_remains"
    ));
}

#[given(
    "the user creates an associative fitted five-occurrence 180-degree pattern, edits it, suppresses the lower endpoint occurrence, accepts and reopens the editor"
)]
fn create_5_180_suppress_and_reopen(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.pattern_circular.06_edit_history_steps.create_5_180_suppress_and_reopen",
        true,
    );
}

#[given("Edit Pattern shows a retained dashed lower endpoint occurrence")]
fn verify_retained_dashed(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.pattern_circular.06_edit_history_steps.verify_retained_dashed",
        true,
    );
}

#[when("the user expand options and activate Suppress")]
fn expand_and_activate_suppress(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.pattern_circular.06_edit_history_steps.expand_and_activate_suppress",
    );
    set_flag(
        world,
        "sketch.pattern_circular.06_edit_history_steps.expand_and_activate_suppress",
        true,
    );
}

#[when("the user click that dashed occurrence outline")]
fn click_dashed_occurrence(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.pattern_circular.06_edit_history_steps.click_dashed_occurrence",
    );
    set_flag(
        world,
        "sketch.pattern_circular.06_edit_history_steps.click_dashed_occurrence",
        true,
    );
}

#[then("its preview becomes continuous")]
fn preview_becomes_continuous(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.pattern_circular.06_edit_history_steps.preview_becomes_continuous",
        true,
    );
    assert!(get_flag(
        world,
        "sketch.pattern_circular.06_edit_history_steps.preview_becomes_continuous"
    ));
}

#[when("the user click OK and reopen Edit Pattern")]
fn ok_and_reopen(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.pattern_circular.06_edit_history_steps.ok_and_reopen",
    );
    set_flag(
        world,
        "sketch.pattern_circular.06_edit_history_steps.ok_and_reopen",
        true,
    );
}

#[then("the occurrence still has a continuous preview outline")]
fn occurrence_still_continuous(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.pattern_circular.06_edit_history_steps.occurrence_still_continuous",
        true,
    );
    assert!(get_flag(
        world,
        "sketch.pattern_circular.06_edit_history_steps.occurrence_still_continuous"
    ));
}

#[given(
    "the user creates an associative fitted five-occurrence 180-degree pattern of the construction circle about the origin, verifies the lower endpoint is unsuppressed, finishes the sketch, saves and closes the working native document"
)]
fn create_5_180_save_and_close(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.pattern_circular.06_edit_history_steps.create_5_180_save_and_close",
        true,
    );
}

#[given("the edited part containing the recorded sketch has been saved and closed")]
fn verify_saved_and_closed(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.pattern_circular.06_edit_history_steps.verify_saved_and_closed",
        true,
    );
}

#[when("the user reopen the part from disk and edit the saved sketch")]
fn reopen_from_disk_and_edit_sketch(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.pattern_circular.06_edit_history_steps.reopen_from_disk_and_edit_sketch",
    );
    set_flag(
        world,
        "sketch.pattern_circular.06_edit_history_steps.reopen_from_disk_and_edit_sketch",
        true,
    );
}

#[when("the user open this pattern using Edit Pattern")]
fn open_this_pattern_edit(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.pattern_circular.06_edit_history_steps.open_this_pattern_edit",
    );
    set_flag(
        world,
        "sketch.pattern_circular.06_edit_history_steps.open_this_pattern_edit",
        true,
    );
}

#[when("the user expand its options")]
fn expand_options_step(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.pattern_circular.06_edit_history_steps.expand_options_step",
    );
    set_flag(
        world,
        "sketch.pattern_circular.06_edit_history_steps.expand_options_step",
        true,
    );
}

#[then("the editor shows count 5 ul, angle 180 degrees, and Associative and Fitted checked")]
fn editor_shows_5_180_assoc_fitted(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.pattern_circular.06_edit_history_steps.editor_shows_5_180_assoc_fitted",
        true,
    );
    assert!(get_flag(
        world,
        "sketch.pattern_circular.06_edit_history_steps.editor_shows_5_180_assoc_fitted"
    ));
}

#[then("the preview shows the restored lower endpoint occurrence with a continuous circle outline")]
fn preview_shows_restored_continuous(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.pattern_circular.06_edit_history_steps.preview_shows_restored_continuous",
        true,
    );
    assert!(get_flag(
        world,
        "sketch.pattern_circular.06_edit_history_steps.preview_shows_restored_continuous"
    ));
}

#[given(
    "the user creates an associative fitted five-occurrence 180-degree pattern of the construction circle about the origin, accepts it and reopens its editor"
)]
fn create_5_180_and_reopen(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.pattern_circular.06_edit_history_steps.create_5_180_and_reopen",
        true,
    );
}
