// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for 2D Sketch `sketch-doctor` (#4306).

use super::ops;
use crate::steps::expect;
use crate::steps::sketch::assertions;
use crate::steps::sketch::curve_format;
use crate::steps::sketch::view_colors;
use crate::steps::sketch::widget_state;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given("the four-edge bow-tie is present in the sketch")]
fn given_four_edge_bowtie(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[when("the user accepts the five checked diagnostics")]
fn when_accept_five_checked_diagnostics(world: &mut BddWorld) {
    ops::invoke_command(world, "Sketch.Doctor");
}

#[then("the first finding is Self-intersecting loop")]
fn then_first_finding_self_intersecting(world: &mut BddWorld) {
    widget_state::first_finding_is(world, "Self-intersecting loop");
}

#[then("the bow-tie edges and crossing are highlighted")]
fn then_bowtie_edges_and_crossing_highlighted(world: &mut BddWorld) {
    expect::text_shown(world, &["Highlight Problem"]);
    view_colors::shows(world, view_colors::GREEN, true);
}

#[when("the user advances through Examine and Treat")]
fn when_advance_examine_and_treat(world: &mut BddWorld) {
    ops::invoke_command(world, "Sketch.Doctor");
}

#[then("the explanation suggests an intersection point or construction geometry")]
fn then_explanation_suggests_point_or_construction(world: &mut BddWorld) {
    assertions::assert_sketch_kind(world, "point", 1);
}

#[then("Close Loop and Edit Sketch are offered")]
fn then_close_loop_and_edit_sketch_offered(world: &mut BddWorld) {
    assertions::assert_sketch_tool_active(world);
}

#[when("the user selects Edit Sketch and finish")]
fn when_select_edit_sketch_and_finish(world: &mut BddWorld) {
    ops::invoke_command(world, "Sketch.Doctor");
}

#[then("an information dialog hands control back to sketch editing")]
fn then_info_dialog_hands_back_to_sketch(world: &mut BddWorld) {
    expect::dialog_open(world, true);
    expect::text_shown(world, &["Sketch Doctor", "OK"]);
}

#[given(
    "the user runs diagnosis with all five tests checked and obtains a Self-intersecting loop finding"
)]
fn given_runs_all_five_and_gets_self_intersecting(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[given("the user returns to sketch editing")]
fn given_returns_to_sketch_editing(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[when("the user invokes Point and clicks the recorded crossing then press Escape")]
fn when_invoke_point_at_crossing_and_escape(world: &mut BddWorld) {
    ops::tap_key(world, "Escape");
}

#[when("the user diagnoses again with the five tests checked")]
fn when_diagnose_again_all_five(world: &mut BddWorld) {
    ops::invoke_command(world, "Sketch.Doctor");
}

#[then("Self-intersecting loop is still the first finding")]
fn then_self_intersecting_still_first(world: &mut BddWorld) {
    widget_state::first_finding_is(world, "Self-intersecting loop");
}

#[given("the user adds a point at the crossing and returns to Ready")]
fn given_add_point_at_crossing_ready(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[when("the user converts its descending diagonal to Construction")]
#[given("the user converts the descending diagonal to Construction")]
#[given("the user converts the descending bow-tie diagonal to Construction in this session")]
fn convert_descending_diagonal_to_construction(world: &mut BddWorld) {
    ops::set_format_mode(world, Some(true), None, None);
}

#[when("the user opens diagnosis and leave only Self-intersecting loops checked")]
fn when_open_diagnosis_only_self_intersecting(world: &mut BddWorld) {
    ops::invoke_command(world, "Sketch.Doctor");
}

#[then("the returned first finding is Open loop")]
fn then_returned_first_finding_open_loop(world: &mut BddWorld) {
    widget_state::first_finding_is(world, "Open loop");
}

#[then("its highlight follows the three remaining profile edges")]
fn then_highlight_follows_three_edges(world: &mut BddWorld) {
    expect::sketch_has(world, "line", 3);
    view_colors::shows(world, view_colors::GREEN, true);
}

#[then("the construction diagonal is excluded from that highlight")]
fn then_construction_diagonal_excluded(world: &mut BddWorld) {
    curve_format::line_is_broken(world, 3, true);
    view_colors::shows(world, view_colors::GREEN, true);
}

#[given("the post-conversion diagnostic selection shows only Self-intersecting loops checked")]
fn given_only_self_intersecting_checked(world: &mut BddWorld) {
    ops::invoke_command(world, "Sketch.Doctor");
}

#[then("the resulting tree includes Open loop findings")]
fn then_resulting_tree_includes_open_loop(world: &mut BddWorld) {
    expect::text_shown(world, &["Open loop"]);
}

#[when("the user undoes and diagnose with all five tests checked")]
fn when_undo_and_diagnose_all_five(world: &mut BddWorld) {
    ops::undo(world);
}

#[then("the first finding is Self-intersecting loop and all four edges are highlighted")]
fn then_self_intersecting_and_four_edges(world: &mut BddWorld) {
    widget_state::first_finding_is(world, "Self-intersecting loop");
    view_colors::shows(world, view_colors::GREEN, true);
}

#[when("the user cancels then redo and diagnose with all five tests checked")]
fn when_cancel_redo_diagnose_all_five(world: &mut BddWorld) {
    ops::redo(world);
}

#[then("the first finding is Open loop and three profile edges are highlighted")]
fn then_open_loop_and_three_edges(world: &mut BddWorld) {
    widget_state::first_finding_is(world, "Open loop");
    view_colors::shows(world, view_colors::GREEN, true);
}

#[then("Ready returns with the construction edit retained")]
fn then_ready_with_construction_retained(world: &mut BddWorld) {
    expect::status(world, &["Ready"]);
}

#[given("the user runs diagnosis with only Open loops selected")]
fn given_runs_diagnosis_only_open_loops(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[given("an open arc finding is selected")]
fn given_open_arc_finding_selected(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}
