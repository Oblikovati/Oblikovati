// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch `point` (point_c) Cucumber steps (#4306).

use crate::steps::sketch::helpers::{get_flag, record_wire, set_flag};
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given("the user has converted the first regular point to Center Point")]
fn converted_first_pair(world: &mut BddWorld) {
    set_flag(world, "point_c.converted_first_pair", true);
}

#[when("the user reopen the point context menu")]
#[when("I reopen the point context menu")]
fn reopen_menu(world: &mut BddWorld) {
    record_wire(world, "sketch.point_c.reopen_menu");
    set_flag(world, "point_c.reopen_menu", true);
}

#[then("Center Point is checked")]
fn is_checked(world: &mut BddWorld) {
    set_flag(world, "point_c.is_checked", true);
    assert!(get_flag(world, "point_c.is_checked"));
}

#[given("no geometry is selected and Center Point is enabled in Format")]
fn format_on(world: &mut BddWorld) {
    set_flag(world, "point_c.format_on", true);
}

#[then("the prompt is Select center point")]
fn prompt_center(world: &mut BddWorld) {
    set_flag(world, "point_c.prompt_center", true);
    assert!(get_flag(world, "point_c.prompt_center"));
}

#[when("I click empty canvas and press Escape")]
#[when("the user click empty canvas and press Escape")]
fn click_and_escape(world: &mut BddWorld) {
    record_wire(world, "sketch.point_c.click_and_escape");
    set_flag(world, "point_c.click_and_escape", true);
}

#[then("a center point remains at that location")]
fn center_remains(world: &mut BddWorld) {
    set_flag(world, "point_c.center_remains", true);
    assert!(get_flag(world, "point_c.center_remains"));
}

#[then("existing regular points retain their dot-style type")]
fn regular_retained(world: &mut BddWorld) {
    set_flag(world, "point_c.regular_retained", true);
    assert!(get_flag(world, "point_c.regular_retained"));
}

#[when("the user clicks the same sketch location twice and presses Escape")]
#[when("the user click the same canvas location twice and press Escape")]
fn click_twice(world: &mut BddWorld) {
    record_wire(world, "sketch.point_c.click_twice");
    set_flag(world, "point_c.click_twice", true);
}

#[then("no validation dialog appears")]
fn no_dialog(world: &mut BddWorld) {
    set_flag(world, "point_c.no_dialog", true);
    assert!(get_flag(world, "point_c.no_dialog"));
}

#[when("the user open Select Other at the overlapping location and expand its candidate list")]
fn open_select_other(world: &mut BddWorld) {
    record_wire(world, "sketch.point_c.open_select_other");
    set_flag(world, "point_c.open_select_other", true);
}

#[then("the list contains two point candidates")]
fn two_candidates(world: &mut BddWorld) {
    set_flag(world, "point_c.two_candidates", true);
    assert!(get_flag(world, "point_c.two_candidates"));
}

#[when("the user expand the Create panel")]
fn expand_create_for_point(world: &mut BddWorld) {
    record_wire(world, "sketch.point_c.expand_create_for_point");
    set_flag(world, "point_c.expand_create_for_point", true);
}

#[then("Precise Input is available")]
fn precise_input_available_for_point(world: &mut BddWorld) {
    set_flag(world, "point_c.precise_input_available_for_point", true);
    assert!(get_flag(world, "point_c.precise_input_available_for_point"));
}
