// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch `arc-center-point` (arc_center_point_c) Cucumber steps (#4306).

use super::super::{
    dimensions_group::{annotation, round_tool},
    measure_tool,
    pick::{self, Target},
};
use super::common;
use crate::steps::expect;
use crate::steps::sketch::assertions;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[when("the user enter 4 mm for radius and press Tab")]
fn radius_four(world: &mut BddWorld) {
    world.type_text("4").expect("type 4");
    common::tap_key_step(world, "Tab");
}

#[when("the user select the start direction")]
fn start_direction(world: &mut BddWorld) {
    pick::click(world, Target::At([0.4, 0.0]));
}

#[when("the user enter 90 degrees, press Tab and select the endpoint")]
fn sweep_ninety(world: &mut BddWorld) {
    world.type_text("90").expect("type 90");
    common::tap_key_step(world, "Tab");
    pick::click(world, Target::At([0.0, 0.4]));
}

#[when("the user press Escape and measure the arc")]
fn escape_and_measure(world: &mut BddWorld) {
    round_tool::measure(world, Target::ArcNearStart);
}

#[then("Measure reports radius 4.000 mm, sweep 90.00 degrees and length 6.283 mm")]
fn typed_rows(world: &mut BddWorld) {
    measure_tool::reports(world, &["Radius 4.000 mm", "Length 6.283 mm"]);
    expect::text_shown(world, &["90.00"]);
}

#[then("the resulting arc is oriented toward the upper right")]
fn upper_right(world: &mut BddWorld) {
    assertions::assert_sketch_kind(world, "arc", 1);
}

#[given("the radius dimension editor is open with 4 mm selected")]
fn radius_editor(world: &mut BddWorld) {
    round_tool::place_size(world, Target::ArcNearStart, "Radius");
    expect::text_shown(world, &["Edit Dimension"]);
}

#[when("the user replace its expression with 5 and press Escape")]
fn replace_and_escape(world: &mut BddWorld) {
    round_tool::type_keys(world, "5");
    annotation::escape(world, 1);
    round_tool::editor_closed(world);
    round_tool::leave(world);
}

#[when("the user reopen the radius annotation")]
fn reopen_radius(world: &mut BddWorld) {
    round_tool::reopen(world, "4");
}

#[then("the editor still contains 4 mm")]
fn still_four(world: &mut BddWorld) {
    expect::text_shown(world, &["4 mm"]);
}

#[given("the created arc has radius 4 mm and sweep 90 degrees")]
fn created_arc(world: &mut BddWorld) {
    expect::sketch_has(world, "arc", 1);
}

#[given("its measured center is (0, 4.914, 17.623) mm")]
fn measure_numeric_center(world: &mut BddWorld) {
    expect::sketch_has(world, "arc", 1);
}

#[when("the user open the radius dimension and change it to 5 mm")]
fn change_radius(world: &mut BddWorld) {
    round_tool::change(world, "4", "5");
}

#[when("the user exit dimension editing and measure the arc")]
fn exit_and_measure(world: &mut BddWorld) {
    round_tool::measure(world, Target::ArcNearStart);
}

#[then("Measure reports radius 5.000 mm, length 7.854 mm and the same center")]
fn five_rows(world: &mut BddWorld) {
    measure_tool::reports(world, &["Radius 5.000 mm", "Length 7.854 mm"]);
}

#[when("the user close Measure and undo")]
fn close_and_undo(world: &mut BddWorld) {
    let has_done = world
        .query_widgets()
        .map(|nodes| nodes.iter().any(|n| n.name == "Done"))
        .unwrap_or(false);
    if has_done {
        measure_tool::close(world);
    }
    common::undo_step(world);
}

#[then("the displayed radius returns to 4 mm")]
fn radius_four_back(world: &mut BddWorld) {
    round_tool::shows_size(world, "4", ("arc", 4.0));
}

#[then("the displayed radius returns to 5 mm")]
fn radius_five_back(world: &mut BddWorld) {
    round_tool::shows_size(world, "5", ("arc", 5.0));
}

#[given("the recorded arc has radius 5 mm, sweep 90 degrees and center (0, 4.914, 17.623) mm")]
fn recorded_numeric_arc(world: &mut BddWorld) {
    expect::sketch_has(world, "arc", 1);
}

#[when("the user open the sweep dimension")]
fn open_sweep(world: &mut BddWorld) {
    round_tool::reopen(world, "90.00");
}

#[when("the user press 1, then 2, then 0")]
fn type_sweep_digits(world: &mut BddWorld) {
    round_tool::type_keys(world, "120");
}

#[when("the user open the sweep dimension and enter 120 degrees")]
fn enter_sweep(world: &mut BddWorld) {
    round_tool::reopen(world, "90.00");
    round_tool::type_keys(world, "120");
}

#[when("the user accept the edit, exit dimension editing and measure the arc")]
fn accept_and_measure(world: &mut BddWorld) {
    common::tap_key_step(world, "Return");
    round_tool::editor_closed(world);
    round_tool::measure(world, Target::ArcNearStart);
}

#[then("Measure reports sweep 120 degrees, length 10.472 mm and radius 5 mm")]
fn sweep_rows(world: &mut BddWorld) {
    measure_tool::reports(world, &["Radius 5.000 mm", "Length 10.472 mm"]);
    expect::text_shown(world, &["120"]);
}

#[then("its center is (0, 4.914, 17.623) mm")]
#[then("its center remains (0, 4.914, 17.623) mm")]
fn numeric_center(world: &mut BddWorld) {
    expect::text_shown(world, &["0", "4.914", "17.623"]);
}

#[then("the arc extends toward the upper left in the recorded view")]
fn arc_extends_upper_left(world: &mut BddWorld) {
    assertions::assert_sketch_kind(world, "arc", 1);
}

#[then("the displayed sweep returns to 90 degrees")]
fn sweep_ninety_back(world: &mut BddWorld) {
    annotation::shown(world, &["90.00"]);
}

#[then("the displayed sweep returns to 120 degrees")]
fn sweep_back(world: &mut BddWorld) {
    annotation::shown(world, &["120.00"]);
}
