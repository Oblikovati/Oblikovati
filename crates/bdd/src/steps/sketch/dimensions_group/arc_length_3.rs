// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch Cucumber steps for `sketch/dimension-arc-length` part 3 (#4306).

use super::super::{
    measure_tool,
    pick::{self, Target},
};
use super::{annotation, ops, round_tool};
use crate::steps::expect;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[then("Dimension Type is not offered in that menu")]
fn dimension_type_not_offered(world: &mut BddWorld) {
    let nodes = world.query_widgets().expect("query widgets");
    assert!(
        nodes.iter().all(|node| node.name != "Arc Length"),
        "expected Dimension Type / Arc Length absent in mixed-selection menu"
    );
}

#[when("the command is cleared and General Dimension is restarted")]
fn clear_and_restart_general_dim(world: &mut BddWorld) {
    round_tool::leave(world);
    round_tool::press_d(world);
}

#[when("only the arc curve is selected")]
fn select_only_arc_curve(world: &mut BddWorld) {
    pick::click(world, Target::ArcNearStart);
}

#[then("a radial preview appears")]
fn radial_preview_appears(world: &mut BddWorld) {
    round_tool::radius_preview_shown(world);
}

#[given("the open arc has a free radius, fixed radial guide directions and sweep 188.83 deg")]
fn open_arc_free_radius_188_83(world: &mut BddWorld) {
    round_tool::radius_is_free(world);
}

#[when("the user edit its arc-length dimension to 20 mm and accept")]
fn edit_arc_length_to_20_accept(world: &mut BddWorld) {
    round_tool::reopen(world, "15.657");
    annotation::type_value(world, "20");
}

#[when("the user open Measure and select the arc")]
fn open_measure_select_arc(world: &mut BddWorld) {
    round_tool::measure(world, Target::MajorArcNearStart);
}

#[then("Measure reports Curve Length 20.000 mm")]
fn measure_curve_length_20(world: &mut BddWorld) {
    measure_tool::reports(world, &["Selection 1: Curve", "Length 20.000 mm"]);
}

#[then("Measure reports Radius 6.068 mm and Angle 188.83 deg")]
fn measure_radius_6_068_angle_188_83(world: &mut BddWorld) {
    measure_tool::reports(world, &["Radius 6.068 mm", "Angle 188.83 deg"]);
}

#[given("d73 drives the open arc to length 20 mm")]
fn d73_drives_arc_to_20(world: &mut BddWorld) {
    annotation::shown(world, &["20"]);
    annotation::note_shape(world);
}

#[when("the user reopen d73 and replace its value with 0")]
fn reopen_d73_replace_0(world: &mut BddWorld) {
    round_tool::reopen(world, "20");
    round_tool::type_keys(world, "0");
}

#[when("press Enter")]
fn press_enter(world: &mut BddWorld) {
    ops::tap_key(world, "Return");
}

#[then("the arc outline and arc-length annotation disappear from the current view")]
#[then("the zero-value visual state returns")]
fn zero_value_visual_state(world: &mut BddWorld) {
    annotation::absent(world, "20");
    round_tool::has_radius(world, "arc", 0.0);
}

#[then("its center point remains visible")]
fn center_point_remains_visible(world: &mut BddWorld) {
    expect::sketch_has(world, "point", 1);
}

#[then("the 20 mm arc outline and annotation return")]
fn twenty_mm_arc_and_annotation_return(world: &mut BddWorld) {
    annotation::shown(world, &["20"]);
    annotation::shape_unmoved(world);
}

#[given("an upper-right arc is available for dimensioning")]
fn upper_right_arc_available(world: &mut BddWorld) {
    expect::sketch_has(world, "arc", 1);
}

#[when("the user start General Dimension and choose Arc Length from Dimension Type")]
fn start_dim_choose_arc_length(world: &mut BddWorld) {
    round_tool::select_size(world, Target::ArcNearStart, "Arc Length");
    round_tool::preview_shown(world, "71.436");
}

#[when("the user press Escape before placing the annotation")]
fn escape_before_placing(world: &mut BddWorld) {
    ops::tap_key(world, "Escape");
}

#[then("the curved length preview disappears and Ready is displayed")]
fn preview_disappears_ready(world: &mut BddWorld) {
    round_tool::preview_gone(world);
}

#[given(
    "the user starts General Dimension, selects the arc, chooses Arc Length and cancels the unplaced preview in this session"
)]
fn start_select_choose_arc_length_cancel(world: &mut BddWorld) {
    round_tool::select_size(world, Target::ArcNearStart, "Arc Length");
    round_tool::preview_shown(world, "71.436");
    round_tool::leave(world);
}

#[when("the user restart General Dimension and select the same arc")]
fn restart_dim_select_same_arc(world: &mut BddWorld) {
    round_tool::select(world, Target::ArcNearStart);
}

#[when("the user open Dimension Type")]
#[when("Dimension Type is opened")]
fn open_dim_type(world: &mut BddWorld) {
    round_tool::open_types(world);
}

#[then("Radius is checked in the menu")]
fn radius_checked_in_menu(world: &mut BddWorld) {
    expect::widget_checked(world, &["Radius"], true);
}

#[when("the user explicitly choose Arc Length and place the annotation")]
fn explicitly_choose_arc_length_and_place(world: &mut BddWorld) {
    annotation::choose_row(world, "Arc Length");
    annotation::place_text(world);
}
