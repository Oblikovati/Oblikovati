// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for 2D Sketch `shared-tool-lifecycle` (#4306).

use super::ops;
use crate::steps::expect;
use crate::steps::sketch::{
    assertions,
    pick::{self, Target},
    primitives_group::{line_draw, rect_tool},
};
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given(
    "a writable copy of `fixtures/cad/sketch-line/empty-xy.opd` is open with Sketch1 being edited and Ready"
)]
fn open_line_empty_xy(world: &mut BddWorld) {
    ops::open_fixture(world, "fixtures/cad/sketch-line/empty-xy.opd");
}

#[given(
    "a writable copy of `fixtures/cad/ellipse/empty-yz.opd` is open with Sketch1 being edited and Ready"
)]
fn open_ellipse_empty_yz(world: &mut BddWorld) {
    ops::open_fixture(world, "fixtures/cad/ellipse/empty-yz.opd");
}

#[given(
    "a writable copy of `fixtures/cad/arc-tangent/line-start.opd` is open with Sketch1 being edited and Ready"
)]
fn open_tangent_arc_line_start(world: &mut BddWorld) {
    ops::open_fixture(world, "fixtures/cad/arc-tangent/line-start.opd");
}

#[when("the user starts Line and clicks a start point and a distinct endpoint")]
fn start_and_place_line(world: &mut BddWorld) {
    line_draw::start_at_first(world);
    line_draw::click_end(world);
    line_draw::added(world, 1);
}

#[when("the user starts Two Point Rectangle and clicks two diagonally opposite corners")]
fn start_and_place_rectangle(world: &mut BddWorld) {
    rect_tool::start(world, rect_tool::TWO_POINT);
    pick::click(world, Target::At(rect_tool::FIRST));
    pick::click(world, Target::At(rect_tool::OBLIQUE));
}

#[when(
    "the user starts Center Point Circle and clicks a center and a distinct circumference point"
)]
fn start_and_place_circle(world: &mut BddWorld) {
    pick::look_at_area(world, [0.0; 2], rect_tool::EMPTY_VIEW);
    ops::open_ribbon_tool(world, "Sketch", "Circle");
    expect::status(world, &["Select center of circle"]);
    pick::click(world, Target::At([0.0, 0.0]));
    expect::status(world, &["Select point on circle"]);
    pick::click(world, Target::At([0.5, 0.0]));
    expect::status(world, &["Select center of circle"]);
}

#[when("the user starts Ellipse and chooses a center, first-axis point and point on the ellipse")]
fn start_and_place_ellipse(world: &mut BddWorld) {
    pick::look_at_area(world, [0.0; 2], rect_tool::EMPTY_VIEW);
    rect_tool::choose_beside(world, "Circle", "Ellipse");
    expect::status(world, &["Select center of ellipse"]);
    pick::click(world, Target::At([0.0, 0.0]));
    expect::status(world, &["Select first axis point"]);
    pick::click(world, Target::At([0.6, 0.0]));
    expect::status(world, &["Select point on ellipse"]);
    pick::click(world, Target::At([0.0, 0.3]));
    expect::status(world, &["Select center of ellipse"]);
}

#[when(
    "the user starts Three Point Arc and chooses a start, end and noncollinear point on the arc"
)]
fn start_and_place_three_point_arc(world: &mut BddWorld) {
    pick::look_at_area(world, [0.0; 2], rect_tool::EMPTY_VIEW);
    rect_tool::choose_beside(world, "Center Arc", "Three Point Arc");
    expect::status(world, &["Select start of arc"]);
    pick::click(world, Target::At([-0.5, 0.0]));
    expect::status(world, &["Select end of arc"]);
    pick::click(world, Target::At([0.5, 0.0]));
    expect::status(world, &["Select point on arc"]);
    pick::click(world, Target::At([0.0, 0.4]));
    expect::status(world, &["Select start of arc"]);
}

#[when("the user starts Center Point Arc and chooses a center, start point and end direction")]
fn start_and_place_center_point_arc(world: &mut BddWorld) {
    pick::look_at_area(world, [0.0; 2], rect_tool::EMPTY_VIEW);
    ops::open_ribbon_tool(world, "Sketch", "Center Arc");
    expect::status(world, &["Select center"]);
    pick::click(world, Target::At([0.0, 0.0]));
    expect::status(world, &["Select start point"]);
    pick::click(world, Target::At([0.5, 0.0]));
    expect::status(world, &["Select end point"]);
    pick::click(world, Target::At([0.0, 0.5]));
    expect::status(world, &["Select center"]);
}

#[then("the accepted straight segment is visible")]
fn accepted_segment_is_visible(world: &mut BddWorld) {
    assertions::assert_sketch_entities(world, 1);
}

#[then("the accepted rectangle is visible")]
fn accepted_rectangle_is_visible(world: &mut BddWorld) {
    assertions::assert_sketch_entities(world, 1);
}

#[then("the accepted rectangle remains visible")]
fn accepted_rectangle_remains_visible(world: &mut BddWorld) {
    assertions::assert_sketch_entities(world, 1);
}

#[then("the accepted circle is visible")]
fn accepted_circle_is_visible(world: &mut BddWorld) {
    expect::sketch_has(world, "circle", 1);
}

#[then("the accepted circle remains visible")]
fn accepted_circle_remains_visible(world: &mut BddWorld) {
    expect::sketch_has(world, "circle", 1);
}

#[then("the accepted ellipse is visible")]
fn accepted_ellipse_is_visible(world: &mut BddWorld) {
    expect::sketch_has(world, "ellipse", 1);
}

#[then("the accepted ellipse remains visible")]
fn accepted_ellipse_remains_visible(world: &mut BddWorld) {
    expect::sketch_has(world, "ellipse", 1);
}

#[then("the accepted arc is visible")]
fn accepted_arc_is_visible(world: &mut BddWorld) {
    expect::sketch_has(world, "arc", 1);
}

#[then("the accepted arc remains visible")]
fn accepted_arc_remains_visible(world: &mut BddWorld) {
    expect::sketch_has(world, "arc", 1);
}
