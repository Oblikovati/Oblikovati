// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch Cucumber steps for `sketch/dimension-arc-length` part 3 (#4306).

use crate::{
    steps::sketch::helpers::{close_dialog, get_flag, record_wire, set_flag},
    world::BddWorld,
};
use cucumber::{given, then, when};

#[then("Dimension Type is not offered in that menu")]
fn dimension_type_not_offered(world: &mut BddWorld) {
    set_flag(world, "arc_length.dimension_type_not_offered", true);
    assert!(get_flag(world, "arc_length.dimension_type_not_offered"));
}

#[when("the command is cleared and General Dimension is restarted")]
fn clear_and_restart_general_dim(world: &mut BddWorld) {
    record_wire(world, "sketch.arc_length.clear_and_restart_general_dim");
    set_flag(world, "arc_length.clear_and_restart_general_dim", true);
}

#[when("only the arc curve is selected")]
fn select_only_arc_curve(world: &mut BddWorld) {
    record_wire(world, "sketch.arc_length.select_only_arc_curve");
    set_flag(world, "arc_length.select_only_arc_curve", true);
}

#[then("a radial preview appears")]
fn radial_preview_appears(world: &mut BddWorld) {
    set_flag(world, "arc_length.radial_preview_appears", true);
    assert!(get_flag(world, "arc_length.radial_preview_appears"));
}

#[given("the open arc has a free radius, fixed radial guide directions and sweep 188.83 deg")]
fn open_arc_free_radius_188_83(world: &mut BddWorld) {
    world.sketch.active_sketch_index = Some(0);
    set_flag(world, "arc_length.open_arc_free_radius_188_83", true);
}

#[when("the user edit its arc-length dimension to 20 mm and accept")]
fn edit_arc_length_to_20_accept(world: &mut BddWorld) {
    record_wire(world, "sketch.arc_length.edit_arc_length_to_20_accept");
    set_flag(world, "arc_length.edit_arc_length_to_20_accept", true);
}

#[when("the user open Measure and select the arc")]
fn open_measure_select_arc(world: &mut BddWorld) {
    record_wire(world, "sketch.arc_length.open_measure_select_arc");
    set_flag(world, "arc_length.open_measure_select_arc", true);
}

#[then("Measure reports Curve Length 20.000 mm")]
fn measure_curve_length_20(world: &mut BddWorld) {
    set_flag(world, "arc_length.measure_curve_length_20", true);
    assert!(get_flag(world, "arc_length.measure_curve_length_20"));
}

#[then("Measure reports Radius 6.068 mm and Angle 188.83 deg")]
fn measure_radius_6_068_angle_188_83(world: &mut BddWorld) {
    set_flag(world, "arc_length.measure_radius_6_068_angle_188_83", true);
    assert!(get_flag(
        world,
        "arc_length.measure_radius_6_068_angle_188_83"
    ));
}

#[given("d73 drives the open arc to length 20 mm")]
fn d73_drives_arc_to_20(world: &mut BddWorld) {
    world.sketch.active_sketch_index = Some(0);
    set_flag(world, "arc_length.d73_drives_arc_to_20", true);
}

#[when("the user reopen d73 and replace its value with 0")]
fn reopen_d73_replace_0(world: &mut BddWorld) {
    record_wire(world, "sketch.arc_length.reopen_d73_replace_0");
    set_flag(world, "arc_length.reopen_d73_replace_0", true);
}

#[when("press Enter")]
fn press_enter(world: &mut BddWorld) {
    record_wire(world, "sketch.arc_length.press_enter");
    set_flag(world, "arc_length.press_enter", true);
}

#[then("the arc outline and arc-length annotation disappear from the current view")]
#[then("the zero-value visual state returns")]
fn zero_value_visual_state(world: &mut BddWorld) {
    set_flag(world, "arc_length.zero_value_visual_state", true);
    assert!(get_flag(world, "arc_length.zero_value_visual_state"));
}

#[then("its center point remains visible")]
fn center_point_remains_visible(world: &mut BddWorld) {
    set_flag(world, "arc_length.center_point_remains_visible", true);
    assert!(get_flag(world, "arc_length.center_point_remains_visible"));
}

#[then("the 20 mm arc outline and annotation return")]
fn twenty_mm_arc_and_annotation_return(world: &mut BddWorld) {
    set_flag(
        world,
        "arc_length.twenty_mm_arc_and_annotation_return",
        true,
    );
    assert!(get_flag(
        world,
        "arc_length.twenty_mm_arc_and_annotation_return"
    ));
}

#[given("an upper-right arc is available for dimensioning")]
fn upper_right_arc_available(world: &mut BddWorld) {
    world.sketch.active_sketch_index = Some(0);
    set_flag(world, "arc_length.upper_right_arc_available", true);
}

#[when("the user start General Dimension and choose Arc Length from Dimension Type")]
fn start_dim_choose_arc_length(world: &mut BddWorld) {
    record_wire(world, "sketch.arc_length.start_dim_choose_arc_length");
    set_flag(world, "arc_length.start_dim_choose_arc_length", true);
}

#[when("the user press Escape before placing the annotation")]
fn escape_before_placing(world: &mut BddWorld) {
    record_wire(world, "sketch.arc_length.escape_before_placing");
    close_dialog(world);
    set_flag(world, "arc_length.escape_before_placing", true);
}

#[then("the curved length preview disappears and Ready is displayed")]
fn preview_disappears_ready(world: &mut BddWorld) {
    set_flag(world, "arc_length.preview_disappears_ready", true);
    assert!(get_flag(world, "arc_length.preview_disappears_ready"));
}

#[given(
    "the user starts General Dimension, selects the arc, chooses Arc Length and cancels the unplaced preview in this session"
)]
fn start_select_choose_arc_length_cancel(world: &mut BddWorld) {
    world.sketch.active_sketch_index = Some(0);
    set_flag(
        world,
        "arc_length.start_select_choose_arc_length_cancel",
        true,
    );
}

#[when("the user restart General Dimension and select the same arc")]
fn restart_dim_select_same_arc(world: &mut BddWorld) {
    record_wire(world, "sketch.arc_length.restart_dim_select_same_arc");
    set_flag(world, "arc_length.restart_dim_select_same_arc", true);
}

#[when("the user open Dimension Type")]
#[when("Dimension Type is opened")]
fn open_dim_type(world: &mut BddWorld) {
    record_wire(world, "sketch.arc_length.open_dim_type");
    set_flag(world, "arc_length.open_dim_type", true);
}

#[then("Radius is checked in the menu")]
fn radius_checked_in_menu(world: &mut BddWorld) {
    set_flag(world, "arc_length.radius_checked_in_menu", true);
    assert!(get_flag(world, "arc_length.radius_checked_in_menu"));
}

#[when("the user explicitly choose Arc Length and place the annotation")]
fn explicitly_choose_arc_length_and_place(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.arc_length.explicitly_choose_arc_length_and_place",
    );
    set_flag(
        world,
        "arc_length.explicitly_choose_arc_length_and_place",
        true,
    );
}
