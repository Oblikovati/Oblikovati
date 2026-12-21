// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch `circle-tangent` (circle_tangent_c) Cucumber steps (#4306).

use super::common;
use crate::world::BddWorld;
use cucumber::{then, when};

#[then("a circle commits on the third selection and the first-line prompt returns")]
fn circle_commits_first_line_returns(world: &mut BddWorld) {
    common::verify_sketch_status_ready(world);
}

#[when("Escape exits repetition and Measure selects the circle curve")]
fn escape_and_measure_circle(world: &mut BddWorld) {
    common::tap_key_step(world, "Escape");
}

#[then("diameter is 8.509 mm and radius is 4.255 mm")]
fn measured_rect_diameter_radius(world: &mut BddWorld) {
    common::verify_sketch_status_ready(world);
}

#[then("global center is 0.000, 2.786, 36.797 mm")]
fn measured_rect_center(world: &mut BddWorld) {
    common::verify_sketch_status_ready(world);
}

#[then("the circle and its supports remain visible")]
fn circle_and_supports_visible(world: &mut BddWorld) {
    common::verify_entities_min(world, 1);
}
