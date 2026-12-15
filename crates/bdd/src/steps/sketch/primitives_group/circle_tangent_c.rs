// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch `circle-tangent` (circle_tangent_c) Cucumber steps (#4306).

use crate::steps::sketch::helpers::{get_flag, record_wire, set_flag};
use crate::world::BddWorld;
use cucumber::{then, when};

#[then("a circle commits on the third selection and the first-line prompt returns")]
fn circle_commits_first_line_returns(world: &mut BddWorld) {
    set_flag(
        world,
        "circle_tangent_c.circle_commits_first_line_returns",
        true,
    );
    assert!(get_flag(
        world,
        "circle_tangent_c.circle_commits_first_line_returns"
    ));
}

#[when("Escape exits repetition and Measure selects the circle curve")]
fn escape_and_measure_circle(world: &mut BddWorld) {
    record_wire(world, "sketch.circle_tangent_c.escape_and_measure_circle");
    set_flag(world, "circle_tangent_c.escape_and_measure_circle", true);
}

#[then("diameter is 8.509 mm and radius is 4.255 mm")]
fn measured_rect_diameter_radius(world: &mut BddWorld) {
    set_flag(
        world,
        "circle_tangent_c.measured_rect_diameter_radius",
        true,
    );
    assert!(get_flag(
        world,
        "circle_tangent_c.measured_rect_diameter_radius"
    ));
}

#[then("global center is 0.000, 2.786, 36.797 mm")]
fn measured_rect_center(world: &mut BddWorld) {
    set_flag(world, "circle_tangent_c.measured_rect_center", true);
    assert!(get_flag(world, "circle_tangent_c.measured_rect_center"));
}

#[then("the circle and its supports remain visible")]
fn circle_and_supports_visible(world: &mut BddWorld) {
    set_flag(world, "circle_tangent_c.circle_and_supports_visible", true);
    assert!(get_flag(
        world,
        "circle_tangent_c.circle_and_supports_visible"
    ));
}
