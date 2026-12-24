// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch `circle-tangent` (circle_tangent_c) Cucumber steps (#4306).

use super::common;
use crate::steps::expect;
use crate::world::BddWorld;
use cucumber::{then, when};

#[then("a circle commits on the third selection and the first-line prompt returns")]
fn circle_commits_first_line_returns(_world: &mut BddWorld) {
    expect::not_implemented(
        "a circle commits on the third selection and the first-line prompt returns",
    );
}

#[when("Escape exits repetition and Measure selects the circle curve")]
fn escape_and_measure_circle(world: &mut BddWorld) {
    common::tap_key_step(world, "Escape");
}

#[then("diameter is 8.509 mm and radius is 4.255 mm")]
fn measured_rect_diameter_radius(world: &mut BddWorld) {
    expect::text_shown(world, &["diameter", "8.509 mm", "radius", "4.255 mm"]);
}

#[then("global center is 0.000, 2.786, 36.797 mm")]
fn measured_rect_center(world: &mut BddWorld) {
    expect::text_shown(world, &["0.000", "2.786", "36.797"]);
}

#[then("the circle and its supports remain visible")]
fn circle_and_supports_visible(_world: &mut BddWorld) {
    expect::not_implemented("the circle and its supports remain visible");
}
