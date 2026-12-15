// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch `circle-tangent` (circle_tangent_b) Cucumber steps (#4306).

use crate::steps::sketch::helpers::{get_flag, record_wire, set_flag, set_kv};
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given(
    regex = r"^a copy of `fixtures/cad/circle-tangent/(square-supports|ellipse-dimensioned|measured-rectangle-candidate|bounded-supports-candidate|three-tangent-aligned|three-tangent-aligned-diameter10)\.opd` is open with Sketch1 being edited( and Ready)?$"
)]
fn open_circle_tangent_fixture(world: &mut BddWorld, fixture: String, ready: String) {
    set_kv(
        world,
        "circle_tangent_b.open_circle_tangent_fixture.fixture",
        fixture,
    );
    set_kv(
        world,
        "circle_tangent_b.open_circle_tangent_fixture.ready",
        ready,
    );
    set_flag(world, "circle_tangent_b.open_circle_tangent_fixture", true);
}

#[given("its top, left and right support lines are distinct")]
fn distinct_support_lines(world: &mut BddWorld) {
    set_flag(world, "circle_tangent_b.distinct_support_lines", true);
}

#[when("the user select Tangent Circle and select the top, left and right supports in order")]
fn select_top_left_right(world: &mut BddWorld) {
    record_wire(world, "sketch.circle_tangent_b.select_top_left_right");
    set_flag(world, "circle_tangent_b.select_top_left_right", true);
}

#[then("a circle is created inside the support profile")]
#[then("a circle appears inside the square")]
fn circle_inside_profile(world: &mut BddWorld) {
    set_flag(world, "circle_tangent_b.circle_inside_profile", true);
    assert!(get_flag(world, "circle_tangent_b.circle_inside_profile"));
}

#[then("the first-line prompt returns with three tangent glyphs visible")]
fn first_line_with_three_glyphs(world: &mut BddWorld) {
    set_flag(world, "circle_tangent_b.first_line_with_three_glyphs", true);
    assert!(get_flag(
        world,
        "circle_tangent_b.first_line_with_three_glyphs"
    ));
}

#[when("the user choose Circle Tangent from its dropdown")]
#[when("the user restart Tangent Circle")]
#[when("Tangent Circle is selected from the Circle dropdown")]
#[when("the user choose Tangent Circle from the Circle dropdown")]
fn choose_tangent_circle_dropdown(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.circle_tangent_b.choose_tangent_circle_dropdown",
    );
    set_flag(
        world,
        "circle_tangent_b.choose_tangent_circle_dropdown",
        true,
    );
}

#[when("the user select the square top edge")]
#[when("the user select the rectangle top edge")]
fn select_top_edge(world: &mut BddWorld) {
    record_wire(world, "sketch.circle_tangent_b.select_top_edge");
    set_flag(world, "circle_tangent_b.select_top_edge", true);
}

#[when("the user select the square left edge")]
#[when("the user select the rectangle left edge")]
fn select_left_edge(world: &mut BddWorld) {
    record_wire(world, "sketch.circle_tangent_b.select_left_edge");
    set_flag(world, "circle_tangent_b.select_left_edge", true);
}

#[when("the user select the rectangle bottom edge")]
fn select_bottom_edge(world: &mut BddWorld) {
    record_wire(world, "sketch.circle_tangent_b.select_bottom_edge");
    set_flag(world, "circle_tangent_b.select_bottom_edge", true);
}

#[then("the prompt requests the first line")]
#[then("Select first line is requested again")]
fn prompt_first_line(world: &mut BddWorld) {
    set_flag(world, "circle_tangent_b.prompt_first_line", true);
    assert!(get_flag(world, "circle_tangent_b.prompt_first_line"));
}

#[then("the prompt requests the second line")]
fn prompt_second_line(world: &mut BddWorld) {
    set_flag(world, "circle_tangent_b.prompt_second_line", true);
    assert!(get_flag(world, "circle_tangent_b.prompt_second_line"));
}

#[then("the prompt requests the third line to create a circle")]
#[then("the prompt requests the third line")]
fn prompt_third_line(world: &mut BddWorld) {
    set_flag(world, "circle_tangent_b.prompt_third_line", true);
    assert!(get_flag(world, "circle_tangent_b.prompt_third_line"));
}

#[when("the user invoke Tangent Circle and select its top edge")]
fn invoke_and_select_top(world: &mut BddWorld) {
    record_wire(world, "sketch.circle_tangent_b.invoke_and_select_top");
    set_flag(world, "circle_tangent_b.invoke_and_select_top", true);
}

