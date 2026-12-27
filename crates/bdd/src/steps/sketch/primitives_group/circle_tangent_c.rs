// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch `circle-tangent` (circle_tangent_c) Cucumber steps (#4306).

use super::super::dimensions_group::round_tool;
use super::super::measure_tool;
use super::super::pick::Target;
use super::circle_tangent_draw;
use crate::world::BddWorld;
use cucumber::{then, when};

#[then("a circle commits on the third selection and the first-line prompt returns")]
fn circle_commits_first_line_returns(world: &mut BddWorld) {
    circle_tangent_draw::added(world, 1);
    circle_tangent_draw::asks_for(world, 0);
}

#[when("Escape exits repetition and Measure selects the circle curve")]
fn escape_and_measure_circle(world: &mut BddWorld) {
    round_tool::measure(world, Target::CirclePerimeter);
}

#[then("diameter is 8.509 mm and radius is 4.255 mm")]
fn measured_rect_diameter_radius(world: &mut BddWorld) {
    measure_tool::reports(world, &["Diameter 8.509 mm", "Radius 4.255 mm"]);
}

#[then("global center is 0.000, 2.786, 36.797 mm")]
fn measured_rect_center(world: &mut BddWorld) {
    measure_tool::reports(world, &["Center Point (0.000, 2.786, 36.797) mm"]);
}

#[then("the circle and its supports remain visible")]
fn circle_and_supports_visible(world: &mut BddWorld) {
    circle_tangent_draw::added(world, 1);
    circle_tangent_draw::touches_three_sides(world);
}
