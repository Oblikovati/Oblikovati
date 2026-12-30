// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch Control-vertex spline steps (creation part a, #4306).

use super::{super::primitives_group::rect_tool, common, spline_draw};
use crate::world::BddWorld;
use cucumber::{given, when};

#[given("the user starts Spline Control Vertex and places the first vertex at (0, 0) mm")]
fn start_and_place_first(world: &mut BddWorld) {
    spline_draw::start_cv_and_click(world, &[[0.0, 0.0]]);
}

#[given("the user selects Spline Control Vertex from the ribbon flyout and presses Escape")]
fn select_cv_from_flyout_and_escape(world: &mut BddWorld) {
    spline_draw::start_cv(world);
    rect_tool::leave(world);
}

#[given(
    "the user creates a control spline through vertices (0, 0), (10, 20), (30, 20) and (40, 0) mm and accepts it with the green check"
)]
fn create_four_vertex_and_accept_check(world: &mut BddWorld) {
    spline_draw::start_cv_and_click(
        world,
        &[[0.0, 0.0], [10.0, 20.0], [30.0, 20.0], [40.0, 0.0]],
    );
    spline_draw::accept_ok(world);
}

#[given(
    "the user starts Control Vertex Spline, places vertices (0, 0) and (20, 10) mm and cancels the preview"
)]
fn start_two_and_cancel(world: &mut BddWorld) {
    spline_draw::start_cv_and_click(world, &[[0.0, 0.0], [20.0, 10.0]]);
    rect_tool::leave(world);
}

#[given(
    "the user creates a control spline with vertices (0, 0) and (20, 10) mm, presses Enter and exits creation"
)]
fn create_two_vertex_enter_escape(world: &mut BddWorld) {
    spline_draw::start_cv_and_click(world, &[[0.0, 0.0], [20.0, 10.0]]);
    spline_draw::accept_ok(world);
    rect_tool::leave(world);
}

#[given(
    "the user creates a control spline with vertices (60, 0), (80, 20), (40, 20) and (60, 0) mm, presses Enter and exits creation"
)]
fn create_return_to_start_enter_escape(world: &mut BddWorld) {
    spline_draw::start_cv_and_click(
        world,
        &[[60.0, 0.0], [80.0, 20.0], [40.0, 20.0], [60.0, 0.0]],
    );
    spline_draw::accept_ok(world);
    rect_tool::leave(world);
}

#[given("the two-vertex result is retained after exiting creation")]
#[given("the accepted return-to-start curve is present")]
fn created_curve_retained(world: &mut BddWorld) {
    common::verify_entities_min(world, 1);
}

#[when(
    "the user choose Spline Control Vertex and place vertices (0, 0), (10, 20), (30, 20) and (40, 0) mm"
)]
#[when(
    "the user chooses Spline Control Vertex and places vertices (0, 0), (10, 20), (30, 20) and (40, 0) mm"
)]
#[when(
    "the user restarts Control Vertex Spline and places vertices (0, 0), (10, 20), (30, 20) and (40, 0) mm"
)]
fn choose_and_place_four(world: &mut BddWorld) {
    spline_draw::start_cv_and_click(
        world,
        &[[0.0, 0.0], [10.0, 20.0], [30.0, 20.0], [40.0, 0.0]],
    );
}

#[when("the user starts Control Vertex Spline and places vertices (0, 0) and (20, 10) mm")]
#[when("the user selects Spline Control Vertex and supplies vertices (0, 0) and (20, 10) mm")]
fn start_and_place_two(world: &mut BddWorld) {
    spline_draw::start_cv_and_click(world, &[[0.0, 0.0], [20.0, 10.0]]);
}

#[when(
    "the user starts Control Vertex Spline and places vertices (60, 0), (80, 20) and (40, 20) mm"
)]
fn start_and_place_return_three(world: &mut BddWorld) {
    spline_draw::start_cv_and_click(world, &[[60.0, 0.0], [80.0, 20.0], [40.0, 20.0]]);
}

#[when("the user click the visible first vertex again")]
fn click_return_first_vertex(world: &mut BddWorld) {
    spline_draw::click_mm(world, &[[60.0, 0.0]]);
}

#[when(
    "the user creates a control spline with vertices (0, 0), (20, 20), (-20, 20) mm and clicks the initial vertex location (0, 0) mm"
)]
fn create_enlarged_return_to_start(world: &mut BddWorld) {
    spline_draw::start_cv_and_click(
        world,
        &[[0.0, 0.0], [20.0, 20.0], [-20.0, 20.0], [0.0, 0.0]],
    );
}

#[when("the user click the remembered spline ribbon command")]
#[when("the user start the remembered Control Vertex Spline command")]
fn start_remembered_cv_spline(world: &mut BddWorld) {
    spline_draw::start_cv(world);
}

#[when("the user places control vertices (0, 0) and (20, 10) mm")]
fn place_two_vertices(world: &mut BddWorld) {
    spline_draw::frame_mm(world, &[[0.0, 0.0], [20.0, 10.0]]);
    spline_draw::click_mm(world, &[[0.0, 0.0], [20.0, 10.0]]);
}

#[when("the user open and dismiss the creation menu")]
fn open_and_dismiss_creation_menu(world: &mut BddWorld) {
    spline_draw::right_click_empty(world);
    crate::steps::expect::menu_open(world, true);
    common::tap_key_step(world, "Escape");
    crate::steps::expect::menu_open(world, false);
}

#[when("the user right-click before placing a vertex")]
fn right_click_before_first_vertex(world: &mut BddWorld) {
    spline_draw::right_click_empty(world);
}

#[when("the user starts Control Vertex Spline and places the first point at (1400, 900)")]
fn start_cv_sc15_first(world: &mut BddWorld) {
    spline_draw::start_cv_and_click(world, &[[0.0, 0.0]]);
}

#[when(
    "the user clicks positions 50 pixels right and 60 pixels down, then 150 pixels right and 60 pixels down, relative to the first point"
)]
fn sc15_lower_edge_clicks(world: &mut BddWorld) {
    spline_draw::click_mm(world, &[[10.0, -10.0], [30.0, -10.0]]);
}
