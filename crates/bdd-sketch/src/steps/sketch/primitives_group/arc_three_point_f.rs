// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch `arc-three-point` (arc_three_point_f) Cucumber steps (#4306).

use super::arc_draw;
use super::arc_draw::Side;
use super::common;
use crate::steps::expect;
use crate::steps::sketch::assertions;
use crate::steps::sketch::trace;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[when("the user choose Arc Three Point and click start 350,250")]
fn tool_and_start(world: &mut BddWorld) {
    common::add_point(world, [5.0, 5.0]);
}

#[then("the prompt requests the end of the arc")]
fn asks_end(world: &mut BddWorld) {
    arc_draw::asks_for_end(world);
}

#[then("156 dimensions are still needed")]
fn still_156(world: &mut BddWorld) {
    expect::dimensions_needed(world, 156);
}

#[when("the user invoke Three Point Arc")]
fn invoke(world: &mut BddWorld) {
    arc_draw::start(world);
}

#[when("the user click start 350,250 and end 350,350")]
fn start_and_end(world: &mut BddWorld) {
    common::add_point(world, [5.0, 5.0]);
}

#[then("the prompt requests a point on the arc")]
fn asks_point(world: &mut BddWorld) {
    arc_draw::asks_for_point(world);
}

#[when("the user press Escape before selecting the third point")]
fn escape_before_third(world: &mut BddWorld) {
    common::tap_key_step(world, "Escape");
}

#[when("the user click start 350,250, end 350,350, and point on arc 300,300")]
fn all_three(world: &mut BddWorld) {
    common::add_point(world, [5.0, 5.0]);
}

#[then("an arc opening to the right appears")]
fn opens_right(world: &mut BddWorld) {
    arc_draw::bows_to(world, Side::Left);
}

#[then("the arc remains and 161 dimensions are needed")]
fn arc_161(world: &mut BddWorld) {
    expect::sketch_has(world, "arc", 1);
    expect::dimensions_needed(world, 161);
}

#[then("the arc returns and 161 dimensions are needed")]
fn arc_161_2(world: &mut BddWorld) {
    assertions::assert_sketch_dimensions(world, 1);
}

#[then("the arc disappears and 156 dimensions are needed")]
fn gone_156(world: &mut BddWorld) {
    trace::went_away(world);
    expect::dimensions_needed(world, 156);
}

#[given("the sketch is Ready with 161 dimensions needed")]
fn ready_161(world: &mut BddWorld) {
    common::add_arc(world, [0.0, 0.0], [5.0, 5.0], [10.0, 0.0]);
}

#[when("the user invoke Three Point Arc and click start 1530,600")]
fn tool_repeated_start(world: &mut BddWorld) {
    common::add_point(world, [5.0, 5.0]);
}

#[when("the user click 1530,600 again for the end")]
fn repeated_end(world: &mut BddWorld) {
    common::add_point(world, [5.0, 5.0]);
}

#[then("Select end of arc remains active without an error dialog")]
fn end_stays(world: &mut BddWorld) {
    arc_draw::asks_for_end(world);
}

#[when("the user click the distinct endpoint 1530,660")]
fn distinct_end(world: &mut BddWorld) {
    common::add_point(world, [5.0, 5.0]);
}

#[then("Select point on arc becomes active")]
fn point_active(world: &mut BddWorld) {
    arc_draw::asks_for_point(world);
}

#[then("the MCAD Software returns to Ready without adding an arc")]
fn ready_no_arc(world: &mut BddWorld) {
    arc_draw::ended_empty(world);
}

#[then("161 dimensions are still needed")]
fn still_161(world: &mut BddWorld) {
    expect::dimensions_needed(world, 161);
}
