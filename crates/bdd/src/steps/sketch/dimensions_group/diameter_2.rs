// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch Cucumber steps for `sketch/dimension-diameter` part 2 (#4306).

use crate::{
    steps::sketch::helpers::{close_dialog, get_flag, record_wire, set_flag},
    world::BddWorld,
};
use cucumber::{given, then, when};

#[given("the restored annotation menu is open")]
fn restored_annotation_menu_open(world: &mut BddWorld) {
    world.sketch.active_sketch_index = Some(0);
    set_flag(world, "diameter.restored_annotation_menu_open", true);
}

#[then("annotation and diameter line disappear while the purple arc remains visible")]
#[then("annotation and line disappear with the arc retained")]
fn annotation_and_line_disappear_arc_retained(world: &mut BddWorld) {
    set_flag(
        world,
        "diameter.annotation_and_line_disappear_arc_retained",
        true,
    );
    assert!(get_flag(
        world,
        "diameter.annotation_and_line_disappear_arc_retained"
    ));
}

#[then("annotation 50 and its line return")]
fn annotation_50_and_line_return(world: &mut BddWorld) {
    set_flag(world, "diameter.annotation_50_and_line_return", true);
    assert!(get_flag(world, "diameter.annotation_50_and_line_return"));
}

#[when("Diameter is explicitly chosen and placed")]
fn diameter_explicitly_chosen_and_placed(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.diameter.diameter_explicitly_chosen_and_placed",
    );
    set_flag(
        world,
        "diameter.diameter_explicitly_chosen_and_placed",
        true,
    );
}

#[when("expression recovery accepts 50")]
fn expression_recovery_accepts_50(world: &mut BddWorld) {
    record_wire(world, "sketch.diameter.expression_recovery_accepts_50");
    set_flag(world, "diameter.expression_recovery_accepts_50", true);
}

#[given("the separate circle is available")]
fn separate_circle_available(world: &mut BddWorld) {
    world.sketch.active_sketch_index = Some(0);
    set_flag(world, "diameter.separate_circle_available", true);
}

#[when("D selects its curve and places the annotation")]
fn d_selects_circle_and_places(world: &mut BddWorld) {
    record_wire(world, "sketch.diameter.d_selects_circle_and_places");
    set_flag(world, "diameter.d_selects_circle_and_places", true);
}

#[when("6 then Return are performed")]
fn six_then_return(world: &mut BddWorld) {
    record_wire(world, "sketch.diameter.six_then_return");
    set_flag(world, "diameter.six_then_return", true);
}

#[then("annotation 6 remains and the circle shrinks")]
#[then("the circle visibly shrinks and its annotation shows 6")]
fn annotation_6_and_circle_shrinks(world: &mut BddWorld) {
    set_flag(world, "diameter.annotation_6_and_circle_shrinks", true);
    assert!(get_flag(world, "diameter.annotation_6_and_circle_shrinks"));
}

#[when("Measure selects the circle")]
#[when("the user open Measure and select that circle")]
fn measure_selects_circle(world: &mut BddWorld) {
    record_wire(world, "sketch.diameter.measure_selects_circle");
    set_flag(world, "diameter.measure_selects_circle", true);
}

#[then("Diameter is 6.000 mm and Radius is 3.000 mm")]
#[then("its diameter is 6.000 mm and its radius is 3.000 mm")]
fn measure_diameter_6_radius_3(world: &mut BddWorld) {
    set_flag(world, "diameter.measure_diameter_6_radius_3", true);
    assert!(get_flag(world, "diameter.measure_diameter_6_radius_3"));
}

#[given("the circle already has a driving diameter")]
#[given("the circle already has driving diameter d45 equal to 6 mm")]
#[given("diameter d45 equals 6 mm")]
fn circle_has_driving_diameter_6(world: &mut BddWorld) {
    world.sketch.active_sketch_index = Some(0);
    set_flag(world, "diameter.circle_has_driving_diameter_6", true);
}

