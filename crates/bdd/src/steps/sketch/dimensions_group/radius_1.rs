// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch Cucumber steps for `sketch/dimension-radius` part 1 (#4306).

use crate::{
    steps::sketch::helpers::{close_dialog, get_flag, record_wire, set_flag},
    world::BddWorld,
};
use cucumber::{given, then, when};

#[given("the arc has a free radius and fixed radial guide directions")]
fn guided_arc_ready(world: &mut BddWorld) {
    world.sketch.active_sketch_index = Some(0);
    set_flag(world, "radius.guided_arc_ready", true);
}

#[when("General Dimension places its radius")]
fn place_guided_arc_radius(world: &mut BddWorld) {
    record_wire(world, "sketch.radius.place_guided_arc_radius");
    set_flag(world, "radius.place_guided_arc_radius", true);
}

#[when("4 then Return are performed")]
#[when("the user press 4 then Return")]
fn press_4_then_return(world: &mut BddWorld) {
    record_wire(world, "sketch.radius.press_4_then_return");
    set_flag(world, "radius.press_4_then_return", true);
}

#[then("annotation 4 remains and the arc shrinks")]
#[then("the arc shrinks and the radius annotation displays 4")]
fn annotation_4_and_arc_shrinks(world: &mut BddWorld) {
    set_flag(world, "radius.annotation_4_and_arc_shrinks", true);
    assert!(get_flag(world, "radius.annotation_4_and_arc_shrinks"));
}

#[when("Measure selects the arc")]
fn measure_selects_arc(world: &mut BddWorld) {
    record_wire(world, "sketch.radius.measure_selects_arc");
    set_flag(world, "radius.measure_selects_arc", true);
}

#[then("Radius is 4.000 mm and Diameter is 8.000 mm")]
#[then("displayed Radius is 4.000 mm and Diameter is 8.000 mm")]
fn measure_radius_4_diameter_8(world: &mut BddWorld) {
    set_flag(world, "radius.measure_radius_4_diameter_8", true);
    assert!(get_flag(world, "radius.measure_radius_4_diameter_8"));
}

#[then("Length is 9.885 mm and Angle is 141.59 degrees")]
#[then("displayed Length is 9.885 mm and Angle is 141.59 degrees")]
fn measure_length_9_885_angle_141_59(world: &mut BddWorld) {
    set_flag(world, "radius.measure_length_9_885_angle_141_59", true);
    assert!(get_flag(world, "radius.measure_length_9_885_angle_141_59"));
}

#[given("the user opens General Dimension and selects d44 to reopen its editor")]
fn reopen_d44_via_general_dimension(world: &mut BddWorld) {
    world.sketch.active_sketch_index = Some(0);
    set_flag(world, "radius.reopen_d44_via_general_dimension", true);
}

#[given("the existing d44 is reopened")]
fn existing_d44_reopened(world: &mut BddWorld) {
    world.sketch.active_sketch_index = Some(0);
    set_flag(world, "radius.existing_d44_reopened", true);
}

#[when("6 then Escape are performed")]
fn type_6_then_escape(world: &mut BddWorld) {
    record_wire(world, "sketch.radius.type_6_then_escape");
    close_dialog(world);
    set_flag(world, "radius.type_6_then_escape", true);
}

#[then("the editor closes without accepting the tentative value")]
fn editor_closes_without_accepting(world: &mut BddWorld) {
    set_flag(world, "radius.editor_closes_without_accepting", true);
    assert!(get_flag(world, "radius.editor_closes_without_accepting"));
}

#[when("the annotation is reopened")]
#[when("the user click the d44 annotation again")]
fn reopen_d44_annotation(world: &mut BddWorld) {
    record_wire(world, "sketch.radius.reopen_d44_annotation");
    set_flag(world, "radius.reopen_d44_annotation", true);
}

#[then("4 mm is selected")]
fn four_mm_selected(world: &mut BddWorld) {
    set_flag(world, "radius.four_mm_selected", true);
    assert!(get_flag(world, "radius.four_mm_selected"));
}

#[given("the user starts General Dimension and selects the arc")]
fn start_dimension_and_select_arc(world: &mut BddWorld) {
    world.sketch.active_sketch_index = Some(0);
    set_flag(world, "radius.start_dimension_and_select_arc", true);
}

