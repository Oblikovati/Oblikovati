// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch `point` (point_c) Cucumber steps (#4306).

use super::{
    common,
    point_tool::{self, CENTER_POINT, PLACES},
};
use crate::steps::expect;
use crate::steps::sketch::curve_format;
use crate::steps::sketch::pick::{self, Target};
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given("the user has converted the first regular point to Center Point")]
fn converted_first_pair(world: &mut BddWorld) {
    point_tool::convert(world, 0);
    point_tool::is_cross(world, 0, true);
}

#[when("the user reopen the point context menu")]
#[when("I reopen the point context menu")]
fn reopen_menu(world: &mut BddWorld) {
    point_tool::open_menu(world, 0);
}

#[then("Center Point is checked")]
fn is_checked(world: &mut BddWorld) {
    curve_format::row_is_checked(world, CENTER_POINT);
}

#[given("no geometry is selected and Center Point is enabled in Format")]
fn format_on(world: &mut BddWorld) {
    expect::selected(world, 0);
    point_tool::set_format(world, true);
}

#[then("the prompt is Select center point")]
fn prompt_center(world: &mut BddWorld) {
    expect::status(world, &["Select center point"]);
}

#[when("I click empty canvas and press Escape")]
#[when("the user click empty canvas and press Escape")]
fn click_and_escape(world: &mut BddWorld) {
    point_tool::place(world, &PLACES[..1]);
    common::tap_key_step(world, "Escape");
    expect::status(world, &["Ready"]);
}

#[then("a center point remains at that location")]
fn center_remains(world: &mut BddWorld) {
    pick::newest_point_is_cross(world, true);
}

#[then("existing regular points retain their dot-style type")]
fn regular_retained(world: &mut BddWorld) {
    for number in [0, 1] {
        point_tool::is_cross(world, number, false);
    }
}

#[when("the user clicks the same sketch location twice and presses Escape")]
#[when("the user click the same canvas location twice and press Escape")]
fn click_twice(world: &mut BddWorld) {
    for _ in 0..2 {
        pick::click(world, Target::At(PLACES[0]));
    }
    common::tap_key_step(world, "Escape");
    expect::status(world, &["Ready"]);
}

#[then("no validation dialog appears")]
fn no_dialog(world: &mut BddWorld) {
    expect::dialog_open(world, false);
}

#[when("the user open Select Other at the overlapping location and expand its candidate list")]
fn open_select_other(world: &mut BddWorld) {
    pick::click(world, Target::At(PLACES[0]));
    pick::chooser_open(world);
}

#[then("the list contains two point candidates")]
fn two_candidates(world: &mut BddWorld) {
    assert_eq!(
        pick::candidate_count(world, "Point"),
        2,
        "points in the list"
    );
}

#[when("the user expand the Create panel")]
fn expand_create_for_point(world: &mut BddWorld) {
    common::click_ui(world, "More Create commands");
}

#[then("Precise Input is available")]
fn precise_input_available_for_point(world: &mut BddWorld) {
    expect::widget_enabled(world, &["Precise Input"], true);
}
