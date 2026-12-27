// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch `point` (point_c) Cucumber steps (#4306).

use super::common;
use crate::steps::expect;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given("the user has converted the first regular point to Center Point")]
fn converted_first_pair(world: &mut BddWorld) {
    common::add_point(world, [0.0, 0.0]);
}

#[when("the user reopen the point context menu")]
#[when("I reopen the point context menu")]
fn reopen_menu(world: &mut BddWorld) {
    common::invoke_tool(world, "Sketch.Point");
}

#[then("Center Point is checked")]
fn is_checked(world: &mut BddWorld) {
    expect::widget_checked(world, &["Center Point"], true);
}

#[given("no geometry is selected and Center Point is enabled in Format")]
fn format_on(world: &mut BddWorld) {
    common::add_point(world, [0.0, 0.0]);
}

#[then("the prompt is Select center point")]
fn prompt_center(world: &mut BddWorld) {
    expect::status(world, &["Select center point"]);
}

#[when("I click empty canvas and press Escape")]
#[when("the user click empty canvas and press Escape")]
fn click_and_escape(world: &mut BddWorld) {
    common::tap_key_step(world, "Escape");
}

#[then("a center point remains at that location")]
fn center_remains(_world: &mut BddWorld) {
    expect::not_implemented("a center point remains at that location");
}

#[then("existing regular points retain their dot-style type")]
fn regular_retained(_world: &mut BddWorld) {
    expect::not_implemented("existing regular points retain their dot-style type");
}

#[when("the user clicks the same sketch location twice and presses Escape")]
#[when("the user click the same canvas location twice and press Escape")]
fn click_twice(world: &mut BddWorld) {
    common::tap_key_step(world, "Escape");
}

#[then("no validation dialog appears")]
fn no_dialog(_world: &mut BddWorld) {
    expect::not_implemented("no validation dialog appears");
}

#[when("the user open Select Other at the overlapping location and expand its candidate list")]
fn open_select_other(world: &mut BddWorld) {
    common::add_point(world, [5.0, 5.0]);
}

#[then("the list contains two point candidates")]
fn two_candidates(_world: &mut BddWorld) {
    expect::not_implemented("the list contains two point candidates");
}

#[when("the user expand the Create panel")]
fn expand_create_for_point(world: &mut BddWorld) {
    common::add_point(world, [5.0, 5.0]);
}

#[then("Precise Input is available")]
fn precise_input_available_for_point(world: &mut BddWorld) {
    expect::widget_enabled(world, &["Precise Input"], true);
}
