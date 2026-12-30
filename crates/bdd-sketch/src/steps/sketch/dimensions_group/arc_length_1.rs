// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch Cucumber steps for `sketch/dimension-arc-length` part 1 (#4306).

use super::super::{measure_tool, pick::Target};
use super::{annotation, round_tool};
use crate::steps::expect;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given("the sketch contains a radius-dimensioned arc and a separate circle")]
fn sketch_has_radius_arc_and_circle(world: &mut BddWorld) {
    expect::sketch_has(world, "arc", 1);
    expect::sketch_has(world, "circle", 1);
    round_tool::radius_text_shown(world);
}

#[when("the user select only the arc curve and choose Dimension Type then Arc Length")]
fn select_arc_choose_arc_length(world: &mut BddWorld) {
    round_tool::select_size(world, Target::ArcNearStart, "Arc Length");
}

#[when("the user select its curve and choose Dimension Type then Arc Length")]
fn select_major_arc_choose_arc_length(world: &mut BddWorld) {
    round_tool::select_size(world, Target::MajorArcNearStart, "Arc Length");
}

#[when("the user type 1 then 2 and press Return")]
fn type_1_2_return(world: &mut BddWorld) {
    annotation::note_shape(world);
    annotation::type_value(world, "12");
}

#[then("d19 displays 12 and the visible arc sweep changes")]
fn d19_displays_12_and_sweep_changes(world: &mut BddWorld) {
    annotation::shown(world, &["12"]);
    annotation::shape_changed(world);
}

#[then("the pre-existing radius dimension remains visible")]
fn preexisting_radius_remains(world: &mut BddWorld) {
    round_tool::radius_text_shown(world);
}

#[when("the user inspect Dimension Type for the selected open arc")]
fn inspect_dim_type_open_arc(world: &mut BddWorld) {
    round_tool::select(world, Target::ArcNearStart);
    round_tool::open_types(world);
}

#[then("Radius, Diameter and Arc Length are available")]
fn radius_diameter_arc_length_available(world: &mut BddWorld) {
    expect::widget_enabled(world, &["Radius", "Diameter", "Arc Length"], true);
}

#[when("the user inspect Dimension Type for a circle")]
fn inspect_dim_type_circle(world: &mut BddWorld) {
    round_tool::leave(world);
    round_tool::select(world, Target::CirclePerimeter);
    round_tool::open_types(world);
}

#[then("Radius and Diameter are offered and Arc Length is absent in that menu")]
fn radius_diameter_only_for_circle(world: &mut BddWorld) {
    expect::widget_enabled(world, &["Radius", "Diameter"], true);
    let nodes = world.query_widgets().expect("query widgets");
    assert!(
        nodes.iter().all(|node| node.name != "Arc Length"),
        "expected Arc Length menu item absent for circle"
    );
}

#[given("the user places an Arc Length dimension, opening d73 at 15.6566992 mm")]
fn place_arc_length_d73(world: &mut BddWorld) {
    round_tool::place_size(world, Target::MajorArcNearStart, "Arc Length");
    round_tool::editor_holds(world, "d73", "15.6566992 mm");
}

#[when("the user type 2 then 0 and press Escape")]
fn type_2_0_escape(world: &mut BddWorld) {
    round_tool::type_keys(world, "20");
    annotation::escape(world, 1);
}

#[then("the placed 15.657 annotation remains")]
fn placed_15_657_remains(world: &mut BddWorld) {
    round_tool::editor_closed(world);
    annotation::shown(world, &["15.657"]);
}

#[when("the user reopen it")]
fn reopen_d73(world: &mut BddWorld) {
    annotation::click(world, "15.657");
}

#[then("15.6566992 mm is selected in the editor")]
fn selected_15_6566992_in_editor(world: &mut BddWorld) {
    round_tool::editor_holds(world, "d73", "15.6566992 mm");
}

#[given("the user edits d73 to 20 mm and exits the command in this session")]
fn edit_d73_to_20_and_exit(world: &mut BddWorld) {
    round_tool::change(world, "15.657", "20");
    annotation::note_shape(world);
}

#[then("the annotation displays 15.657 and the arc becomes smaller")]
fn annotation_15_657_arc_smaller(world: &mut BddWorld) {
    annotation::shown(world, &["15.657"]);
    annotation::shape_changed(world);
}

#[then("20 and the larger outline return")]
fn twenty_and_larger_outline_return(world: &mut BddWorld) {
    annotation::shown(world, &["20"]);
    annotation::shape_unmoved(world);
}

#[when("the user select Arc Length and place d73")]
fn select_arc_length_place_d73(world: &mut BddWorld) {
    round_tool::place_size(world, Target::MajorArcNearStart, "Arc Length");
}

#[when("cancel its initial value edit and then reopen it and accept 20")]
fn cancel_initial_reopen_accept_20(world: &mut BddWorld) {
    annotation::escape(world, 1);
    round_tool::asks_for_geometry(world);
    annotation::click(world, "15.657");
    annotation::type_value(world, "20");
}

#[when("the user exit General Dimension, open Measure and select the arc")]
fn exit_dimension_open_measure_select_arc(world: &mut BddWorld) {
    round_tool::measure_arc(world);
}

#[then("Measure reports length 20.000 mm, radius 6.068 mm and angle 188.83 degrees")]
fn measure_20_6_068_188_83(world: &mut BddWorld) {
    measure_tool::reports(
        world,
        &["Length 20.000 mm", "Radius 6.068 mm", "Angle 188.83 deg"],
    );
}

#[given("the open circular arc has no arc-length dimension")]
fn open_arc_has_no_arc_length_dim(world: &mut BddWorld) {
    expect::sketch_has(world, "arc", 1);
    round_tool::length_is_free(world);
}

#[when("place the annotation")]
fn place_arc_annotation(world: &mut BddWorld) {
    annotation::place_text(world);
}

#[then("Edit Dimension shows its measured arc length")]
fn edit_dim_shows_measured_arc_length(world: &mut BddWorld) {
    round_tool::editor_holds(world, "d73", "15.6566992 mm");
    annotation::note_text(world, "15.657");
}

#[when("the user enter another length and press Escape")]
fn enter_another_length_escape(world: &mut BddWorld) {
    round_tool::type_keys(world, "33");
    annotation::escape(world, 1);
}
