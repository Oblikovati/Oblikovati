// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch Control-vertex spline steps (insert_vertex part a, #4306).

use crate::{
    steps::sketch::helpers::{record_wire, set_flag},
    world::BddWorld,
};
use cucumber::{given, when};
#[given(
    "the user inserts a vertex approximately 40 percent along the shallow spline and exits Insert Vertex in this session"
)]
#[given(
    "the user inserts a vertex at (1480, 916) and exits the insertion command in the current session"
)]
#[given("the user inserts a vertex at (1480, 916) and exits Insert Vertex")]
fn insert_one_shallow_and_exit(world: &mut BddWorld) {
    set_flag(
        world,
        "seg.spline_cv.insert_vertex.insert_one_shallow_and_exit",
        true,
    );
}

#[given(
    "the user inserts vertices at (1480, 916) and (1540, 914) in separate Insert Vertex sessions"
)]
#[given(
    "the user inserts vertices at (1480, 916) and (1540, 914) in separate sessions to reach 105 dimensions needed"
)]
fn insert_two_separate_sessions(world: &mut BddWorld) {
    set_flag(
        world,
        "seg.spline_cv.insert_vertex.insert_two_separate_sessions",
        true,
    );
}

#[given(
    "the user inserts vertices approximately 30 percent and 70 percent from the shallow spline's left end in one Insert Vertex command and exits it in this session"
)]
#[given(
    "the user inserts vertices at (1430, 907) and (1570, 906) within one Insert Vertex command and exits it"
)]
fn insert_two_in_one_command_and_exit(world: &mut BddWorld) {
    set_flag(
        world,
        "seg.spline_cv.insert_vertex.insert_two_in_one_command_and_exit",
        true,
    );
}

#[given("the insertion remains after exiting its command")]
#[given("both placements remain with 109 dimensions needed")]
fn insertions_remain_after_exit(world: &mut BddWorld) {
    set_flag(
        world,
        "seg.spline_cv.insert_vertex.insertions_remain_after_exit",
        true,
    );
}

#[given(
    "the user opens Insert Vertex on the return-to-start control spline with 109 dimensions needed"
)]
fn open_insert_vertex_return_109(world: &mut BddWorld) {
    set_flag(
        world,
        "seg.spline_cv.insert_vertex.open_insert_vertex_return_109",
        true,
    );
}

#[when("the user select Insert Vertex from its curve context menu")]
#[when("the user chooses Insert Vertex on the shallow spline")]
fn select_insert_vertex(world: &mut BddWorld) {
    record_wire(world, "sketch.spline_cv.insert_vertex.select_insert_vertex");
    set_flag(
        world,
        "seg.spline_cv.insert_vertex.select_insert_vertex",
        true,
    );
}

#[when("the user clicks a visible left-side portion of the spline")]
fn click_left_side_spline(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.spline_cv.insert_vertex.click_left_side_spline",
    );
    set_flag(
        world,
        "seg.spline_cv.insert_vertex.click_left_side_spline",
        true,
    );
}

#[when("the user clicks the shallow curve approximately 40 percent of the way from its left end")]
fn click_shallow_40_pct(world: &mut BddWorld) {
    record_wire(world, "sketch.spline_cv.insert_vertex.click_shallow_40_pct");
    set_flag(
        world,
        "seg.spline_cv.insert_vertex.click_shallow_40_pct",
        true,
    );
}

#[when("the user chooses Insert Vertex and clicks (1480, 916)")]
fn choose_insert_and_click_40(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.spline_cv.insert_vertex.choose_insert_and_click_40",
    );
    set_flag(
        world,
        "seg.spline_cv.insert_vertex.choose_insert_and_click_40",
        true,
    );
}

#[when(
    "the user opens Insert Vertex again and inserts a vertex approximately 60 percent along the shallow spline"
)]
#[when("the user opens Insert Vertex and clicks (1540, 914)")]
fn open_insert_and_click_60(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.spline_cv.insert_vertex.open_insert_and_click_60",
    );
    set_flag(
        world,
        "seg.spline_cv.insert_vertex.open_insert_and_click_60",
        true,
    );
}

#[when(
    "the user starts Insert Vertex on the shallow spline and inserts a vertex approximately 30 percent from its left end"
)]
#[when("the user starts Insert Vertex and clicks (1430, 907)")]
fn start_insert_and_click_30(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.spline_cv.insert_vertex.start_insert_and_click_30",
    );
    set_flag(
        world,
        "seg.spline_cv.insert_vertex.start_insert_and_click_30",
        true,
    );
}

#[when(
    "the user inserts another vertex approximately 70 percent from the spline's left end without leaving the command"
)]
#[when("the user clicks (1570, 906) without leaving the command")]
fn insert_second_at_70(world: &mut BddWorld) {
    record_wire(world, "sketch.spline_cv.insert_vertex.insert_second_at_70");
    set_flag(
        world,
        "seg.spline_cv.insert_vertex.insert_second_at_70",
        true,
    );
}

#[when(
    "the user choose Insert Vertex and click the recorded left endpoint screen location (758, 371)"
)]
fn choose_insert_click_left_endpoint(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.spline_cv.insert_vertex.choose_insert_click_left_endpoint",
    );
    set_flag(
        world,
        "seg.spline_cv.insert_vertex.choose_insert_click_left_endpoint",
        true,
    );
}

#[when("the user clicks empty canvas at (-50, -50) mm, away from the curve")]
fn click_off_curve_empty(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.spline_cv.insert_vertex.click_off_curve_empty",
    );
    set_flag(
        world,
        "seg.spline_cv.insert_vertex.click_off_curve_empty",
        true,
    );
}

#[when("the user press Escape with the selection chooser visible")]
fn escape_with_chooser(world: &mut BddWorld) {
    record_wire(world, "sketch.spline_cv.insert_vertex.escape_with_chooser");
    set_flag(
        world,
        "seg.spline_cv.insert_vertex.escape_with_chooser",
        true,
    );
}

#[when("the user open the marking menu and click OK")]
fn open_insert_marking_menu_ok(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.spline_cv.insert_vertex.open_insert_marking_menu_ok",
    );
    set_flag(
        world,
        "seg.spline_cv.insert_vertex.open_insert_marking_menu_ok",
        true,
    );
}

#[when("the user right-clicks empty canvas")]
#[when("the user right-click empty canvas")]
fn right_click_empty_canvas_insert(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.spline_cv.insert_vertex.right_click_empty_canvas_insert",
    );
    set_flag(
        world,
        "seg.spline_cv.insert_vertex.right_click_empty_canvas_insert",
        true,
    );
}

#[when("the user clicks Cancel Esc")]
#[when("the user click Cancel Esc")]
fn click_cancel_esc(world: &mut BddWorld) {
    record_wire(world, "sketch.spline_cv.insert_vertex.click_cancel_esc");
    set_flag(world, "seg.spline_cv.insert_vertex.click_cancel_esc", true);
}

#[when("the user exits Insert Vertex")]
fn exit_insert_vertex(world: &mut BddWorld) {
    record_wire(world, "sketch.spline_cv.insert_vertex.exit_insert_vertex");
    set_flag(
        world,
        "seg.spline_cv.insert_vertex.exit_insert_vertex",
        true,
    );
}

#[when("the user presses Ctrl+Y again")]
fn press_ctrl_y_again(world: &mut BddWorld) {
    record_wire(world, "sketch.spline_cv.insert_vertex.press_ctrl_y_again");
    set_flag(
        world,
        "seg.spline_cv.insert_vertex.press_ctrl_y_again",
        true,
    );
}
