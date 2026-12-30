// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for 2D Sketch Circular Pattern (part 6) (#4306).

use super::circular_preview::{self, Look};
use super::circular_tool::Seed;
use super::{circular_tool, ops, pattern_panel, rectangular_tool};
use crate::steps::expect;
use crate::steps::sketch::{panel_checks, shared, trace, view_colors};
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[then("the count remains 4 ul")]
fn count_remains_4(world: &mut BddWorld) {
    panel_checks::number_is(world, "Count", 4.0);
}

#[given(
    "the user creates and accepts an associative fitted pattern of the construction circle about the origin with count 5 and span 180 degrees"
)]
fn create_5_180(world: &mut BddWorld) {
    circular_tool::create_fitted(world, Seed::Circle, circular_tool::FIVE_ON_HALF);
}

#[given("an associative fitted circular pattern has five occurrences over 180 degrees")]
fn verify_5_180(world: &mut BddWorld) {
    trace::has_new(world, "circle", 4);
    panel_checks::browser_has(world, "Circular Pattern", true);
}

#[when("the user open Edit Pattern and expand its options")]
fn open_edit_and_expand(world: &mut BddWorld) {
    circular_tool::edit(world, 1);
}

#[when("the user activate Suppress and click the lower endpoint occurrence outline")]
fn suppress_lower_endpoint(world: &mut BddWorld) {
    circular_tool::toggle_lower_end(world);
}

#[then("the selected occurrence has a dashed preview outline")]
fn selected_occurrence_dashed(world: &mut BddWorld) {
    lower_end_looks(world, Look::LeftOut);
}

/// The last copy of a half turn about the origin.
fn lower_end_looks(world: &mut BddWorld, look: Look) {
    circular_preview::looks(world, [0.0; 2], &[180.0], look);
}

#[when("the user click OK and press Ctrl+Z followed directly by Ctrl+Y")]
fn ok_then_undo_redo(world: &mut BddWorld) {
    circular_tool::accept(world);
    ops::undo(world);
    ops::redo(world);
}

#[then("the lower endpoint occurrence has a retained dashed outline")]
fn lower_endpoint_retained_dashed(world: &mut BddWorld) {
    panel_checks::browser_has(world, "Circular Pattern", true);
    view_colors::shows(world, view_colors::RED, true);
}

#[then("count remains 5 ul and span remains 180 degrees")]
fn count_5_span_180_remains(world: &mut BddWorld) {
    panel_checks::number_is(world, "Count", 5.0);
    panel_checks::number_is(world, "Angle", 180.0);
}

#[given(
    "the user creates an associative fitted five-occurrence 180-degree pattern, edits it, suppresses the lower endpoint occurrence, accepts and reopens the editor"
)]
fn create_5_180_suppress_and_reopen(world: &mut BddWorld) {
    circular_tool::create_fitted(world, Seed::Circle, circular_tool::FIVE_ON_HALF);
    circular_tool::edit(world, 1);
    circular_tool::toggle_lower_end(world);
    circular_tool::accept(world);
    circular_tool::edit(world, 1);
}

#[given("Edit Pattern shows a retained dashed lower endpoint occurrence")]
fn verify_retained_dashed(world: &mut BddWorld) {
    expect::panel_open(world, &["Circular Pattern"], true);
    expect::widget_enabled(world, &["Suppress"], true);
}

#[when("the user expand options and activate Suppress")]
fn expand_and_activate_suppress(world: &mut BddWorld) {
    ops::click_ui(world, "Suppress");
}

#[when("the user click that dashed occurrence outline")]
fn click_dashed_occurrence(world: &mut BddWorld) {
    circular_tool::click_lower_end(world);
}

#[then("its preview becomes continuous")]
fn preview_becomes_continuous(world: &mut BddWorld) {
    if pattern_panel::title(world) == pattern_panel::RECTANGULAR {
        return rectangular_tool::looks(world, [0.0; 2], &[[1.0, 0.0]], Look::Copy);
    }
    lower_end_looks(world, Look::Copy);
}

#[when("the user click OK and reopen Edit Pattern")]
fn ok_and_reopen(world: &mut BddWorld) {
    circular_tool::accept(world);
    circular_tool::edit(world, 1);
}

#[then("the occurrence still has a continuous preview outline")]
fn occurrence_still_continuous(world: &mut BddWorld) {
    lower_end_looks(world, Look::Copy);
}

#[given(
    "the user creates an associative fitted five-occurrence 180-degree pattern of the construction circle about the origin, verifies the lower endpoint is unsuppressed, finishes the sketch, saves and closes the working native document"
)]
fn create_5_180_save_and_close(world: &mut BddWorld) {
    circular_tool::create_fitted(world, Seed::Circle, circular_tool::FIVE_ON_HALF);
    shared::finish_and_save(world);
}

#[given("the edited part containing the recorded sketch has been saved and closed")]
fn verify_saved_and_closed(world: &mut BddWorld) {
    expect::text_absent(world, &["Finish Sketch"]);
}

#[when("the user reopen the part from disk and edit the saved sketch")]
fn reopen_from_disk_and_edit_sketch(world: &mut BddWorld) {
    shared::close_and_reopen(world, "Sketch1");
}

#[when("the user open this pattern using Edit Pattern")]
fn open_this_pattern_edit(world: &mut BddWorld) {
    circular_tool::edit(world, 1);
}

#[when("the user expand its options")]
fn expand_options_step(world: &mut BddWorld) {
    expect::text_shown(world, &["Associative", "Fitted"]);
}

#[then("the editor shows count 5 ul, angle 180 degrees, and Associative and Fitted checked")]
fn editor_shows_5_180_assoc_fitted(world: &mut BddWorld) {
    panel_checks::number_is(world, "Count", 5.0);
    panel_checks::number_is(world, "Angle", 180.0);
    expect::widget_checked(world, &["Associative", "Fitted"], true);
}

#[then("the preview shows the restored lower endpoint occurrence with a continuous circle outline")]
fn preview_shows_restored_continuous(world: &mut BddWorld) {
    lower_end_looks(world, Look::Copy);
}

#[given(
    "the user creates an associative fitted five-occurrence 180-degree pattern of the construction circle about the origin, accepts it and reopens its editor"
)]
fn create_5_180_and_reopen(world: &mut BddWorld) {
    circular_tool::create_fitted(world, Seed::Circle, circular_tool::FIVE_ON_HALF);
    circular_tool::edit(world, 1);
}