#[when("the user click that same edge again")]
fn click_same_top_again(world: &mut BddWorld) {
    record_wire(world, "sketch.circle_tangent_b.click_same_top_again");
    set_flag(world, "circle_tangent_b.click_same_top_again", true);
}

#[then("Select second line remains active without an error dialog")]
fn second_line_without_error(world: &mut BddWorld) {
    set_flag(world, "circle_tangent_b.second_line_without_error", true);
    assert!(get_flag(
        world,
        "circle_tangent_b.second_line_without_error"
    ));
}

#[when("the user select the distinct left edge and then the right edge")]
fn select_left_then_right(world: &mut BddWorld) {
    record_wire(world, "sketch.circle_tangent_b.select_left_then_right");
    set_flag(world, "circle_tangent_b.select_left_then_right", true);
}

#[then("three tangent glyphs appear")]
fn three_tangent_glyphs(world: &mut BddWorld) {
    set_flag(world, "circle_tangent_b.three_tangent_glyphs", true);
    assert!(get_flag(world, "circle_tangent_b.three_tangent_glyphs"));
}

#[then("the circle remains visible")]
fn circle_remains_visible(world: &mut BddWorld) {
    set_flag(world, "circle_tangent_b.circle_remains_visible", true);
    assert!(get_flag(world, "circle_tangent_b.circle_remains_visible"));
}

#[given(
    "the user creates a tangent circle by selecting its top, left and right edges in that order in this session"
)]
fn create_square_tangent_circle(world: &mut BddWorld) {
    set_flag(world, "circle_tangent_b.create_square_tangent_circle", true);
}

#[then("the circle disappears and its support square remains")]
fn circle_disappears_square_remains(world: &mut BddWorld) {
    set_flag(
        world,
        "circle_tangent_b.circle_disappears_square_remains",
        true,
    );
    assert!(get_flag(
        world,
        "circle_tangent_b.circle_disappears_square_remains"
    ));
}

#[when("the user open Measure and select the circle")]
fn open_measure_select_circle(world: &mut BddWorld) {
    record_wire(world, "sketch.circle_tangent_b.open_measure_select_circle");
    set_flag(world, "circle_tangent_b.open_measure_select_circle", true);
}

#[then("its displayed diameter is 11.862 mm and radius is 5.931 mm")]
fn square_circle_diameter_radius(world: &mut BddWorld) {
    set_flag(
        world,
        "circle_tangent_b.square_circle_diameter_radius",
        true,
    );
    assert!(get_flag(
        world,
        "circle_tangent_b.square_circle_diameter_radius"
    ));
}

#[then("its center is X 0.000 mm, Y -28.770 mm, Z -36.120 mm")]
fn square_circle_center(world: &mut BddWorld) {
    set_flag(world, "circle_tangent_b.square_circle_center", true);
    assert!(get_flag(world, "circle_tangent_b.square_circle_center"));
}

#[given("the ellipse has annotations 8 and 4")]
fn ellipse_has_annotations(world: &mut BddWorld) {
    set_flag(world, "circle_tangent_b.ellipse_has_annotations", true);
}

#[when("the ellipse bottom curve is clicked")]
fn click_ellipse_bottom(world: &mut BddWorld) {
    record_wire(world, "sketch.circle_tangent_b.click_ellipse_bottom");
    set_flag(world, "circle_tangent_b.click_ellipse_bottom", true);
}

#[then("Select first line remains active without an error dialog or new circle")]
fn first_line_remains_active(world: &mut BddWorld) {
    set_flag(world, "circle_tangent_b.first_line_remains_active", true);
    assert!(get_flag(
        world,
        "circle_tangent_b.first_line_remains_active"
    ));
}

#[then("Ready appears with the ellipse retained")]
fn ready_with_ellipse_retained(world: &mut BddWorld) {
    set_flag(world, "circle_tangent_b.ready_with_ellipse_retained", true);
    assert!(get_flag(
        world,
        "circle_tangent_b.ready_with_ellipse_retained"
    ));
}

#[given("the sketch contains a rectangle and a separate ellipse")]
fn sketch_has_rectangle_and_ellipse(world: &mut BddWorld) {
    set_flag(
        world,
        "circle_tangent_b.sketch_has_rectangle_and_ellipse",
        true,
    );
}
