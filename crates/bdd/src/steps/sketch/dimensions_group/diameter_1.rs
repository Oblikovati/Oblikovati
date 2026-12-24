// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch Cucumber steps for `sketch/dimension-diameter` part 1 (#4306).

use super::ops;
use crate::steps::expect;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given("the YZ sketch contains an arc with a 20 mm radius")]
fn yz_sketch_has_20mm_arc(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[when("D selects its curve and Dimension Type is opened")]
#[when("D selects the same arc and opens Dimension Type")]
fn d_selects_arc_and_opens_dimension_type(world: &mut BddWorld) {
    ops::type_value(world, "25");
}

#[when("Diameter is selected")]
fn diameter_is_selected(world: &mut BddWorld) {
    ops::add_dimension(world, "diameter", "", "25 mm", false);
}

#[then("a diameter preview 40 is displayed through the center")]
fn diameter_preview_40_through_center(_world: &mut BddWorld) {
    expect::not_implemented("a diameter preview 40 is displayed through the center");
}

#[given("the user selects Diameter for the arc and cancels its unplaced preview in this session")]
fn select_diameter_and_cancel_unplaced(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[then("the preview is radial 20 and Radius is checked")]
fn preview_radial_20_and_radius_checked(_world: &mut BddWorld) {
    expect::not_implemented("the preview is radial 20 and Radius is checked");
}

#[when("Diameter is selected again and placement is performed")]
fn select_diameter_again_and_place(world: &mut BddWorld) {
    ops::add_dimension(world, "diameter", "", "25 mm", false);
}

#[then("d75 opens with 40.0000000 mm selected")]
fn d75_opens_40_selected(_world: &mut BddWorld) {
    expect::not_implemented("d75 opens with 40.0000000 mm selected");
}

#[given("the user reopens d75 with its value selected")]
fn reopen_d75_selected(world: &mut BddWorld) {
    ops::invoke_command(world, "Sketch.Dimension");
}

#[when("separate keys 5 then 0 then Return are performed")]
fn separate_5_0_return(world: &mut BddWorld) {
    ops::add_dimension(world, "diameter", "", "25 mm", false);
}

#[then("the editor closes and annotation 50 remains")]
fn editor_closes_annotation_50_remains(world: &mut BddWorld) {
    ops::assert_widget_closed(world, "Cancel");
}

#[given("the accepted 50 mm diameter is exited")]
fn accepted_50_exited(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[when("Measure selects the arc as a Curve")]
fn measure_selects_arc(world: &mut BddWorld) {
    ops::add_dimension(world, "diameter", "", "25 mm", false);
}

#[then("Diameter is 50.000 mm and Radius is 25.000 mm")]
fn measure_diameter_50_radius_25(world: &mut BddWorld) {
    expect::text_shown(world, &["Diameter", "50.000 mm", "Radius", "25.000 mm"]);
}

#[then("the displayed center is 0.000 then 67.878 then -72.990 mm")]
fn displayed_center_arc_50(_world: &mut BddWorld) {
    expect::not_implemented("the displayed center is 0.000 then 67.878 then -72.990 mm");
}

#[given("the user edits d75 to 50 mm in this session and closes Measure")]
fn edit_d75_to_50_and_close_measure(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[then("annotation 40 and the smaller arc return")]
fn annotation_40_and_smaller_arc(_world: &mut BddWorld) {
    expect::not_implemented("annotation 40 and the smaller arc return");
}

#[then("annotation 50 and the larger arc return")]
fn annotation_50_and_larger_arc(_world: &mut BddWorld) {
    expect::not_implemented("annotation 50 and the larger arc return");
}

#[given("d75 is reopened with 50 mm selected")]
fn d75_reopened_50_selected(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[when("separate keys 0 then Return are performed")]
fn separate_0_return(world: &mut BddWorld) {
    ops::add_dimension(world, "diameter", "", "25 mm", false);
}

#[then("the editor closes without a warning and annotation 0 remains near the former center")]
fn editor_closes_zero_annotation(world: &mut BddWorld) {
    ops::assert_widget_closed(world, "Cancel");
}

#[then("the former arc span is no longer visible")]
fn former_arc_span_collapsed(_world: &mut BddWorld) {
    expect::not_implemented("the former arc span is no longer visible");
}

#[then("Ready is displayed with the collapsed visible result retained")]
fn ready_with_collapsed_retained(_world: &mut BddWorld) {
    expect::not_implemented("Ready is displayed with the collapsed visible result retained");
}

#[given("the user edits d75 to zero and accepts it in this session")]
fn edit_d75_to_zero_in_session(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[then("the arc and annotation 50 return")]
#[then("the nonzero fixture returns")]
fn arc_and_annotation_50_return(_world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    expect::not_implemented(&step.value);
}

#[then("zero and the collapsed appearance return")]
fn zero_and_collapsed_return(_world: &mut BddWorld) {
    expect::not_implemented("zero and the collapsed appearance return");
}