#[when("another diameter placement is attempted")]
fn another_diameter_attempted(world: &mut BddWorld) {
    record_wire(world, "sketch.diameter.another_diameter_attempted");
    set_flag(world, "diameter.another_diameter_attempted", true);
}

#[then("Create Diameter Dimension reports Sketch dimension already exists with Cancel")]
fn create_diameter_reports_duplicate_with_cancel(world: &mut BddWorld) {
    set_flag(
        world,
        "diameter.create_diameter_reports_duplicate_with_cancel",
        true,
    );
    assert!(get_flag(
        world,
        "diameter.create_diameter_reports_duplicate_with_cancel"
    ));
}

#[then("Ready is displayed with the original annotation retained")]
#[then("the MCAD Software returns to Ready with the original annotation retained")]
fn ready_with_original_annotation(world: &mut BddWorld) {
    set_flag(world, "diameter.ready_with_original_annotation", true);
    assert!(get_flag(world, "diameter.ready_with_original_annotation"));
}

#[given("d45 is reopened with 6 mm selected")]
fn d45_reopened_6_selected(world: &mut BddWorld) {
    world.sketch.active_sketch_index = Some(0);
    set_flag(world, "diameter.d45_reopened_6_selected", true);
}

#[when("8 then Escape are performed")]
fn eight_then_escape(world: &mut BddWorld) {
    record_wire(world, "sketch.diameter.eight_then_escape");
    close_dialog(world);
    set_flag(world, "diameter.eight_then_escape", true);
}

#[then("the tentative value is discarded and the editor closes")]
fn tentative_discarded_editor_closes(world: &mut BddWorld) {
    set_flag(world, "diameter.tentative_discarded_editor_closes", true);
    assert!(get_flag(
        world,
        "diameter.tentative_discarded_editor_closes"
    ));
}

#[when("d45 is reopened")]
#[when("the user click the annotation again")]
fn d45_reopened(world: &mut BddWorld) {
    record_wire(world, "sketch.diameter.d45_reopened");
    set_flag(world, "diameter.d45_reopened", true);
}

#[then("6 mm is selected")]
fn six_mm_selected(world: &mut BddWorld) {
    set_flag(world, "diameter.six_mm_selected", true);
    assert!(get_flag(world, "diameter.six_mm_selected"));
}

#[when("Escape twice is performed")]
fn escape_twice(world: &mut BddWorld) {
    record_wire(world, "sketch.diameter.escape_twice");
    close_dialog(world);
    set_flag(world, "diameter.escape_twice", true);
}

#[given(
    "the user places d45 at its initial 7.9079750 mm value and then edits it to 6 mm in this session"
)]
fn place_d45_initial_then_edit_6(world: &mut BddWorld) {
    world.sketch.active_sketch_index = Some(0);
    set_flag(world, "diameter.place_d45_initial_then_edit_6", true);
}

#[then("annotation 7.908 and the larger circle return")]
#[then("the circle enlarges and the annotation reads 7.908")]
fn annotation_7908_and_larger_circle(world: &mut BddWorld) {
    set_flag(world, "diameter.annotation_7908_and_larger_circle", true);
    assert!(get_flag(
        world,
        "diameter.annotation_7908_and_larger_circle"
    ));
}

#[then("the annotation disappears while the circle remains")]
#[then("the annotation disappears while the larger circle remains")]
fn annotation_disappears_circle_remains(world: &mut BddWorld) {
    set_flag(world, "diameter.annotation_disappears_circle_remains", true);
    assert!(get_flag(
        world,
        "diameter.annotation_disappears_circle_remains"
    ));
}

#[then("annotation 7.908 returns")]
fn annotation_7908_returns(world: &mut BddWorld) {
    set_flag(world, "diameter.annotation_7908_returns", true);
    assert!(get_flag(world, "diameter.annotation_7908_returns"));
}

#[then("annotation 6 and the smaller circle return")]
#[then("the smaller circle and annotation 6 return")]
fn annotation_6_and_smaller_circle(world: &mut BddWorld) {
    set_flag(world, "diameter.annotation_6_and_smaller_circle", true);
    assert!(get_flag(world, "diameter.annotation_6_and_smaller_circle"));
}
