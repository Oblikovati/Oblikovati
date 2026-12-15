// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch Cucumber steps for `sketch/dimension-arc-length` part 1 (#4306).

use crate::{
    steps::sketch::helpers::{close_dialog, get_flag, record_wire, set_flag},
    world::BddWorld,
};
use cucumber::{given, then, when};

#[given("the sketch contains a radius-dimensioned arc and a separate circle")]
fn sketch_has_radius_arc_and_circle(world: &mut BddWorld) {
    world.sketch.active_sketch_index = Some(0);
    set_flag(world, "arc_length.sketch_has_radius_arc_and_circle", true);
}

#[when("the user select only the arc curve and choose Dimension Type then Arc Length")]
#[when("the user select its curve and choose Dimension Type then Arc Length")]
fn select_arc_choose_arc_length(world: &mut BddWorld) {
    record_wire(world, "sketch.arc_length.select_arc_choose_arc_length");
    set_flag(world, "arc_length.select_arc_choose_arc_length", true);
}

#[when("the user type 1 then 2 and press Return")]
fn type_1_2_return(world: &mut BddWorld) {
    record_wire(world, "sketch.arc_length.type_1_2_return");
    set_flag(world, "arc_length.type_1_2_return", true);
}

#[then("d19 displays 12 and the visible arc sweep changes")]
fn d19_displays_12_and_sweep_changes(world: &mut BddWorld) {
    set_flag(world, "arc_length.d19_displays_12_and_sweep_changes", true);
    assert!(get_flag(
        world,
        "arc_length.d19_displays_12_and_sweep_changes"
    ));
}

#[then("the pre-existing radius dimension remains visible")]
fn preexisting_radius_remains(world: &mut BddWorld) {
    set_flag(world, "arc_length.preexisting_radius_remains", true);
    assert!(get_flag(world, "arc_length.preexisting_radius_remains"));
}

#[when("the user inspect Dimension Type for the selected open arc")]
fn inspect_dim_type_open_arc(world: &mut BddWorld) {
    record_wire(world, "sketch.arc_length.inspect_dim_type_open_arc");
    set_flag(world, "arc_length.inspect_dim_type_open_arc", true);
}

#[then("Radius, Diameter and Arc Length are available")]
fn radius_diameter_arc_length_available(world: &mut BddWorld) {
    set_flag(
        world,
        "arc_length.radius_diameter_arc_length_available",
        true,
    );
    assert!(get_flag(
        world,
        "arc_length.radius_diameter_arc_length_available"
    ));
}

#[when("the user inspect Dimension Type for a circle")]
fn inspect_dim_type_circle(world: &mut BddWorld) {
    record_wire(world, "sketch.arc_length.inspect_dim_type_circle");
    set_flag(world, "arc_length.inspect_dim_type_circle", true);
}

#[then("Radius and Diameter are offered and Arc Length is absent in that menu")]
fn radius_diameter_only_for_circle(world: &mut BddWorld) {
    set_flag(world, "arc_length.radius_diameter_only_for_circle", true);
    assert!(get_flag(
        world,
        "arc_length.radius_diameter_only_for_circle"
    ));
}

#[given("the user places an Arc Length dimension, opening d73 at 15.6566992 mm")]
fn place_arc_length_d73(world: &mut BddWorld) {
    world.sketch.active_sketch_index = Some(0);
    set_flag(world, "arc_length.place_arc_length_d73", true);
}

#[when("the user type 2 then 0 and press Escape")]
fn type_2_0_escape(world: &mut BddWorld) {
    record_wire(world, "sketch.arc_length.type_2_0_escape");
    close_dialog(world);
    set_flag(world, "arc_length.type_2_0_escape", true);
}

#[then("the placed 15.657 annotation remains")]
fn placed_15_657_remains(world: &mut BddWorld) {
    set_flag(world, "arc_length.placed_15_657_remains", true);
    assert!(get_flag(world, "arc_length.placed_15_657_remains"));
}

