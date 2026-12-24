// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch Cucumber steps for `sketch/dimension-arc-length` part 1 (#4306).

use super::ops;
use crate::steps::expect;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given("the sketch contains a radius-dimensioned arc and a separate circle")]
fn sketch_has_radius_arc_and_circle(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[when("the user select only the arc curve and choose Dimension Type then Arc Length")]
#[when("the user select its curve and choose Dimension Type then Arc Length")]
fn select_arc_choose_arc_length(world: &mut BddWorld) {
    ops::type_value(world, "25");
}

#[when("the user type 1 then 2 and press Return")]
fn type_1_2_return(world: &mut BddWorld) {
    ops::type_value(world, "25");
    ops::tap_key(world, "Return");
}

#[then("d19 displays 12 and the visible arc sweep changes")]
fn d19_displays_12_and_sweep_changes(_world: &mut BddWorld) {
    expect::not_implemented("d19 displays 12 and the visible arc sweep changes");
}

#[then("the pre-existing radius dimension remains visible")]
fn preexisting_radius_remains(_world: &mut BddWorld) {
    expect::not_implemented("the pre-existing radius dimension remains visible");
}

#[when("the user inspect Dimension Type for the selected open arc")]
fn inspect_dim_type_open_arc(world: &mut BddWorld) {
    ops::type_value(world, "25");
}

#[then("Radius, Diameter and Arc Length are available")]
fn radius_diameter_arc_length_available(world: &mut BddWorld) {
    expect::widget_enabled(world, &["Radius", "Diameter", "Arc Length"], true);
}

#[when("the user inspect Dimension Type for a circle")]
fn inspect_dim_type_circle(world: &mut BddWorld) {
    ops::type_value(world, "25");
}

#[then("Radius and Diameter are offered and Arc Length is absent in that menu")]
fn radius_diameter_only_for_circle(_world: &mut BddWorld) {
    expect::not_implemented(
        "Radius and Diameter are offered and Arc Length is absent in that menu",
    );
}

#[given("the user places an Arc Length dimension, opening d73 at 15.6566992 mm")]
fn place_arc_length_d73(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[when("the user type 2 then 0 and press Escape")]
fn type_2_0_escape(world: &mut BddWorld) {
    ops::tap_key(world, "Escape");
}

#[then("the placed 15.657 annotation remains")]
fn placed_15_657_remains(_world: &mut BddWorld) {
    expect::not_implemented("the placed 15.657 annotation remains");
}

#[when("the user reopen it")]
fn reopen_d73(world: &mut BddWorld) {
    ops::add_dimension(world, "arc_length", "", "25 mm", false);
}

#[then("15.6566992 mm is selected in the editor")]
fn selected_15_6566992_in_editor(_world: &mut BddWorld) {
    expect::not_implemented("15.6566992 mm is selected in the editor");
}

#[given("the user edits d73 to 20 mm and exits the command in this session")]
fn edit_d73_to_20_and_exit(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[then("the annotation displays 15.657 and the arc becomes smaller")]
fn annotation_15_657_arc_smaller(_world: &mut BddWorld) {
    expect::not_implemented("the annotation displays 15.657 and the arc becomes smaller");
}

#[then("20 and the larger outline return")]
fn twenty_and_larger_outline_return(_world: &mut BddWorld) {
    expect::not_implemented("20 and the larger outline return");
}

#[when("the user select Arc Length and place d73")]
fn select_arc_length_place_d73(world: &mut BddWorld) {
    ops::add_dimension(world, "arc_length", "", "25 mm", false);
}

#[when("cancel its initial value edit and then reopen it and accept 20")]
fn cancel_initial_reopen_accept_20(world: &mut BddWorld) {
    ops::drive_dimension(world, "35 mm", false, false);
}

#[when("the user exit General Dimension, open Measure and select the arc")]
fn exit_dimension_open_measure_select_arc(world: &mut BddWorld) {
    ops::add_dimension(world, "arc_length", "", "25 mm", false);
}

#[then("Measure reports length 20.000 mm, radius 6.068 mm and angle 188.83 degrees")]
fn measure_20_6_068_188_83(world: &mut BddWorld) {
    expect::text_shown(
        world,
        &[
            "length",
            "20.000 mm",
            "radius",
            "6.068 mm",
            "angle",
            "188.83",
        ],
    );
}

#[given("the open circular arc has no arc-length dimension")]
fn open_arc_has_no_arc_length_dim(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[when("place the annotation")]
fn place_arc_annotation(world: &mut BddWorld) {
    ops::add_dimension(world, "arc_length", "", "25 mm", false);
}

#[then("Edit Dimension shows its measured arc length")]
fn edit_dim_shows_measured_arc_length(_world: &mut BddWorld) {
    expect::not_implemented("Edit Dimension shows its measured arc length");
}

#[when("the user enter another length and press Escape")]
fn enter_another_length_escape(world: &mut BddWorld) {
    ops::tap_key(world, "Escape");
}
