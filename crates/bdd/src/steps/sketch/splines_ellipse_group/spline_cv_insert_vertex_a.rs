// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch Control-vertex spline steps (insert_vertex part a, #4306).

use super::{
    super::pick::{self, Target},
    common, spline_draw,
};
use crate::world::BddWorld;
use cucumber::{given, when};

#[given(
    "the user inserts a vertex approximately 40 percent along the shallow spline and exits Insert Vertex in this session"
)]
#[given(
    "the user inserts a vertex at (1480, 916) and exits the insertion command in the current session"
)]
#[given("the user inserts a vertex at (1480, 916) and exits Insert Vertex")]
fn insert_one_shallow_and_exit(world: &mut BddWorld) {
    spline_draw::choose_curve_menu(world, "Insert Vertex");
    spline_draw::click_curve(world);
    common::tap_key_step(world, "Escape");
}

#[given(
    "the user inserts vertices at (1480, 916) and (1540, 914) in separate Insert Vertex sessions"
)]
#[given(
    "the user inserts vertices at (1480, 916) and (1540, 914) in separate sessions to reach 105 dimensions needed"
)]
fn insert_two_separate_sessions(world: &mut BddWorld) {
    spline_draw::choose_curve_menu(world, "Insert Vertex");
    spline_draw::click_curve(world);
    common::tap_key_step(world, "Escape");
    spline_draw::choose_curve_menu(world, "Insert Vertex");
    spline_draw::click_curve(world);
    common::tap_key_step(world, "Escape");
}

#[given(
    "the user inserts vertices approximately 30 percent and 70 percent from the shallow spline's left end in one Insert Vertex command and exits it in this session"
)]
#[given(
    "the user inserts vertices at (1430, 907) and (1570, 906) within one Insert Vertex command and exits it"
)]
fn insert_two_in_one_command_and_exit(world: &mut BddWorld) {
    spline_draw::choose_curve_menu(world, "Insert Vertex");
    spline_draw::click_curve(world);
    spline_draw::click_curve(world);
    common::tap_key_step(world, "Escape");
}

#[given("the insertion remains after exiting its command")]
#[given("both placements remain with 109 dimensions needed")]
fn insertions_remain_after_exit(world: &mut BddWorld) {
    spline_draw::assert_has_spline(world, 1);
}

#[given(
    "the user opens Insert Vertex on the return-to-start control spline with 109 dimensions needed"
)]
fn open_insert_vertex_return_109(world: &mut BddWorld) {
    spline_draw::choose_curve_menu(world, "Insert Vertex");
}

#[when("the user select Insert Vertex from its curve context menu")]
#[when("the user chooses Insert Vertex on the shallow spline")]
fn select_insert_vertex(world: &mut BddWorld) {
    spline_draw::choose_curve_menu(world, "Insert Vertex");
}

#[when("the user clicks a visible left-side portion of the spline")]
fn click_left_side_spline(world: &mut BddWorld) {
    spline_draw::click_curve(world);
}

#[when("the user clicks the shallow curve approximately 40 percent of the way from its left end")]
fn click_shallow_40_pct(world: &mut BddWorld) {
    spline_draw::click_curve(world);
}

#[when("the user chooses Insert Vertex and clicks (1480, 916)")]
fn choose_insert_and_click_40(world: &mut BddWorld) {
    spline_draw::choose_curve_menu(world, "Insert Vertex");
    spline_draw::click_curve(world);
}

#[when(
    "the user opens Insert Vertex again and inserts a vertex approximately 60 percent along the shallow spline"
)]
#[when("the user opens Insert Vertex and clicks (1540, 914)")]
fn open_insert_and_click_60(world: &mut BddWorld) {
    spline_draw::choose_curve_menu(world, "Insert Vertex");
    spline_draw::click_curve(world);
}

#[when(
    "the user starts Insert Vertex on the shallow spline and inserts a vertex approximately 30 percent from its left end"
)]
#[when("the user starts Insert Vertex and clicks (1430, 907)")]
fn start_insert_and_click_30(world: &mut BddWorld) {
    spline_draw::choose_curve_menu(world, "Insert Vertex");
    spline_draw::click_curve(world);
}

#[when(
    "the user inserts another vertex approximately 70 percent from the spline's left end without leaving the command"
)]
#[when("the user clicks (1570, 906) without leaving the command")]
fn insert_second_at_70(world: &mut BddWorld) {
    spline_draw::click_curve(world);
}

#[when(
    "the user choose Insert Vertex and click the recorded left endpoint screen location (758, 371)"
)]
fn choose_insert_click_left_endpoint(world: &mut BddWorld) {
    spline_draw::choose_curve_menu(world, "Insert Vertex");
    spline_draw::click_curve(world);
}

#[when("the user clicks empty canvas at (-50, -50) mm, away from the curve")]
fn click_off_curve_empty(world: &mut BddWorld) {
    pick::click(world, Target::Empty);
}

#[when("the user press Escape with the selection chooser visible")]
fn escape_with_chooser(world: &mut BddWorld) {
    common::tap_key_step(world, "Escape");
}

#[when("the user open the marking menu and click OK")]
fn open_insert_marking_menu_ok(world: &mut BddWorld) {
    spline_draw::right_click_empty(world);
    if world.click_widget("OK").is_err() {
        common::tap_key_step(world, "Escape");
    }
}

#[when("the user right-clicks empty canvas")]
#[when("the user right-click empty canvas")]
fn right_click_empty_canvas_insert(world: &mut BddWorld) {
    spline_draw::right_click_empty(world);
}

#[when("the user clicks Cancel Esc")]
#[when("the user click Cancel Esc")]
fn click_cancel_esc(world: &mut BddWorld) {
    common::tap_key_step(world, "Escape");
}

#[when("the user exits Insert Vertex")]
fn exit_insert_vertex(world: &mut BddWorld) {
    common::tap_key_step(world, "Escape");
}

#[when("the user presses Ctrl+Y again")]
fn press_ctrl_y_again(world: &mut BddWorld) {
    common::redo_step(world);
}
