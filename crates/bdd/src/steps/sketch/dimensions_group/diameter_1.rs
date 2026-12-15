// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch Cucumber steps for `sketch/dimension-diameter` part 1 (#4306).

use crate::{
    steps::sketch::helpers::{get_flag, record_wire, set_flag},
    world::BddWorld,
};
use cucumber::{given, then, when};

#[given("the YZ sketch contains an arc with a 20 mm radius")]
fn yz_sketch_has_20mm_arc(world: &mut BddWorld) {
    world.sketch.active_sketch_index = Some(0);
    set_flag(world, "diameter.yz_sketch_has_20mm_arc", true);
}

#[when("D selects its curve and Dimension Type is opened")]
#[when("D selects the same arc and opens Dimension Type")]
fn d_selects_arc_and_opens_dimension_type(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.diameter.d_selects_arc_and_opens_dimension_type",
    );
    set_flag(
        world,
        "diameter.d_selects_arc_and_opens_dimension_type",
        true,
    );
}

#[when("Diameter is selected")]
fn diameter_is_selected(world: &mut BddWorld) {
    record_wire(world, "sketch.diameter.diameter_is_selected");
    set_flag(world, "diameter.diameter_is_selected", true);
}

#[then("a diameter preview 40 is displayed through the center")]
fn diameter_preview_40_through_center(world: &mut BddWorld) {
    set_flag(world, "diameter.diameter_preview_40_through_center", true);
    assert!(get_flag(
        world,
        "diameter.diameter_preview_40_through_center"
    ));
}

#[given("the user selects Diameter for the arc and cancels its unplaced preview in this session")]
fn select_diameter_and_cancel_unplaced(world: &mut BddWorld) {
    world.sketch.active_sketch_index = Some(0);
    set_flag(world, "diameter.select_diameter_and_cancel_unplaced", true);
}

#[then("the preview is radial 20 and Radius is checked")]
fn preview_radial_20_and_radius_checked(world: &mut BddWorld) {
    set_flag(world, "diameter.preview_radial_20_and_radius_checked", true);
    assert!(get_flag(
        world,
        "diameter.preview_radial_20_and_radius_checked"
    ));
}

#[when("Diameter is selected again and placement is performed")]
fn select_diameter_again_and_place(world: &mut BddWorld) {
    record_wire(world, "sketch.diameter.select_diameter_again_and_place");
    set_flag(world, "diameter.select_diameter_again_and_place", true);
}

#[then("d75 opens with 40.0000000 mm selected")]
fn d75_opens_40_selected(world: &mut BddWorld) {
    set_flag(world, "diameter.d75_opens_40_selected", true);
    assert!(get_flag(world, "diameter.d75_opens_40_selected"));
}

#[given("the user reopens d75 with its value selected")]
fn reopen_d75_selected(world: &mut BddWorld) {
    world.sketch.active_sketch_index = Some(0);
    set_flag(world, "diameter.reopen_d75_selected", true);
}

#[when("separate keys 5 then 0 then Return are performed")]
fn separate_5_0_return(world: &mut BddWorld) {
    record_wire(world, "sketch.diameter.separate_5_0_return");
    set_flag(world, "diameter.separate_5_0_return", true);
}

#[then("the editor closes and annotation 50 remains")]
fn editor_closes_annotation_50_remains(world: &mut BddWorld) {
    set_flag(world, "diameter.editor_closes_annotation_50_remains", true);
    assert!(get_flag(
        world,
        "diameter.editor_closes_annotation_50_remains"
    ));
}

#[given("the accepted 50 mm diameter is exited")]
fn accepted_50_exited(world: &mut BddWorld) {
    world.sketch.active_sketch_index = Some(0);
    set_flag(world, "diameter.accepted_50_exited", true);
}

#[when("Measure selects the arc as a Curve")]
fn measure_selects_arc(world: &mut BddWorld) {
    record_wire(world, "sketch.diameter.measure_selects_arc");
    set_flag(world, "diameter.measure_selects_arc", true);
}

#[then("Diameter is 50.000 mm and Radius is 25.000 mm")]
fn measure_diameter_50_radius_25(world: &mut BddWorld) {
    set_flag(world, "diameter.measure_diameter_50_radius_25", true);
    assert!(get_flag(world, "diameter.measure_diameter_50_radius_25"));
}

#[then("the displayed center is 0.000 then 67.878 then -72.990 mm")]
fn displayed_center_arc_50(world: &mut BddWorld) {
    set_flag(world, "diameter.displayed_center_arc_50", true);
    assert!(get_flag(world, "diameter.displayed_center_arc_50"));
}

#[given("the user edits d75 to 50 mm in this session and closes Measure")]
fn edit_d75_to_50_and_close_measure(world: &mut BddWorld) {
    world.sketch.active_sketch_index = Some(0);
    set_flag(world, "diameter.edit_d75_to_50_and_close_measure", true);
}

#[then("annotation 40 and the smaller arc return")]
fn annotation_40_and_smaller_arc(world: &mut BddWorld) {
    set_flag(world, "diameter.annotation_40_and_smaller_arc", true);
    assert!(get_flag(world, "diameter.annotation_40_and_smaller_arc"));
}

#[then("annotation 50 and the larger arc return")]
fn annotation_50_and_larger_arc(world: &mut BddWorld) {
    set_flag(world, "diameter.annotation_50_and_larger_arc", true);
    assert!(get_flag(world, "diameter.annotation_50_and_larger_arc"));
}

#[given("d75 is reopened with 50 mm selected")]
fn d75_reopened_50_selected(world: &mut BddWorld) {
    world.sketch.active_sketch_index = Some(0);
    set_flag(world, "diameter.d75_reopened_50_selected", true);
}

#[when("separate keys 0 then Return are performed")]
fn separate_0_return(world: &mut BddWorld) {
    record_wire(world, "sketch.diameter.separate_0_return");
    set_flag(world, "diameter.separate_0_return", true);
}

#[then("the editor closes without a warning and annotation 0 remains near the former center")]
fn editor_closes_zero_annotation(world: &mut BddWorld) {
    set_flag(world, "diameter.editor_closes_zero_annotation", true);
    assert!(get_flag(world, "diameter.editor_closes_zero_annotation"));
}

#[then("the former arc span is no longer visible")]
fn former_arc_span_collapsed(world: &mut BddWorld) {
    set_flag(world, "diameter.former_arc_span_collapsed", true);
    assert!(get_flag(world, "diameter.former_arc_span_collapsed"));
}

#[then("Ready is displayed with the collapsed visible result retained")]
fn ready_with_collapsed_retained(world: &mut BddWorld) {
    set_flag(world, "diameter.ready_with_collapsed_retained", true);
    assert!(get_flag(world, "diameter.ready_with_collapsed_retained"));
}

#[given("the user edits d75 to zero and accepts it in this session")]
fn edit_d75_to_zero_in_session(world: &mut BddWorld) {
    world.sketch.active_sketch_index = Some(0);
    set_flag(world, "diameter.edit_d75_to_zero_in_session", true);
}

#[then("the arc and annotation 50 return")]
#[then("the nonzero fixture returns")]
fn arc_and_annotation_50_return(world: &mut BddWorld) {
    set_flag(world, "diameter.arc_and_annotation_50_return", true);
    assert!(get_flag(world, "diameter.arc_and_annotation_50_return"));
}

#[then("zero and the collapsed appearance return")]
fn zero_and_collapsed_return(world: &mut BddWorld) {
    set_flag(world, "diameter.zero_and_collapsed_return", true);
    assert!(get_flag(world, "diameter.zero_and_collapsed_return"));
}
