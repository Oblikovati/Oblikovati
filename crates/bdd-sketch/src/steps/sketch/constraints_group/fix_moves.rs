// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch `fix` (fix_moves) Cucumber steps (#4306).

use super::fix_core::{AT_START, FIX, point};
use super::{common, relation_flow};
use crate::steps::expect;
use crate::steps::sketch::dimensions_group::{line_tool, round_tool};
use crate::steps::sketch::pick::{self, Target};
use crate::steps::sketch::shared::open_folded_tool;
use crate::steps::sketch::{measure_tool, trace};
use crate::wait::wait_for;
use crate::world::BddWorld;
use cucumber::{then, when};
use std::time::Duration;

/// The list of the choices for the next time.
const FREQUENCY: &str = "Show this message";
const FAILURE: &str = "The selected geometry could not be moved";
/// The base point of each move, away from the geometry, and the way to the end point, in
/// centimeters.
const BESIDE: [f64; 2] = [0.4, 0.3];
const DISTANCE: [f64; 2] = [-0.5, 0.4];

/// The place where the first shape of the sketch starts.
fn first_place(world: &BddWorld) -> [f64; 2] {
    match line_tool::free_points(world).first() {
        Some(Target::At(at)) => *at,
        _ => line_tool::ends(world, 0)[0],
    }
}

/// Start Move, click the geometry at `target`, and click the base point beside it.
fn start_move(world: &mut BddWorld, target: Target) {
    let [x, y] = first_place(world);
    pick::look_at_area(world, [x, y], 4.0);
    open_folded_tool(world, "Modify", "Move");
    pick::click(world, target);
    let nodes = world.query_widgets().expect("query widgets");
    if nodes
        .iter()
        .any(|node| node.name == "Base Point" && node.enabled)
    {
        common::click_ui(world, "Base Point");
    }
    expect::status(world, &["base point"]);
    pick::click(world, Target::At([x + BESIDE[0], y + BESIDE[1]]));
}

/// The end point of the move.
fn destination(world: &BddWorld) -> Target {
    let [x, y] = first_place(world);
    Target::At([x + BESIDE[0] + DISTANCE[0], y + BESIDE[1] + DISTANCE[1]])
}

fn click_destination(world: &mut BddWorld) {
    expect::status(world, &["endpoint"]);
    let end = destination(world);
    pick::click(world, end);
}

/// Close the message about the refused move, and end Move.
fn close_failure(world: &mut BddWorld) {
    common::click_ui(world, "Cancel");
    expect::text_absent(world, &[FAILURE]);
    round_tool::leave(world);
}

#[when("Move is used with the fixed point and a base point")]
fn move_fixed_point_and_base(world: &mut BddWorld) {
    let point = point(world);
    start_move(world, point);
}

#[then("The MCAD Software asks whether constraints should be removed")]
#[then("a question offers Yes and No for constraint removal")]
fn asks_whether_constraints_removed(world: &mut BddWorld) {
    expect::text_shown(world, &["Remove Constraints"]);
    expect::widget_enabled(world, &["Yes", "No"], true);
}

#[when("No is chosen and a distinct destination is specified")]
fn choose_no_and_distinct_destination(world: &mut BddWorld) {
    common::click_ui(world, "No");
    expect::text_absent(world, &["Remove Constraints"]);
    click_destination(world);
}

#[then("The MCAD Software reports that the selected geometry could not be moved")]
fn reports_geometry_could_not_be_moved(world: &mut BddWorld) {
    expect::text_shown(world, &[FAILURE]);
}

#[when("the failure is canceled, Move is closed, and the point is measured")]
fn cancel_failure_close_move_measure_point(world: &mut BddWorld) {
    close_failure(world);
    let point = point(world);
    measure_tool::select(world, &[point]);
}

#[then("the point is still at X 0.000, Y 2.862, Z -85.283 mm")]
fn point_still_at_original_coordinates(world: &mut BddWorld) {
    measure_tool::reports_parts(world, &[AT_START]);
    trace::is_unchanged(world);
}

#[when("Move is applied to the point with a distinct destination")]
fn move_free_point_distinct_destination(world: &mut BddWorld) {
    let point = point(world);
    start_move(world, point);
    click_destination(world);
    round_tool::leave(world);
}

#[then("the point visibly moves and Measure records changed coordinates")]
fn point_moves_and_measure_records_change(world: &mut BddWorld) {
    trace::is_changed(world);
    let point = point(world);
    measure_tool::select(world, &[point]);
    let rows = measure_tool::rows(world);
    let has_place = |row: &String| row.starts_with("Point (");
    assert!(
        rows.iter().any(has_place) && !rows.iter().any(|row| row.contains(AT_START)),
        "Measure: expected a new place of the point, got {rows:?}"
    );
    measure_tool::close(world);
}

