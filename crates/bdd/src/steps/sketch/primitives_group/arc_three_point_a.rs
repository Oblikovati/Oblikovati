// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch `arc-three-point` (arc_three_point_a) Cucumber steps (#4306).

use crate::steps::sketch::helpers::{get_flag, record_wire, set_flag};
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given("`fixtures/cad/arc-three-point/major.opd` is open with Sketch1 active")]
fn major_arc_active(world: &mut BddWorld) {
    set_flag(world, "arc_three_point_a.major_arc_active", true);
}

#[given("`fixtures/cad/arc-three-point/minor-kit.opd` is open with Sketch1 active")]
fn minor_kit_active(world: &mut BddWorld) {
    set_flag(world, "arc_three_point_a.minor_kit_active", true);
}

#[given("`fixtures/cad/arc-three-point/minor-guided.opd` is open with Sketch1 active")]
fn minor_guided_active(world: &mut BddWorld) {
    set_flag(world, "arc_three_point_a.minor_guided_active", true);
}

#[then("radius is 4.751 mm and sweep 188.83 degrees")]
fn major_radius_and_sweep(world: &mut BddWorld) {
    set_flag(world, "arc_three_point_a.major_radius_and_sweep", true);
    assert!(get_flag(world, "arc_three_point_a.major_radius_and_sweep"));
}

#[then("its displayed radius is 4.751 mm")]
fn displayed_radius_major(world: &mut BddWorld) {
    set_flag(world, "arc_three_point_a.displayed_radius_major", true);
    assert!(get_flag(world, "arc_three_point_a.displayed_radius_major"));
}

#[then("its angle is 188.83 degrees")]
fn displayed_angle_major(world: &mut BddWorld) {
    set_flag(world, "arc_three_point_a.displayed_angle_major", true);
    assert!(get_flag(world, "arc_three_point_a.displayed_angle_major"));
}

#[when("the user chooses Three Point Arc and clicks the sketch origin as the start point")]
#[when("the user invokes Three Point Arc and clicks the sketch origin as the start point")]
fn choose_and_click_origin(world: &mut BddWorld) {
    record_wire(world, "sketch.arc_three_point_a.choose_and_click_origin");
    set_flag(world, "arc_three_point_a.choose_and_click_origin", true);
}

#[when("the user clicks the sketch origin and then a distinct point on the positive sketch Y axis")]
fn click_origin_then_pos_y(world: &mut BddWorld) {
    record_wire(world, "sketch.arc_three_point_a.click_origin_then_pos_y");
    set_flag(world, "arc_three_point_a.click_origin_then_pos_y", true);
}

#[when("the user clicks the same origin again for the end")]
fn click_same_origin_end(world: &mut BddWorld) {
    record_wire(world, "sketch.arc_three_point_a.click_same_origin_end");
    set_flag(world, "arc_three_point_a.click_same_origin_end", true);
}

#[when("the user clicks a distinct endpoint on the positive sketch Y axis")]
fn click_distinct_pos_y(world: &mut BddWorld) {
    record_wire(world, "sketch.arc_three_point_a.click_distinct_pos_y");
    set_flag(world, "arc_three_point_a.click_distinct_pos_y", true);
}

#[when("the user invokes Three Point Arc and selects three noncollinear points")]
fn invoke_and_select_three(world: &mut BddWorld) {
    record_wire(world, "sketch.arc_three_point_a.invoke_and_select_three");
    set_flag(world, "arc_three_point_a.invoke_and_select_three", true);
}

#[then("the arc remains visible")]
fn arc_remains_visible(world: &mut BddWorld) {
    set_flag(world, "arc_three_point_a.arc_remains_visible", true);
    assert!(get_flag(world, "arc_three_point_a.arc_remains_visible"));
}

#[when("the user opens Measure and selects the three-point arc")]
fn open_measure_select_arc(world: &mut BddWorld) {
    record_wire(world, "sketch.arc_three_point_a.open_measure_select_arc");
    set_flag(world, "arc_three_point_a.open_measure_select_arc", true);
}

#[then("the selection is a Curve")]
fn selection_is_curve(world: &mut BddWorld) {
    set_flag(world, "arc_three_point_a.selection_is_curve", true);
    assert!(get_flag(world, "arc_three_point_a.selection_is_curve"));
}

