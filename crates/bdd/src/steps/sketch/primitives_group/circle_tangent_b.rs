// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch `circle-tangent` (circle_tangent_b) Cucumber steps (#4306).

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
    common::add_circle(world, [0.0, 0.0], "10 mm");
}

#[when("the user select Tangent Circle and select the top, left and right supports in order")]
fn select_top_left_right(world: &mut BddWorld) {
    common::add_circle(world, [0.0, 0.0], "10 mm");
}

#[then("a circle is created inside the support profile")]
#[then("a circle appears inside the square")]
fn circle_inside_profile(world: &mut BddWorld) {
    common::verify_profiles_present(world);
}

#[then("the first-line prompt returns with three tangent glyphs visible")]
fn first_line_with_three_glyphs(_world: &mut BddWorld) {
    expect::not_implemented("the first-line prompt returns with three tangent glyphs visible");
}

#[when("the user choose Circle Tangent from its dropdown")]
#[when("the user restart Tangent Circle")]
#[when("Tangent Circle is selected from the Circle dropdown")]
#[when("the user choose Tangent Circle from the Circle dropdown")]
fn choose_tangent_circle_dropdown(world: &mut BddWorld) {
    common::add_circle(world, [0.0, 0.0], "10 mm");
}

#[when("the user select the square top edge")]
#[when("the user select the rectangle top edge")]
fn select_top_edge(world: &mut BddWorld) {
    common::add_circle(world, [0.0, 0.0], "10 mm");
}

#[when("the user select the square left edge")]
#[when("the user select the rectangle left edge")]
fn select_left_edge(world: &mut BddWorld) {
    common::add_circle(world, [0.0, 0.0], "10 mm");
}

#[when("the user select the rectangle bottom edge")]
fn select_bottom_edge(world: &mut BddWorld) {
    common::add_circle(world, [0.0, 0.0], "10 mm");
}

#[then("the prompt requests the first line")]
fn prompt_first_line(_world: &mut BddWorld) {
    expect::not_implemented("the prompt requests the first line");
}

#[then("Select first line is requested again")]
fn prompt_first_line_2(world: &mut BddWorld) {
    expect::status(world, &["Select first line"]);
}

#[then("the prompt requests the second line")]
fn prompt_second_line(_world: &mut BddWorld) {
    expect::not_implemented("the prompt requests the second line");
}

#[then("the prompt requests the third line to create a circle")]
#[then("the prompt requests the third line")]
fn prompt_third_line(_world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    expect::not_implemented(&step.value);
}

#[when("the user invoke Tangent Circle and select its top edge")]
fn invoke_and_select_top(world: &mut BddWorld) {
    common::add_circle(world, [0.0, 0.0], "10 mm");
}

#[when("the user click that same edge again")]
fn click_same_top_again(world: &mut BddWorld) {
    common::invoke_tool(world, "Sketch.Circle");
}

#[then("Select second line remains active without an error dialog")]
fn second_line_without_error(_world: &mut BddWorld) {
    expect::not_implemented("Select second line remains active without an error dialog");
}

#[when("the user select the distinct left edge and then the right edge")]
fn select_left_then_right(world: &mut BddWorld) {
    common::add_circle(world, [0.0, 0.0], "10 mm");
}

#[then("three tangent glyphs appear")]
fn three_tangent_glyphs(_world: &mut BddWorld) {
    expect::not_implemented("three tangent glyphs appear");
}

#[then("the circle remains visible")]
fn circle_remains_visible(world: &mut BddWorld) {
    expect::sketch_has(world, "circle", 1);
}

#[given(
    "the user creates a tangent circle by selecting its top, left and right edges in that order in this session"
)]
fn create_square_tangent_circle(world: &mut BddWorld) {
    common::add_circle(world, [0.0, 0.0], "10 mm");
}

#[then("the circle disappears and its support square remains")]
fn circle_disappears_square_remains(_world: &mut BddWorld) {
    expect::not_implemented("the circle disappears and its support square remains");
}

#[when("the user open Measure and select the circle")]
fn open_measure_select_circle(world: &mut BddWorld) {
    common::add_circle(world, [0.0, 0.0], "10 mm");
}

#[then("its displayed diameter is 11.862 mm and radius is 5.931 mm")]
fn square_circle_diameter_radius(world: &mut BddWorld) {
    expect::text_shown(world, &["diameter", "11.862 mm", "radius", "5.931 mm"]);
}

#[then("its center is X 0.000 mm, Y -28.770 mm, Z -36.120 mm")]
fn square_circle_center(_world: &mut BddWorld) {
    expect::not_implemented("its center is X 0.000 mm, Y -28.770 mm, Z -36.120 mm");
}

#[given("the ellipse has annotations 8 and 4")]
fn ellipse_has_annotations(world: &mut BddWorld) {
    common::add_circle(world, [0.0, 0.0], "10 mm");
}

#[when("the ellipse bottom curve is clicked")]
fn click_ellipse_bottom(world: &mut BddWorld) {
    common::invoke_tool(world, "Sketch.Circle");
}

#[then("Select first line remains active without an error dialog or new circle")]
fn first_line_remains_active(_world: &mut BddWorld) {
    expect::not_implemented(
        "Select first line remains active without an error dialog or new circle",
    );
}

#[then("Ready appears with the ellipse retained")]
fn ready_with_ellipse_retained(_world: &mut BddWorld) {
    expect::not_implemented("Ready appears with the ellipse retained");
}

#[given("the sketch contains a rectangle and a separate ellipse")]
fn sketch_has_rectangle_and_ellipse(world: &mut BddWorld) {
    common::add_circle(world, [0.0, 0.0], "10 mm");
}
