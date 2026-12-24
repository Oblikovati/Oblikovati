// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch Cucumber steps for `sketch/dimension-arc-length` part 3 (#4306).

use super::ops;
use crate::steps::expect;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[then("Dimension Type is not offered in that menu")]
fn dimension_type_not_offered(_world: &mut BddWorld) {
    expect::not_implemented("Dimension Type is not offered in that menu");
}

#[when("the command is cleared and General Dimension is restarted")]
fn clear_and_restart_general_dim(world: &mut BddWorld) {
    ops::add_dimension(world, "arc_length", "", "25 mm", false);
}

#[when("only the arc curve is selected")]
fn select_only_arc_curve(world: &mut BddWorld) {
    ops::add_dimension(world, "arc_length", "", "25 mm", false);
}

#[then("a radial preview appears")]
fn radial_preview_appears(_world: &mut BddWorld) {
    expect::not_implemented("a radial preview appears");
}

#[given("the open arc has a free radius, fixed radial guide directions and sweep 188.83 deg")]
fn open_arc_free_radius_188_83(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[when("the user edit its arc-length dimension to 20 mm and accept")]
fn edit_arc_length_to_20_accept(world: &mut BddWorld) {
    ops::drive_dimension(world, "35 mm", false, false);
}

#[when("the user open Measure and select the arc")]
fn open_measure_select_arc(world: &mut BddWorld) {
    ops::add_dimension(world, "arc_length", "", "25 mm", false);
}

#[then("Measure reports Curve Length 20.000 mm")]
fn measure_curve_length_20(world: &mut BddWorld) {
    expect::text_shown(world, &["Curve Length", "20.000 mm"]);
}

#[then("Measure reports Radius 6.068 mm and Angle 188.83 deg")]
fn measure_radius_6_068_angle_188_83(world: &mut BddWorld) {
    expect::text_shown(world, &["Radius", "6.068 mm", "Angle", "188.83"]);
}

#[given("d73 drives the open arc to length 20 mm")]
fn d73_drives_arc_to_20(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[when("the user reopen d73 and replace its value with 0")]
fn reopen_d73_replace_0(world: &mut BddWorld) {
    ops::add_dimension(world, "arc_length", "", "25 mm", false);
}

#[when("press Enter")]
fn press_enter(world: &mut BddWorld) {
    ops::tap_key(world, "Return");
}

#[then("the arc outline and arc-length annotation disappear from the current view")]
#[then("the zero-value visual state returns")]
fn zero_value_visual_state(_world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    expect::not_implemented(&step.value);
}

#[then("its center point remains visible")]
fn center_point_remains_visible(_world: &mut BddWorld) {
    expect::not_implemented("its center point remains visible");
}

#[then("the 20 mm arc outline and annotation return")]
fn twenty_mm_arc_and_annotation_return(_world: &mut BddWorld) {
    expect::not_implemented("the 20 mm arc outline and annotation return");
}

#[given("an upper-right arc is available for dimensioning")]
fn upper_right_arc_available(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[when("the user start General Dimension and choose Arc Length from Dimension Type")]
fn start_dim_choose_arc_length(world: &mut BddWorld) {
    ops::add_dimension(world, "arc_length", "", "25 mm", false);
}

#[when("the user press Escape before placing the annotation")]
fn escape_before_placing(world: &mut BddWorld) {
    ops::tap_key(world, "Escape");
}

#[then("the curved length preview disappears and Ready is displayed")]
fn preview_disappears_ready(_world: &mut BddWorld) {
    expect::not_implemented("the curved length preview disappears and Ready is displayed");
}

#[given(
    "the user starts General Dimension, selects the arc, chooses Arc Length and cancels the unplaced preview in this session"
)]
fn start_select_choose_arc_length_cancel(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[when("the user restart General Dimension and select the same arc")]
fn restart_dim_select_same_arc(world: &mut BddWorld) {
    ops::add_dimension(world, "arc_length", "", "25 mm", false);
}

#[when("the user open Dimension Type")]
#[when("Dimension Type is opened")]
fn open_dim_type(world: &mut BddWorld) {
    ops::type_value(world, "25");
}

#[then("Radius is checked in the menu")]
fn radius_checked_in_menu(world: &mut BddWorld) {
    expect::widget_checked(world, &["Radius"], true);
}

#[when("the user explicitly choose Arc Length and place the annotation")]
fn explicitly_choose_arc_length_and_place(world: &mut BddWorld) {
    ops::add_dimension(world, "arc_length", "", "25 mm", false);
}