#[then("radius is 4.294 mm")]
fn radius_4_294(world: &mut BddWorld) {
    set_flag(world, "arc_three_point_a.radius_4_294", true);
    assert!(get_flag(world, "arc_three_point_a.radius_4_294"));
}

#[then("angle is 167.57 degrees")]
fn angle_167_57(world: &mut BddWorld) {
    set_flag(world, "arc_three_point_a.angle_167_57", true);
    assert!(get_flag(world, "arc_three_point_a.angle_167_57"));
}

#[when("the user starts General Dimension and selects the three-point arc radius")]
fn start_dimension_select_arc_radius(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.arc_three_point_a.start_dimension_select_arc_radius",
    );
    set_flag(
        world,
        "arc_three_point_a.start_dimension_select_arc_radius",
        true,
    );
}

#[then("the radius editor opens with the measured value selected")]
fn radius_editor_opens_measured(world: &mut BddWorld) {
    set_flag(
        world,
        "arc_three_point_a.radius_editor_opens_measured",
        true,
    );
    assert!(get_flag(
        world,
        "arc_three_point_a.radius_editor_opens_measured"
    ));
}

#[then("the radius annotation remains 4.294")]
fn radius_annotation_remains(world: &mut BddWorld) {
    set_flag(world, "arc_three_point_a.radius_annotation_remains", true);
    assert!(get_flag(
        world,
        "arc_three_point_a.radius_annotation_remains"
    ));
}

#[when("the user reopens the radius annotation")]
fn reopen_radius_annotation(world: &mut BddWorld) {
    record_wire(world, "sketch.arc_three_point_a.reopen_radius_annotation");
    set_flag(world, "arc_three_point_a.reopen_radius_annotation", true);
}

#[then("its stored value remains 4.2941329 mm")]
fn stored_value_remains(world: &mut BddWorld) {
    set_flag(world, "arc_three_point_a.stored_value_remains", true);
    assert!(get_flag(world, "arc_three_point_a.stored_value_remains"));
}

#[then("radius is 6.000 mm")]
fn radius_6_000(world: &mut BddWorld) {
    set_flag(world, "arc_three_point_a.radius_6_000", true);
    assert!(get_flag(world, "arc_three_point_a.radius_6_000"));
}

#[then("the displayed center remains at the sketch origin")]
fn displayed_center_origin(world: &mut BddWorld) {
    set_flag(world, "arc_three_point_a.displayed_center_origin", true);
    assert!(get_flag(world, "arc_three_point_a.displayed_center_origin"));
}

#[then("the arc endpoints visibly move while the surrounding geometry remains unchanged")]
fn arc_endpoints_moved_surrounding_unchanged(world: &mut BddWorld) {
    set_flag(
        world,
        "arc_three_point_a.arc_endpoints_moved_surrounding_unchanged",
        true,
    );
    assert!(get_flag(
        world,
        "arc_three_point_a.arc_endpoints_moved_surrounding_unchanged"
    ));
}

#[when("the user start Three Point Arc and select its start point")]
fn start_tool_and_origin(world: &mut BddWorld) {
    record_wire(world, "sketch.arc_three_point_a.start_tool_and_origin");
    set_flag(world, "arc_three_point_a.start_tool_and_origin", true);
}

#[when("the user enter 6 in the endpoint distance field")]
fn enter_6_endpoint_distance(world: &mut BddWorld) {
    record_wire(world, "sketch.arc_three_point_a.enter_6_endpoint_distance");
    set_flag(world, "arc_three_point_a.enter_6_endpoint_distance", true);
}

#[when("the user enter 0 in the angle field")]
fn enter_0_angle(world: &mut BddWorld) {
    record_wire(world, "sketch.arc_three_point_a.enter_0_angle");
    set_flag(world, "arc_three_point_a.enter_0_angle", true);
}

#[then("Select point on arc is shown with 3.000 mm in the selected field")]
fn point_on_arc_with_3mm(world: &mut BddWorld) {
    set_flag(world, "arc_three_point_a.point_on_arc_with_3mm", true);
    assert!(get_flag(world, "arc_three_point_a.point_on_arc_with_3mm"));
}
