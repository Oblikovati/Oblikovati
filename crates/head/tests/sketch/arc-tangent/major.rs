// SPDX-License-Identifier: GPL-2.0-only
//! Scenarios 07-09 of `features/sketch/arc-tangent`: major continuation, measurement, and radius edits.
use super::*;

#[when("the user selects Tangent Arc and selects the source arc's right endpoint")]
fn select_major_source_arc_endpoint(world: &mut ApplicationWorld) {
    select_tangent_arc(world);
    let right = source_arc_right_endpoint(world);
    let pixel = world.sketch_pixel_of(right);
    world.sketch_click(pixel);
}

#[then("the command requests an end point")]
fn command_requests_end_point(world: &mut ApplicationWorld) {
    world.expect_status("Select end point");
}

#[when("the user selects the free target point at (-7.525, -12.417) mm")]
fn select_major_target_point(world: &mut ApplicationWorld) {
    let pixel = world.sketch_pixel_of(mm_point(-7.525, -12.417));
    world.hover([pixel[0] - 80, pixel[1] - 80]);
    world.hover(pixel);
    world.sketch_click(pixel);
}

#[then("a joined major arc commits with a tangent glyph")]
fn major_arc_committed_with_glyph(world: &mut ApplicationWorld) {
    let geometry = world.edited_geometry();
    assert_eq!(geometry.arcs().len(), 2, "expected joined major arc");
    let join = source_arc_right_endpoint(world);
    assert!(
        has_tangent_mark_at(world, join),
        "expected tangent glyph at {join:?}"
    );
    world.expect_annotation("T");
}

#[then("the start-point prompt returns")]
fn start_point_prompt_returns(world: &mut ApplicationWorld) {
    world.expect_status("Select start point");
}

#[when("the user presses Escape and opens Measure")]
fn escape_and_open_measure(world: &mut ApplicationWorld) {
    world.escape();
    world.pump(Vec::new());
    world.key(ViewportPhysicalKey::M, false);
}

#[when("the user selects the continuation away from its midpoint")]
fn select_continuation_away_from_midpoint(world: &mut ApplicationWorld) {
    let at = arc_fraction_pixel(world, 0.25);
    world.sketch_click(at);
}

#[then("radius is 4.386 mm and diameter is 8.772 mm")]
fn major_arc_radius_diameter(world: &mut ApplicationWorld) {
    world.expect_measure("Radius 4.386 mm");
    world.expect_measure("Diameter 8.772 mm");
}

#[then("length is 20.864 mm and sweep is 272.56 degrees")]
fn major_arc_length_sweep(world: &mut ApplicationWorld) {
    world.expect_measure("Length 20.864 mm");
    world.expect_measure("Sweep 272.56 deg");
}

#[then("center is (0.000, -7.721, -8.036) mm")]
fn major_arc_center(world: &mut ApplicationWorld) {
    world.expect_measure("Center X 0.000 Y -7.721 Z -8.036 mm");
}

#[when("the user opens the radial dimension, enters 5, and presses Escape")]
fn cancel_radial_edit(world: &mut ApplicationWorld) {
    edit_radial_dimension(world, "5", false);
}

#[then("the radius annotation remains 4.386 mm")]
fn radius_annotation_remains(world: &mut ApplicationWorld) {
    world.expect_annotation("4.386");
}

#[when("the user reopens the radial dimension")]
fn reopen_radial_dimension(world: &mut ApplicationWorld) {
    world.open_dimension_label("4.386");
}

#[then("its stored value remains 4.386 mm")]
fn stored_value_remains(world: &mut ApplicationWorld) {
    let text = world.window_text("Edit Dimension");
    assert!(
        text.contains("4.386") || text.contains("4.3858027"),
        "expected 4.386 mm in editor {text:?}"
    );
    world.escape();
    world.pump(Vec::new());
}

#[when("the user opens the radial dimension, enters 5, and presses Return")]
fn accept_radial_edit(world: &mut ApplicationWorld) {
    edit_radial_dimension(world, "5", true);
}

#[when("the user exits the edit and measures the continuation")]
fn exit_edit_and_measure(world: &mut ApplicationWorld) {
    world.escape();
    world.pump(Vec::new());
    measure_newest_arc(world, 0.25);
}

#[then("radius is 5.000 mm and diameter is 10.000 mm")]
fn edited_radius_diameter(world: &mut ApplicationWorld) {
    world.expect_measure("Radius 5.000 mm");
    world.expect_measure("Diameter 10.000 mm");
}

#[then("length is 23.785 mm and sweep is 272.56 degrees")]
fn edited_length_sweep(world: &mut ApplicationWorld) {
    world.expect_measure("Length 23.785 mm");
    world.expect_measure("Sweep 272.56 deg");
}

#[when("the user closes Measure and presses Ctrl+Z")]
fn close_measure_and_undo(world: &mut ApplicationWorld) {
    close_measure(world);
    world.undo();
}

#[then("the 4.386 mm radius and smaller continuation return")]
fn smaller_continuation_returns(world: &mut ApplicationWorld) {
    world.expect_annotation("4.386");
    let arc = newest_arc(world);
    let radius = arc_radius_mm(world, arc);
    assert!((radius - 4.3858027).abs() < 0.002, "radius {radius}");
}

#[then("the 5 mm radius and enlarged continuation return")]
fn enlarged_continuation_returns(world: &mut ApplicationWorld) {
    world.expect_annotation("5");
    let arc = newest_arc(world);
    let radius = arc_radius_mm(world, arc);
    assert!((radius - 5.0).abs() < 0.002, "radius {radius}");
}

#[when("the user presses F8")]
fn press_f8(world: &mut ApplicationWorld) {
    world.key(ViewportPhysicalKey::F8, false);
}

#[then("a tangent glyph remains visible at the source-arc join")]
fn tangent_glyph_at_source_arc_join(world: &mut ApplicationWorld) {
    let geometry = world.edited_geometry();
    let join = geometry
        .point(SketchEntityId(4))
        .unwrap_or_else(|_| geometry.point(geometry.arcs()[0].end).unwrap())
        .position;
    assert!(
        has_tangent_mark_at(world, join),
        "expected tangent glyph at source-arc join {join:?}"
    );
    world.expect_annotation("T");
}