#[when("that Move is undone and Fix is applied")]
fn undo_move_and_apply_fix(world: &mut BddWorld) {
    common::undo_step(world);
    trace::is_reverted(world);
    let point = point(world);
    relation_flow::relate_and_leave(world, FIX, &[point]);
    trace::note_start(world);
}

#[when("Move is attempted with constraint removal declined")]
fn attempt_move_decline_removal(world: &mut BddWorld) {
    move_fixed_point_and_base(world);
    asks_whether_constraints_removed(world);
    choose_no_and_distinct_destination(world);
}

#[then("a movement failure is reported and Measure retains the original point coordinates")]
fn movement_failure_and_original_coordinates(world: &mut BddWorld) {
    reports_geometry_could_not_be_moved(world);
    cancel_failure_close_move_measure_point(world);
    point_still_at_original_coordinates(world);
}

#[when("Move selects the fixed line and its base point")]
fn move_selects_fixed_line_and_base(world: &mut BddWorld) {
    start_move(world, Target::Line);
}

#[when("the frequency dropdown is expanded")]
fn expand_move_frequency_dropdown(world: &mut BddWorld) {
    common::click_ui(world, FREQUENCY);
}

#[then("four choices are visible with Always show this message selected")]
fn move_frequency_four_choices_visible(world: &mut BddWorld) {
    let choices = [
        "Always show this message",
        "Show once per operation",
        "Suppress for this session",
        "Suppress permanently",
    ];
    expect::text_shown(world, &choices);
    expect::field_value(world, FREQUENCY, choices[0]);
}

#[then("Always is selected in the recorded state")]
fn move_frequency_always_selected(world: &mut BddWorld) {
    expect::field_value(world, FREQUENCY, "Always show this message");
}

#[when("the dropdown is closed without changing the selection")]
fn close_move_frequency_dropdown(world: &mut BddWorld) {
    // A click on the active choice closes the list. A key would answer the question.
    common::click_ui(world, "Always show this message");
    expect::text_absent(world, &["Suppress permanently"]);
    expect::field_value(world, FREQUENCY, "Always show this message");
}

#[when("Yes is chosen")]
fn choose_yes_for_constraint_removal(world: &mut BddWorld) {
    common::click_ui(world, "Yes");
}

#[then(
    "the question closes, the visible lock disappears, and a movement preview follows the pointer"
)]
fn question_closes_lock_disappears_preview_follows(world: &mut BddWorld) {
    expect::text_absent(world, &["Remove Constraints"]);
    relation_flow::mark_is_there(world, FIX, false);
    expect::status(world, &["endpoint"]);
    let [from, to] = line_tool::ends(world, 0);
    let middle = [0, 1].map(|axis| (from[axis] + to[axis]) * 0.5 + DISTANCE[axis]);
    assert!(
        !relation_flow::has_colored_ink(world, middle),
        "preview before the pointer is there"
    );
    let end = destination(world);
    pick::hover(world, end);
    let seen = wait_for(Duration::from_secs(3), || {
        relation_flow::has_colored_ink(world, middle).then_some(())
    });
    assert!(
        seen.is_some(),
        "preview: expected the moved line at {middle:?} (cm)"
    );
}

#[when("a distinct destination is selected")]
fn select_distinct_destination_for_line(world: &mut BddWorld) {
    click_destination(world);
}

#[then("the line moves without its lock and Move resets to geometry selection")]
fn line_moves_without_lock_and_resets(world: &mut BddWorld) {
    trace::has_moved(world, 1);
    relation_flow::has(world, FIX, 0);
    relation_flow::mark_is_there(world, FIX, false);
    expect::status(world, &["geometry"]);
}

#[when("Done, Undo, and Redo are used")]
fn done_undo_and_redo_used(world: &mut BddWorld) {
    round_tool::leave(world);
    common::undo_step(world);
    trace::is_reverted(world);
    relation_flow::has(world, FIX, 1);
    relation_flow::mark_is_there(world, FIX, true);
    common::redo_step(world);
}

#[then(
    "Ready returns and history restores the original fixed line followed by the moved unfixed line"
)]
fn ready_and_history_restores_fixed_then_moved(world: &mut BddWorld) {
    // The step before saw the fixed line after Undo.
    expect::status(world, &["Ready"]);
    trace::came_back(world);
    relation_flow::has(world, FIX, 0);
    relation_flow::mark_is_there(world, FIX, false);
}
