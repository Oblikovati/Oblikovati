// SPDX-License-Identifier: GPL-2.0-only
//! Plain clicks and the construction format of an equation curve (equation-curve-27 to -31) (#4306, #4430).

use super::super::{dimensions_group::annotation, format_text_group::curve_format, pick};
use super::{
    common,
    equation_pick::{self, RELATION, SIZE},
    equation_tool,
};
use crate::{
    steps::{drawing::frame_probe::red_pixels_of_widget, expect},
    world::BddWorld,
};
use cucumber::{given, then, when};

#[then(
    regex = r"^the marking menu offers (Hide|Edit Equation Curve|Dimension Properties) for the newly selected object$"
)]
fn menu_offers_action(world: &mut BddWorld, action: String) {
    curve_format::row_is_offered(world, &action);
}

#[when("the user clicks the Parallel glyph without a modifier")]
fn click_parallel_glyph(world: &mut BddWorld) {
    pick::click_glyph(world, RELATION, None);
}

#[then(
    "the equation curve still appears blue while the relation's sides are highlighted and its glyphs appear red"
)]
fn curve_is_blue_and_glyph_red(world: &mut BddWorld) {
    let red = red_pixels_of_widget(world, RELATION);
    assert!(red > 0, "mark {RELATION:?}: expected red, got no red pixel");
    equation_pick::has_selection_color(world, true);
}

#[then("the equation curve remains blue")]
fn curve_is_blue(world: &mut BddWorld) {
    equation_pick::has_selection_color(world, true);
}

#[then("the relation marking menu offers Hide")]
fn relation_menu_has_hide(world: &mut BddWorld) {
    curve_format::row_is_offered(world, "Hide");
}

#[when("the user presses Escape to dismiss the menu")]
fn close_menu(world: &mut BddWorld) {
    common::tap_key_step(world, "Escape");
    expect::menu_open(world, false);
}

#[when("the user clicks the equation curve body without a modifier")]
fn click_curve_body(world: &mut BddWorld) {
    let at = equation_pick::body(world);
    pick::click(world, at);
}

#[then("the rectangle's relation highlights clear")]
fn relation_is_plain(world: &mut BddWorld) {
    expect::widget_checked(world, &[RELATION], false);
}

#[when("the user clicks the dimension annotation without a modifier")]
fn click_dimension(world: &mut BddWorld) {
    annotation::click(world, SIZE);
}

#[then("the equation curve returns to its unselected color")]
fn curve_is_plain(world: &mut BddWorld) {
    equation_pick::has_selection_color(world, false);
}

/// The menu of the empty place belongs to the selected dimension.
#[then("the dimension annotation appears blue")]
fn dimension_is_selected(world: &mut BddWorld) {
    expect::selected(world, 1);
    curve_format::row_is_offered(world, "Dimension Properties");
}

#[when("the user selects the curve and chooses Construction from its marking menu")]
fn change_to_construction(world: &mut BddWorld) {
    equation_pick::switch_construction(world);
}

#[then("the equation curve changes to construction format without moving")]
fn curve_is_construction(world: &mut BddWorld) {
    equation_pick::is_construction(world, true);
    equation_tool::is_at(world, 0);
}

#[when("the user clicks empty sketch space and then clicks the construction curve body")]
fn click_empty_then_curve(world: &mut BddWorld) {
    pick::click(world, pick::Target::Empty);
    expect::selected(world, 0);
    click_curve_body(world);
}

#[given("the user changes the equation curve to construction format and clears the selection")]
fn construction_without_selection(world: &mut BddWorld) {
    equation_pick::ready(world);
    equation_pick::switch_construction(world);
    curve_is_construction(world);
    pick::click(world, pick::Target::Empty);
    expect::selected(world, 0);
}

#[then(
    "the point is the only selected object and the pick cue identifies Point in the active sketch"
)]
fn point_is_selected(world: &mut BddWorld) {
    equation_pick::end_is_selected(world);
    pick::cue_is_shown(world, "Point");
}
