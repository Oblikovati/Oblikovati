// SPDX-License-Identifier: GPL-2.0-only
//! Move with the lines of the hourglass fixture (move-30 to move-32) (#4306, #4430).

use super::{
    hourglass, move_setup, ops, rotate_state,
    shift_precise::{self, XY},
    shift_tool::{self, MOVE, MoveOptions},
};
use crate::steps::{expect, sketch::dimensions_group::line_tool};
use crate::world::BddWorld;
use cucumber::{given, then, when};

/// The displacement of the two lines, in centimeters.
const UPWARD: [f64; 2] = [0.0, 0.5];
const MULTI: MoveOptions = MoveOptions {
    copy: false,
    precise: false,
    single: false,
};
/// A line with a smaller change of its length, in centimeters, did not deform.
const DEFORMED_CM: f64 = 0.05; // tol:test

/// The lengths of the lines of the sketch, in centimeters.
fn lengths(world: &BddWorld) -> Vec<f64> {
    let count = rotate_state::curves(world).len();
    let length = |line: usize| {
        let [from, to] = line_tool::ends(world, line);
        (to[0] - from[0]).hypot(to[1] - from[1])
    };
    (0..count).map(length).collect()
}

/// Both lines moved, and at least the two diagonals got a different length.
fn pair_is_moved(world: &mut BddWorld, before: &[f64]) {
    shift_tool::is_moved_with_others(world);
    let after = lengths(world);
    let deformed = before
        .iter()
        .zip(&after)
        .filter(|(a, b)| (*a - *b).abs() > DEFORMED_CM);
    assert_eq!(
        deformed.count(),
        2,
        "diagonals: lengths {before:?}, then {after:?} (cm)"
    );
}

#[given("the user opens Move and disables Copy, Precise Input and Optimize for Single Selection")]
fn open_move_multi(world: &mut BddWorld) {
    move_setup::open(world, MULTI);
}

#[given("Copy and Precise Input are off and optimization is off")]
fn verify_multi_off(world: &mut BddWorld) {
    shift_tool::move_has(world, MULTI);
}

#[when("the upper line and lower hourglass edge are selected by separate ordinary clicks")]
fn select_two_hourglass_sources(world: &mut BddWorld) {
    let text = serde_json::to_string(&lengths(world)).expect("lengths as JSON");
    world.sketch.kv.insert("line_lengths".into(), text);
    hourglass::pick_pair(world);
}

#[then("both are highlighted and selects remains active")]
fn both_selected_and_active(world: &mut BddWorld) {
    hourglass::pair_is_selected(world);
    shift_tool::asks_for_geometry(world, MOVE);
}

#[when("Base Point and the canvas base and endpoint are supplied")]
fn supply_multi_base_and_end(world: &mut BddWorld) {
    hourglass::place(world, MOVE, UPWARD);
}

#[then("both selected lines move up while connected hourglass diagonals deform")]
fn assert_hourglass_moved(world: &mut BddWorld) {
    let before = &world.sketch.kv["line_lengths"];
    let before: Vec<f64> = serde_json::from_str(before).expect("lengths as JSON");
    pair_is_moved(world, &before);
}

#[then("the displaced pair and deformed hourglass return")]
fn displaced_pair_returns(world: &mut BddWorld) {
    rotate_state::is_at(world, 0);
}

#[given(
    "the user opens Move with Copy, Precise Input and optimization off, selects the upper line and lower hourglass edge, moves them together upward, and clicks Done in this session"
)]
fn move_pair_and_finish(world: &mut BddWorld) {
    move_setup::open(world, MULTI);
    let before = lengths(world);
    hourglass::pick_pair(world);
    hourglass::place(world, MOVE, UPWARD);
    pair_is_moved(world, &before);
    shift_tool::finish(world);
}

#[given("the two-source Move has been accepted and Done clicked")]
fn move_is_closed(world: &mut BddWorld) {
    shift_tool::ended_unchanged(world, MOVE);
}

#[when("Undo is pressed once")]
fn press_undo(world: &mut BddWorld) {
    ops::undo(world);
}

#[then("both selected lines and the hourglass return to their original positions")]
#[then("the original fixture is restored")]
#[then("the upper line returns to its original position")]
fn original_lines_restored(world: &mut BddWorld) {
    rotate_state::is_at(world, 1);
}

#[given(
    "the user opens Move, enables Precise Input, selects the upper line, chooses its base point and selects X and Y endpoint entry"
)]
fn setup_signed_input(world: &mut BddWorld) {
    move_setup::open(world, move_setup::PRECISE);
    hourglass::pick_upper_and_base(world, MOVE);
    shift_precise::choose_mode(world, XY);
}

#[given("the upper line is selected with precise X and Y endpoint entry active")]
fn upper_line_at_endpoint(world: &mut BddWorld) {
    expect::field_value(world, "Coordinate mode", XY);
    shift_tool::asks_for_end(world, MOVE);
}

#[when("q is typed into X and Return is pressed")]
fn type_invalid_q(world: &mut BddWorld) {
    shift_precise::replace(world, "X", "q");
    ops::tap_key(world, "Return");
}

#[then("the red invalid input remains at endpoint selection without an accepted placement")]
fn invalid_text_rejected(world: &mut BddWorld) {
    expect::field_value(world, "X", "q");
    expect::red_text(world, "X");
    shift_tool::asks_for_end(world, MOVE);
    rotate_state::is_at(world, 0);
}

#[when("separate keys replace X with -5 and Y with 0")]
fn replace_with_signed_numeric(world: &mut BddWorld) {
    shift_precise::type_pair(world, XY, ["-5", "0"]);
    shift_tool::typed(world, [-0.5, 0.0]);
}

#[then("Move returns to geometry selection with the displaced line")]
fn upper_line_displaced(world: &mut BddWorld) {
    shift_tool::asks_for_geometry(world, MOVE);
    shift_tool::is_moved(world);
}
