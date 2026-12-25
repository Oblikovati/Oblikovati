// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch `circle-tangent` (circle_tangent_b) Cucumber steps (#4306).

use super::super::dimensions_group::annotation;
use super::super::dimensions_group::round_tool;
use super::super::measure_tool;
use super::super::pick::Side;
use super::super::pick::Target;
use super::circle_tangent_draw;
use super::common;
use crate::steps::expect;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given(
    regex = r"^a copy of `fixtures/cad/circle-tangent/(square-supports|ellipse-dimensioned|measured-rectangle-candidate|bounded-supports-candidate|three-tangent-aligned|three-tangent-aligned-diameter10)\.opd` is open with Sketch1 being edited( and Ready)?$"
)]
fn open_circle_tangent_fixture(world: &mut BddWorld, fixture: String, ready: String) {
    common::open_sketch_fixture(world, &format!("fixtures/cad/circle-tangent/{fixture}.opd"));
    if !ready.is_empty() {
        common::verify_sketch_status_ready(world);
    }
}

#[given("its top, left and right support lines are distinct")]
fn distinct_support_lines(world: &mut BddWorld) {
    circle_tangent_draw::has_four_supports(world);
}

#[when("the user select Tangent Circle and select the top, left and right supports in order")]
fn select_top_left_right(world: &mut BddWorld) {
    circle_tangent_draw::start(world);
    circle_tangent_draw::select(world, &[Side::Top, Side::Left, Side::Right]);
}

#[then("a circle is created inside the support profile")]
#[then("a circle appears inside the square")]
fn circle_inside_profile(world: &mut BddWorld) {
    circle_tangent_draw::added(world, 1);
    circle_tangent_draw::touches_three_sides(world);
}

#[then("the first-line prompt returns with three tangent glyphs visible")]
fn first_line_with_three_glyphs(world: &mut BddWorld) {
    circle_tangent_draw::asks_for(world, 0);
    circle_tangent_draw::glyphs_shown(world, 3);
}

#[when("the user choose Circle Tangent from its dropdown")]
#[when("the user restart Tangent Circle")]
#[when("Tangent Circle is selected from the Circle dropdown")]
#[when("the user choose Tangent Circle from the Circle dropdown")]
fn choose_tangent_circle_dropdown(world: &mut BddWorld) {
    circle_tangent_draw::start(world);
}

#[when("the user select the square top edge")]
#[when("the user select the rectangle top edge")]
fn select_top_edge(world: &mut BddWorld) {
    circle_tangent_draw::select(world, &[Side::Top]);
}

#[when("the user select the square left edge")]
#[when("the user select the rectangle left edge")]
fn select_left_edge(world: &mut BddWorld) {
    circle_tangent_draw::select(world, &[Side::Left]);
}

#[when("the user select the rectangle bottom edge")]
fn select_bottom_edge(world: &mut BddWorld) {
    circle_tangent_draw::select(world, &[Side::Bottom]);
}

#[then("the prompt requests the first line")]
fn prompt_first_line(world: &mut BddWorld) {
    circle_tangent_draw::asks_for(world, 0);
}

#[then("Select first line is requested again")]
fn prompt_first_line_2(world: &mut BddWorld) {
    circle_tangent_draw::asks_for(world, 0);
}

#[then("the prompt requests the second line")]
fn prompt_second_line(world: &mut BddWorld) {
    circle_tangent_draw::asks_for(world, 1);
}

#[then("the prompt requests the third line to create a circle")]
#[then("the prompt requests the third line")]
fn prompt_third_line(world: &mut BddWorld) {
    circle_tangent_draw::asks_for(world, 2);
}

#[when("the user invoke Tangent Circle and select its top edge")]
fn invoke_and_select_top(world: &mut BddWorld) {
    circle_tangent_draw::start(world);
    circle_tangent_draw::select(world, &[Side::Top]);
}

#[when("the user click that same edge again")]
fn click_same_top_again(world: &mut BddWorld) {
    circle_tangent_draw::select(world, &[Side::Top]);
}

#[then("Select second line remains active without an error dialog")]
fn second_line_without_error(world: &mut BddWorld) {
    circle_tangent_draw::asks_for(world, 1);
}

#[when("the user select the distinct left edge and then the right edge")]
fn select_left_then_right(world: &mut BddWorld) {
    circle_tangent_draw::select(world, &[Side::Left, Side::Right]);
}

#[then("three tangent glyphs appear")]
fn three_tangent_glyphs(world: &mut BddWorld) {
    circle_tangent_draw::glyphs_shown(world, 3);
}

#[then("the circle remains visible")]
fn circle_remains_visible(world: &mut BddWorld) {
    expect::sketch_has(world, "circle", 1);
}

#[given(
    "the user creates a tangent circle by selecting its top, left and right edges in that order in this session"
)]
fn create_square_tangent_circle(world: &mut BddWorld) {
    circle_tangent_draw::start(world);
    circle_tangent_draw::select(world, &[Side::Top, Side::Left, Side::Right]);
    circle_tangent_draw::added(world, 1);
    round_tool::leave(world);
}

#[then("the circle disappears and its support square remains")]
fn circle_disappears_square_remains(world: &mut BddWorld) {
    circle_tangent_draw::only_supports_remain(world);
}

#[when("the user open Measure and select the circle")]
fn open_measure_select_circle(world: &mut BddWorld) {
    round_tool::measure(world, Target::CirclePerimeter);
}

#[then("its displayed diameter is 11.862 mm and radius is 5.931 mm")]
fn square_circle_diameter_radius(world: &mut BddWorld) {
    measure_tool::reports(world, &["Diameter 11.862 mm", "Radius 5.931 mm"]);
}

#[then("its center is X 0.000 mm, Y -28.770 mm, Z -36.120 mm")]
fn square_circle_center(world: &mut BddWorld) {
    measure_tool::reports(world, &["Center Point (0.000, -28.770, -36.120) mm"]);
}

#[given("the ellipse has annotations 8 and 4")]
fn ellipse_has_annotations(world: &mut BddWorld) {
    annotation::shown(world, &["8", "4"]);
}

#[when("the ellipse bottom curve is clicked")]
fn click_ellipse_bottom(world: &mut BddWorld) {
    circle_tangent_draw::click_ellipse_bottom(world);
}

#[then("Select first line remains active without an error dialog or new circle")]
fn first_line_remains_active(world: &mut BddWorld) {
    circle_tangent_draw::asks_for(world, 0);
    circle_tangent_draw::added(world, 0);
}

#[then("Ready appears with the ellipse retained")]
fn ready_with_ellipse_retained(world: &mut BddWorld) {
    expect::status(world, &["Ready"]);
    expect::sketch_has(world, "ellipse", 1);
}

#[given("the sketch contains a rectangle and a separate ellipse")]
fn sketch_has_rectangle_and_ellipse(world: &mut BddWorld) {
    expect::sketch_has(world, "line", 4);
    expect::sketch_has(world, "ellipse", 1);
}