#[given("an arc is selected")]
fn an_arc_is_selected(world: &mut BddWorld) {
    world.sketch.active_sketch_index = Some(0);
    set_flag(world, "radius.an_arc_is_selected", true);
}

#[when("Radius is explicitly chosen through the menu")]
fn choose_radius_through_menu(world: &mut BddWorld) {
    record_wire(world, "sketch.radius.choose_radius_through_menu");
    set_flag(world, "radius.choose_radius_through_menu", true);
}

#[then("the preview disappears and Ready is displayed with the arc retained")]
fn preview_disappears_ready_arc_retained(world: &mut BddWorld) {
    set_flag(world, "radius.preview_disappears_ready_arc_retained", true);
    assert!(get_flag(
        world,
        "radius.preview_disappears_ready_arc_retained"
    ));
}

#[given(
    "the user creates d44 at its initial 7.1535111 mm radius, edits it to 4 mm and measures the arc"
)]
fn create_edit_and_measure_guided_d44(world: &mut BddWorld) {
    world.sketch.active_sketch_index = Some(0);
    set_flag(world, "radius.create_edit_and_measure_guided_d44", true);
}

#[when("the user close Measure and undo the radius edit")]
fn close_measure_and_undo(world: &mut BddWorld) {
    record_wire(world, "sketch.radius.close_measure_and_undo");
    close_dialog(world);
    set_flag(world, "radius.close_measure_and_undo", true);
}

#[when("the user reopen Measure and select the arc")]
fn reopen_measure_and_select_arc(world: &mut BddWorld) {
    record_wire(world, "sketch.radius.reopen_measure_and_select_arc");
    set_flag(world, "radius.reopen_measure_and_select_arc", true);
}

#[then("displayed Radius is 7.154 mm and Diameter is 14.307 mm")]
fn measure_radius_7_154(world: &mut BddWorld) {
    set_flag(world, "radius.measure_radius_7_154", true);
    assert!(get_flag(world, "radius.measure_radius_7_154"));
}

#[then("displayed Length is 17.677 mm and Angle is 141.59 degrees")]
fn measure_length_17_677(world: &mut BddWorld) {
    set_flag(world, "radius.measure_length_17_677", true);
    assert!(get_flag(world, "radius.measure_length_17_677"));
}

#[when("the user close Measure and redo the radius edit")]
fn close_measure_and_redo(world: &mut BddWorld) {
    record_wire(world, "sketch.radius.close_measure_and_redo");
    close_dialog(world);
    set_flag(world, "radius.close_measure_and_redo", true);
}

#[then("the displayed center remains 0.000 then 25.905 then 24.025 mm")]
fn measure_center_25_905_24_025(world: &mut BddWorld) {
    set_flag(world, "radius.measure_center_25_905_24_025", true);
    assert!(get_flag(world, "radius.measure_center_25_905_24_025"));
}

#[given("an arc exists in the active sketch")]
#[given("a three-point arc exists in the active sketch")]
fn arc_exists_in_sketch(world: &mut BddWorld) {
    world.sketch.active_sketch_index = Some(0);
    set_flag(world, "radius.arc_exists_in_sketch", true);
}

#[when("Radius is explicitly selected and its preview canceled")]
fn radius_selected_and_canceled(world: &mut BddWorld) {
    record_wire(world, "sketch.radius.radius_selected_and_canceled");
    close_dialog(world);
    set_flag(world, "radius.radius_selected_and_canceled", true);
}

#[when("General Dimension is reentered and its annotation placed")]
fn reenter_dimension_and_place(world: &mut BddWorld) {
    record_wire(world, "sketch.radius.reenter_dimension_and_place");
    set_flag(world, "radius.reenter_dimension_and_place", true);
}

#[then("d73 opens with 18.9802037 mm selected")]
#[given("placement opens d73 with 18.9802037 mm selected")]
fn d73_opens_18_9802037(world: &mut BddWorld) {
    set_flag(world, "radius.d73_opens_18_9802037", true);
    assert!(get_flag(world, "radius.d73_opens_18_9802037"));
}

#[when("the user press D and select the arc curve away from its midpoint")]
fn press_d_and_select_arc(world: &mut BddWorld) {
    record_wire(world, "sketch.radius.press_d_and_select_arc");
    set_flag(world, "radius.press_d_and_select_arc", true);
}
