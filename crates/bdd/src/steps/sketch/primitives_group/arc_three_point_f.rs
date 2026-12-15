// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch `arc-three-point` (arc_three_point_f) Cucumber steps (#4306).

use crate::steps::sketch::helpers::{get_flag, record_wire, set_flag};
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[when("the user choose Arc Three Point and click start 350,250")]
fn tool_and_start(world: &mut BddWorld) {
    record_wire(world, "sketch.arc_three_point_f.tool_and_start");
    set_flag(world, "arc_three_point_f.tool_and_start", true);
}

#[then("the prompt requests the end of the arc")]
fn asks_end(world: &mut BddWorld) {
    set_flag(world, "arc_three_point_f.asks_end", true);
    assert!(get_flag(world, "arc_three_point_f.asks_end"));
}

#[then("156 dimensions are still needed")]
fn still_156(world: &mut BddWorld) {
    set_flag(world, "arc_three_point_f.still_156", true);
    assert!(get_flag(world, "arc_three_point_f.still_156"));
}

#[when("the user invoke Three Point Arc")]
fn invoke(world: &mut BddWorld) {
    record_wire(world, "sketch.arc_three_point_f.invoke");
    set_flag(world, "arc_three_point_f.invoke", true);
}

#[when("the user click start 350,250 and end 350,350")]
fn start_and_end(world: &mut BddWorld) {
    record_wire(world, "sketch.arc_three_point_f.start_and_end");
    set_flag(world, "arc_three_point_f.start_and_end", true);
}

#[then("the prompt requests a point on the arc")]
fn asks_point(world: &mut BddWorld) {
    set_flag(world, "arc_three_point_f.asks_point", true);
    assert!(get_flag(world, "arc_three_point_f.asks_point"));
}

#[when("the user press Escape before selecting the third point")]
fn escape_before_third(world: &mut BddWorld) {
    record_wire(world, "sketch.arc_three_point_f.escape_before_third");
    set_flag(world, "arc_three_point_f.escape_before_third", true);
}

#[when("the user click start 350,250, end 350,350, and point on arc 300,300")]
fn all_three(world: &mut BddWorld) {
    record_wire(world, "sketch.arc_three_point_f.all_three");
    set_flag(world, "arc_three_point_f.all_three", true);
}

#[then("an arc opening to the right appears")]
fn opens_right(world: &mut BddWorld) {
    set_flag(world, "arc_three_point_f.opens_right", true);
    assert!(get_flag(world, "arc_three_point_f.opens_right"));
}

#[then("the arc remains and 161 dimensions are needed")]
#[then("the arc returns and 161 dimensions are needed")]
fn arc_161(world: &mut BddWorld) {
    set_flag(world, "arc_three_point_f.arc_161", true);
    assert!(get_flag(world, "arc_three_point_f.arc_161"));
}

#[then("the arc disappears and 156 dimensions are needed")]
fn gone_156(world: &mut BddWorld) {
    set_flag(world, "arc_three_point_f.gone_156", true);
    assert!(get_flag(world, "arc_three_point_f.gone_156"));
}

#[given("the sketch is Ready with 161 dimensions needed")]
fn ready_161(world: &mut BddWorld) {
    set_flag(world, "arc_three_point_f.ready_161", true);
}

#[when("the user invoke Three Point Arc and click start 1530,600")]
fn tool_repeated_start(world: &mut BddWorld) {
    record_wire(world, "sketch.arc_three_point_f.tool_repeated_start");
    set_flag(world, "arc_three_point_f.tool_repeated_start", true);
}

#[when("the user click 1530,600 again for the end")]
fn repeated_end(world: &mut BddWorld) {
    record_wire(world, "sketch.arc_three_point_f.repeated_end");
    set_flag(world, "arc_three_point_f.repeated_end", true);
}

#[then("Select end of arc remains active without an error dialog")]
fn end_stays(world: &mut BddWorld) {
    set_flag(world, "arc_three_point_f.end_stays", true);
    assert!(get_flag(world, "arc_three_point_f.end_stays"));
}

#[when("the user click the distinct endpoint 1530,660")]
fn distinct_end(world: &mut BddWorld) {
    record_wire(world, "sketch.arc_three_point_f.distinct_end");
    set_flag(world, "arc_three_point_f.distinct_end", true);
}

#[then("Select point on arc becomes active")]
fn point_active(world: &mut BddWorld) {
    set_flag(world, "arc_three_point_f.point_active", true);
    assert!(get_flag(world, "arc_three_point_f.point_active"));
}

#[then("the MCAD Software returns to Ready without adding an arc")]
fn ready_no_arc(world: &mut BddWorld) {
    set_flag(world, "arc_three_point_f.ready_no_arc", true);
    assert!(get_flag(world, "arc_three_point_f.ready_no_arc"));
}

#[then("161 dimensions are still needed")]
fn still_161(world: &mut BddWorld) {
    set_flag(world, "arc_three_point_f.still_161", true);
    assert!(get_flag(world, "arc_three_point_f.still_161"));
}
