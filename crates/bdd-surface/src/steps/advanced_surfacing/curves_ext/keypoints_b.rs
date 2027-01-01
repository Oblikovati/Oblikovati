// SPDX-License-Identifier: GPL-2.0-only
//! The keypoint rectangle from the live tool (#4304, #4405).

use super::keypoint_chains::{assert_closed_chain, type_places};
use crate::{
    steps::advanced_surfacing::{
        shared::submit_line,
        tool_picks::{accept, begin},
    },
    world::BddWorld,
};
use cucumber::{given, then, when};

const TOOL: &str = "Surface.KeypointRectangle";

/// The corners in cm of a rectangle from the origin.
fn corners([width, height]: [f64; 2]) -> [[f64; 3]; 4] {
    [
        [0.0; 3],
        [width, 0.0, 0.0],
        [width, height, 0.0],
        [0.0, height, 0.0],
    ]
}

#[given("I placed the first corner at the origin")]
fn given_first_corner(world: &mut BddWorld) {
    begin(world, TOOL);
    type_places(world, &[[0, 0]]);
}

#[when("I place opposite corners at 0 0 0 and 40 20 0")]
fn when_opposite_corners(world: &mut BddWorld) {
    begin(world, TOOL);
    type_places(world, &[[0, 0], [40, 20]]);
    accept(world);
}

#[when(regex = r#"^I type "(\d+ \d+)"$"#)]
fn when_type_width_height(world: &mut BddWorld, typed: String) {
    submit_line(world, &typed);
    accept(world);
}

#[then("a closed degree 1 rectangle 40 mm by 20 mm is created")]
fn then_rect_40x20_created(world: &mut BddWorld) {
    assert_closed_chain(world, &corners([4.0, 2.0]));
}

#[then("a 30 by 20 mm rectangle is created")]
fn then_rect_30x20_created(world: &mut BddWorld) {
    assert_closed_chain(world, &corners([3.0, 2.0]));
}