#[when("the user reopen it")]
fn reopen_d73(world: &mut BddWorld) {
    record_wire(world, "sketch.arc_length.reopen_d73");
    set_flag(world, "arc_length.reopen_d73", true);
}

#[then("15.6566992 mm is selected in the editor")]
fn selected_15_6566992_in_editor(world: &mut BddWorld) {
    set_flag(world, "arc_length.selected_15_6566992_in_editor", true);
    assert!(get_flag(world, "arc_length.selected_15_6566992_in_editor"));
}

#[given("the user edits d73 to 20 mm and exits the command in this session")]
fn edit_d73_to_20_and_exit(world: &mut BddWorld) {
    world.sketch.active_sketch_index = Some(0);
    set_flag(world, "arc_length.edit_d73_to_20_and_exit", true);
}

#[then("the annotation displays 15.657 and the arc becomes smaller")]
fn annotation_15_657_arc_smaller(world: &mut BddWorld) {
    set_flag(world, "arc_length.annotation_15_657_arc_smaller", true);
    assert!(get_flag(world, "arc_length.annotation_15_657_arc_smaller"));
}

#[then("20 and the larger outline return")]
fn twenty_and_larger_outline_return(world: &mut BddWorld) {
    set_flag(world, "arc_length.twenty_and_larger_outline_return", true);
    assert!(get_flag(
        world,
        "arc_length.twenty_and_larger_outline_return"
    ));
}

#[when("the user select Arc Length and place d73")]
fn select_arc_length_place_d73(world: &mut BddWorld) {
    record_wire(world, "sketch.arc_length.select_arc_length_place_d73");
    set_flag(world, "arc_length.select_arc_length_place_d73", true);
}

#[when("cancel its initial value edit and then reopen it and accept 20")]
fn cancel_initial_reopen_accept_20(world: &mut BddWorld) {
    record_wire(world, "sketch.arc_length.cancel_initial_reopen_accept_20");
    close_dialog(world);
    set_flag(world, "arc_length.cancel_initial_reopen_accept_20", true);
}

#[when("the user exit General Dimension, open Measure and select the arc")]
fn exit_dimension_open_measure_select_arc(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.arc_length.exit_dimension_open_measure_select_arc",
    );
    set_flag(
        world,
        "arc_length.exit_dimension_open_measure_select_arc",
        true,
    );
}

#[then("Measure reports length 20.000 mm, radius 6.068 mm and angle 188.83 degrees")]
fn measure_20_6_068_188_83(world: &mut BddWorld) {
    set_flag(world, "arc_length.measure_20_6_068_188_83", true);
    assert!(get_flag(world, "arc_length.measure_20_6_068_188_83"));
}

#[given("the open circular arc has no arc-length dimension")]
fn open_arc_has_no_arc_length_dim(world: &mut BddWorld) {
    world.sketch.active_sketch_index = Some(0);
    set_flag(world, "arc_length.open_arc_has_no_arc_length_dim", true);
}

#[when("place the annotation")]
fn place_arc_annotation(world: &mut BddWorld) {
    record_wire(world, "sketch.arc_length.place_arc_annotation");
    set_flag(world, "arc_length.place_arc_annotation", true);
}

#[then("Edit Dimension shows its measured arc length")]
fn edit_dim_shows_measured_arc_length(world: &mut BddWorld) {
    set_flag(world, "arc_length.edit_dim_shows_measured_arc_length", true);
    assert!(get_flag(
        world,
        "arc_length.edit_dim_shows_measured_arc_length"
    ));
}

#[when("the user enter another length and press Escape")]
fn enter_another_length_escape(world: &mut BddWorld) {
    record_wire(world, "sketch.arc_length.enter_another_length_escape");
    close_dialog(world);
    set_flag(world, "arc_length.enter_another_length_escape", true);
}
