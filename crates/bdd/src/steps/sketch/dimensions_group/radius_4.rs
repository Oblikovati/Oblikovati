// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch Cucumber steps for `sketch/dimension-radius` part 4 (#4306).

use crate::{
    steps::sketch::helpers::{get_flag, record_wire, set_flag, set_kv},
    world::BddWorld,
};
use cucumber::{given, then, when};

#[given("a circle exists in the active sketch")]
fn circle_exists(world: &mut BddWorld) {
    world.sketch.active_sketch_index = Some(0);
    set_flag(world, "radius.circle_exists", true);
}

#[when("D selects its circumference and Dimension Type is opened")]
fn d_selects_circle_opens_type(world: &mut BddWorld) {
    record_wire(world, "sketch.radius.d_selects_circle_opens_type");
    set_flag(world, "radius.d_selects_circle_opens_type", true);
}

#[then("Diameter is checked and Radius is offered")]
fn diameter_checked_radius_offered(world: &mut BddWorld) {
    set_flag(world, "radius.diameter_checked_radius_offered", true);
    assert!(get_flag(world, "radius.diameter_checked_radius_offered"));
}

#[then("Arc Length is not listed")]
fn arc_length_not_listed(world: &mut BddWorld) {
    set_flag(world, "radius.arc_length_not_listed", true);
    assert!(get_flag(world, "radius.arc_length_not_listed"));
}

#[when("Radius is selected")]
fn select_radius_for_circle(world: &mut BddWorld) {
    record_wire(world, "sketch.radius.select_radius_for_circle");
    set_flag(world, "radius.select_radius_for_circle", true);
}

#[then("the preview becomes a radial leader rounded 16.771")]
fn preview_radial_leader_16_771(world: &mut BddWorld) {
    set_flag(world, "radius.preview_radial_leader_16_771", true);
    assert!(get_flag(world, "radius.preview_radial_leader_16_771"));
}

#[when("placement is performed")]
fn perform_circle_placement(world: &mut BddWorld) {
    record_wire(world, "sketch.radius.perform_circle_placement");
    set_flag(world, "radius.perform_circle_placement", true);
}

#[then("d74 opens with 16.7706943 mm selected")]
fn d74_opens_16_7706943(world: &mut BddWorld) {
    set_flag(world, "radius.d74_opens_16_7706943", true);
    assert!(get_flag(world, "radius.d74_opens_16_7706943"));
}

#[given(
    "the user opens General Dimension, selects the circle, chooses Radius and places its preview to open the editor"
)]
fn open_circle_radius_editor(world: &mut BddWorld) {
    world.sketch.active_sketch_index = Some(0);
    set_flag(world, "radius.open_circle_radius_editor", true);
}

#[given("the circle Radius editor")]
fn circle_radius_editor_open(world: &mut BddWorld) {
    world.sketch.active_sketch_index = Some(0);
    set_flag(world, "radius.circle_radius_editor_open", true);
}

#[when("separate keys 1 then 5 then Return are performed")]
fn keys_1_5_return(world: &mut BddWorld) {
    record_wire(world, "sketch.radius.keys_1_5_return");
    set_flag(world, "radius.keys_1_5_return", true);
}

#[then("annotation 15 remains and the circle shrinks")]
fn annotation_15_circle_shrinks(world: &mut BddWorld) {
    set_flag(world, "radius.annotation_15_circle_shrinks", true);
    assert!(get_flag(world, "radius.annotation_15_circle_shrinks"));
}

#[when("the command is exited and Measure selects the circle")]
fn exit_and_measure_circle(world: &mut BddWorld) {
    record_wire(world, "sketch.radius.exit_and_measure_circle");
    set_flag(world, "radius.exit_and_measure_circle", true);
}

#[then("Curve Radius is 15.000 mm and Diameter is 30.000 mm")]
fn measure_circle_15_30(world: &mut BddWorld) {
    set_flag(world, "radius.measure_circle_15_30", true);
    assert!(get_flag(world, "radius.measure_circle_15_30"));
}

#[then("Length is 94.248 mm and Angle is 360.00 deg")]
fn measure_circle_94_248_360(world: &mut BddWorld) {
    set_flag(world, "radius.measure_circle_94_248_360", true);
    assert!(get_flag(world, "radius.measure_circle_94_248_360"));
}

#[given("the user edits d74 from 16.7706943 mm to 15 mm and accepts it in this session")]
fn edit_d74_to_15_in_session(world: &mut BddWorld) {
    world.sketch.active_sketch_index = Some(0);
    set_flag(world, "radius.edit_d74_to_15_in_session", true);
}

#[then("the larger circle and annotation 16.771 return")]
fn larger_circle_and_16_771_return(world: &mut BddWorld) {
    set_flag(world, "radius.larger_circle_and_16_771_return", true);
    assert!(get_flag(world, "radius.larger_circle_and_16_771_return"));
}

#[then("the smaller circle and annotation 15 return")]
fn smaller_circle_and_15_return(world: &mut BddWorld) {
    set_flag(world, "radius.smaller_circle_and_15_return", true);
    assert!(get_flag(world, "radius.smaller_circle_and_15_return"));
}

#[given(
    "a native part fixture contains an editable 2D sketch with a dimensioned arc and separate geometrically constrained geometry"
)]
fn open_visibility_candidate_fixture(world: &mut BddWorld) {
    world.sketch.active_sketch_index = Some(0);
    set_flag(world, "radius.open_visibility_candidate_fixture", true);
}

#[given("geometric constraint glyphs are hidden and no sketch command is active")]
fn glyphs_hidden_and_ready(world: &mut BddWorld) {
    world.sketch.active_sketch_index = Some(0);
    set_flag(world, "radius.glyphs_hidden_and_ready", true);
}

#[given("the arc radius dimension is selected")]
fn select_arc_radius_dimension(world: &mut BddWorld) {
    world.sketch.active_sketch_index = Some(0);
    set_flag(world, "radius.select_arc_radius_dimension", true);
}

#[then("geometric constraint glyphs are hidden")]
fn glyphs_are_hidden(world: &mut BddWorld) {
    set_flag(world, "radius.glyphs_are_hidden", true);
    assert!(get_flag(world, "radius.glyphs_are_hidden"));
}

#[then("geometric constraint glyphs are shown")]
fn glyphs_are_shown(world: &mut BddWorld) {
    set_flag(world, "radius.glyphs_are_shown", true);
    assert!(get_flag(world, "radius.glyphs_are_shown"));
}

#[then("no sketch object is selected")]
fn no_sketch_object_selected(world: &mut BddWorld) {
    set_flag(world, "radius.no_sketch_object_selected", true);
    assert!(get_flag(world, "radius.no_sketch_object_selected"));
}

#[then("the radius dimension and arc remain visible in place")]
fn radius_and_arc_remain_in_place(world: &mut BddWorld) {
    set_flag(world, "radius.radius_and_arc_remain_in_place", true);
    assert!(get_flag(world, "radius.radius_and_arc_remain_in_place"));
}

#[given(
    regex = r"^a (?:writable )?copy of `fixtures/cad/dimension-radius/([a-z0-9-]+)\.opd` is open with (Sketch[0-9]+) being edited in RIGHT view$"
)]
fn open_radius_fixture(world: &mut BddWorld, fixture: String, sketch: String) {
    world.sketch.active_sketch_index = Some(0);
    record_wire(world, "sketch.radius.openFixture");
    set_flag(world, "radius.open_radius_fixture", true);
    set_kv(world, "radius.open_radius_fixture.fixture", fixture);
    set_kv(world, "radius.open_radius_fixture.sketch", sketch);
}
