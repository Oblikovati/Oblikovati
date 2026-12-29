// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch Control-vertex spline steps (insert_vertex part a, #4306).

use super::{
    super::{
        pick::{self, Target},
        primitives_group::rect_tool,
    },
    common, spline_draw,
    spline_history::{self, insert_and_leave},
};
use crate::{steps::expect, world::BddWorld};
use cucumber::{given, when};

/// The recorded places on the shallow spline, as parts of its width from its left end: it goes from
/// 1400 to 1600 on the recorded screen.
const AT_1480: f64 = 0.4;
const AT_1540: f64 = 0.7;
const AT_1430: f64 = 0.15;
const AT_1570: f64 = 0.85;
/// A place outside the curves of the return-to-start fixture, in centimeters.
const OFF_CURVE: [f64; 2] = [-5.0, -5.0];

#[given(
    "the user inserts a vertex approximately 40 percent along the shallow spline and exits Insert Vertex in this session"
)]
#[given(
    "the user inserts a vertex at (1480, 916) and exits the insertion command in the current session"
)]
#[given("the user inserts a vertex at (1480, 916) and exits Insert Vertex")]
fn insert_one_shallow_and_exit(world: &mut BddWorld) {
    insert_and_leave(world, &[AT_1480]);
}

#[given(
    "the user inserts vertices at (1480, 916) and (1540, 914) in separate Insert Vertex sessions"
)]
#[given(
    "the user inserts vertices at (1480, 916) and (1540, 914) in separate sessions to reach 105 dimensions needed"
)]
fn insert_two_separate_sessions(world: &mut BddWorld) {
    insert_and_leave(world, &[AT_1480]);
    insert_and_leave(world, &[AT_1540]);
}

#[given(
    "the user inserts vertices approximately 30 percent and 70 percent from the shallow spline's left end in one Insert Vertex command and exits it in this session"
)]
fn insert_at_30_and_70_percent(world: &mut BddWorld) {
    insert_and_leave(world, &[0.3, 0.7]);
}

#[given(
    "the user inserts vertices at (1430, 907) and (1570, 906) within one Insert Vertex command and exits it"
)]
fn insert_two_in_one_command_and_exit(world: &mut BddWorld) {
    insert_and_leave(world, &[AT_1430, AT_1570]);
}

#[given("the insertion remains after exiting its command")]
#[given("both placements remain with 109 dimensions needed")]
fn insertions_remain_after_exit(world: &mut BddWorld) {
    spline_history::is_at(world, 0);
    expect::status(world, &["Ready"]);
}

#[given(
    "the user opens Insert Vertex on the return-to-start control spline with 109 dimensions needed"
)]
fn open_insert_vertex_return_109(world: &mut BddWorld) {
    spline_history::start(world);
    spline_history::asks_for_place(world);
    expect::dimensions_needed(world, 109);
}

#[when("the user select Insert Vertex from its curve context menu")]
#[when("the user chooses Insert Vertex on the shallow spline")]
fn select_insert_vertex(world: &mut BddWorld) {
    spline_history::start(world);
}

#[when("the user clicks a visible left-side portion of the spline")]
fn click_left_side_spline(world: &mut BddWorld) {
    spline_history::click_from_left(world, 0.3);
}

#[when("the user clicks the shallow curve approximately 40 percent of the way from its left end")]
fn click_shallow_40_pct(world: &mut BddWorld) {
    spline_history::click_from_left(world, 0.4);
}

#[when("the user chooses Insert Vertex and clicks (1480, 916)")]
fn choose_insert_and_click_40(world: &mut BddWorld) {
    spline_history::start(world);
    spline_history::click_from_left(world, AT_1480);
}

#[when(
    "the user opens Insert Vertex again and inserts a vertex approximately 60 percent along the shallow spline"
)]
fn insert_again_at_60_percent(world: &mut BddWorld) {
    spline_history::start(world);
    spline_history::click_from_left(world, 0.6);
}

#[when("the user opens Insert Vertex and clicks (1540, 914)")]
fn insert_at_1540(world: &mut BddWorld) {
    spline_history::start(world);
    spline_history::click_from_left(world, AT_1540);
}

#[when(
    "the user starts Insert Vertex on the shallow spline and inserts a vertex approximately 30 percent from its left end"
)]
fn insert_at_30_percent(world: &mut BddWorld) {
    spline_history::start(world);
    spline_history::click_from_left(world, 0.3);
}

#[when("the user starts Insert Vertex and clicks (1430, 907)")]
fn insert_at_1430(world: &mut BddWorld) {
    spline_history::start(world);
    spline_history::click_from_left(world, AT_1430);
}

#[when(
    "the user inserts another vertex approximately 70 percent from the spline's left end without leaving the command"
)]
fn insert_second_at_70_percent(world: &mut BddWorld) {
    spline_history::click_from_left(world, 0.7);
}

#[when("the user clicks (1570, 906) without leaving the command")]
fn insert_second_at_1570(world: &mut BddWorld) {
    spline_history::click_from_left(world, AT_1570);
}

#[when(
    "the user choose Insert Vertex and click the recorded left endpoint screen location (758, 371)"
)]
fn choose_insert_click_left_endpoint(world: &mut BddWorld) {
    spline_history::start(world);
    spline_history::click_from_left(world, 0.0);
}

#[when("the user clicks empty canvas at (-50, -50) mm, away from the curve")]
fn click_off_curve_empty(world: &mut BddWorld) {
    pick::look_at_area(world, [0.0, 0.0], 16.0);
    pick::click(world, Target::At(OFF_CURVE));
}

#[when("the user press Escape with the selection chooser visible")]
fn escape_with_chooser(world: &mut BddWorld) {
    common::tap_key_step(world, "Escape");
}

#[when("the user open the marking menu and click OK")]
fn open_insert_marking_menu_ok(world: &mut BddWorld) {
    spline_draw::right_click_empty(world);
    expect::menu_open(world, true);
    common::click_ui(world, "OK");
}

#[when("the user right-clicks empty canvas")]
#[when("the user right-click empty canvas")]
fn right_click_empty_canvas_insert(world: &mut BddWorld) {
    spline_draw::right_click_empty(world);
}

#[when("the user clicks Cancel Esc")]
#[when("the user click Cancel Esc")]
fn click_cancel_esc(world: &mut BddWorld) {
    common::click_ui(world, "Cancel Esc");
}

#[when("the user exits Insert Vertex")]
fn exit_insert_vertex(world: &mut BddWorld) {
    rect_tool::leave(world);
}

#[when("the user presses Ctrl+Y again")]
fn press_ctrl_y_again(world: &mut BddWorld) {
    common::redo_step(world);
}
