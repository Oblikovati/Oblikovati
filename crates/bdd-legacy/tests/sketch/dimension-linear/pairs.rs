// SPDX-License-Identifier: GPL-2.0-only
//! Scenarios 18–24: Endpoint-to-line angular preview, standalone point-to-line, point-pair, parallel line gap.
use super::super::super::ApplicationWorld;
use super::fixture::{
    expect_editor_selected, hover, left_click, line_pixel, line_point_sketch, standalone_points,
    type_keys_and_return, with_state,
};
use cucumber::{given, then, when};
use oblikovati_viewport::ViewportPhysicalKey;

#[given(
    "the separate lower-right line with its 30 mm dimension and the upper horizontal reference line are visible"
)]
fn lower_right_and_upper_ref_visible(world: &mut ApplicationWorld) {
    assert!(world.edited_geometry().lines().len() >= 3);
    world.expect_annotation("30");
}

#[when("the user starts General Dimension and targets an endpoint of the lower-right line")]
fn target_endpoint_of_lower_right_line(world: &mut ApplicationWorld) {
    world.key(ViewportPhysicalKey::D, false);
    world.pump(Vec::new());
    let endpoint = line_pixel(world, 1, 1.);
    hover(world, endpoint);
    world.pump(Vec::new());
}

#[when("the user clicks the upper reference line")]
fn click_upper_reference_line(world: &mut ApplicationWorld) {
    let lower_interior = line_pixel(world, 1, 0.3);
    let upper_interior = line_pixel(world, 2, 0.3);
    left_click(world, lower_interior);
    left_click(world, upper_interior);
    let mid = line_pixel(world, 2, 0.5);
    hover(world, [mid[0], mid[1] + 40]);
    world.pump(Vec::new());
}

#[then("an angular preview appears and both lines are blue")]
fn angular_preview_both_lines_blue(world: &mut ApplicationWorld) {
    let annotations =
        crate::HeadSketchWork::sketch_dimension_annotations(&world.app().owner).unwrap();
    let has_angle = annotations.labels.iter().any(|label| {
        label.role == oblikovati_gui::GuiDimensionLabelRole::Preview
            && (label.text.starts_with("angle")
                || label.text.ends_with('°')
                || label.text.parse::<f64>().is_ok())
    });
    assert!(
        has_angle,
        "expected angular preview, got {:?}",
        annotations.labels
    );
    assert_eq!(world.state().sketch_selection.entities.len(), 2);
}

#[given("the standalone point and separate reference line are present")]
fn standalone_point_and_line_present(world: &mut ApplicationWorld) {
    let pts = standalone_points(world);
    assert_eq!(pts.len(), 1);
    assert_eq!(world.edited_geometry().lines().len(), 1);
    with_state(|s| s.recorded_point = Some(pts[0].1));
}

#[when("General Dimension selects that point and the upper line")]
fn select_point_and_line(world: &mut ApplicationWorld) {
    world.key(ViewportPhysicalKey::D, false);
    world.pump(Vec::new());
    let pt = standalone_points(world)[0].1;
    let pt_px = world.sketch_pixel_of(pt);
    let line_px = line_pixel(world, 0, 0.3);
    left_click(world, pt_px);
    left_click(world, line_px);
    world.pump(Vec::new());
}

#[then("the annotation reads 40 and the standalone point moves upward")]
fn annotation_40_point_moves(world: &mut ApplicationWorld) {
    world.expect_annotation("40");
    let before = with_state(|s| s.recorded_point.unwrap());
    let now = standalone_points(world)[0].1;
    assert!(
        (now[0] - before[0]).hypot(now[1] - before[1]) > 0.1,
        "expected standalone point to move from {before:?}, got {now:?}"
    );
}

#[when("Measure selects the resulting Point and Curve")]
fn measure_point_and_curve(world: &mut ApplicationWorld) {
    world.escape();
    world.key(ViewportPhysicalKey::M, false);
    world.pump(Vec::new());
    let pt = standalone_points(world)[0].1;
    let pt_px = world.sketch_pixel_of(pt);
    let line_px = line_pixel(world, 0, 0.3);
    left_click(world, pt_px);
    left_click(world, line_px);
    world.pump(Vec::new());
}

#[then("Minimum Distance is 40.000 mm and its Delta Y is 40.000 mm")]
fn min_dist_40_delta_y_40(world: &mut ApplicationWorld) {
    world.expect_measure("Selection 1: Point");
    world.expect_measure("Selection 2: Curve");
    world.expect_measure("Minimum distance 40.000 mm");
    world.expect_measure("Y 40.000");
}

#[then("its Delta X and Delta Z are 0.000 mm")]
fn delta_x_and_z_zero(world: &mut ApplicationWorld) {
    world.expect_measure("X 0.000");
    world.expect_measure("Z 0.000");
}

#[then("Maximum Distance is 61.977 mm")]
fn max_dist_61_977(world: &mut ApplicationWorld) {
    world.expect_measure("Maximum distance 61.977 mm");
}

#[given(
    "the user dimensions the standalone point to the reference line, accepts the initial value, then edits d67 to 40 mm in this session"
)]
fn point_to_line_edit_in_session(world: &mut ApplicationWorld) {
    let initial = standalone_points(world)[0].1;
    with_state(|s| s.recorded_point = Some(initial));
    select_point_and_line(world);
    let place = world.sketch_pixel_of([-2.5, 2.0]);
    left_click(world, place);
    world.pump(Vec::new());
    expect_editor_selected(world, "d67", "50.0104428 mm");
    type_keys_and_return(world, &["4", "0"]);
    world.expect_annotation("40");
    world.escape();
}

#[given("Measure is closed")]
fn measure_is_closed(world: &mut ApplicationWorld) {
    assert!(world.state().measure.is_none());
}

#[then("the retained annotation reads 50.01 and the earlier point position returns")]
fn annotation_50_01_point_returns(world: &mut ApplicationWorld) {
    world.expect_annotation("50.01");
    let before = with_state(|s| s.recorded_point.unwrap());
    let now = standalone_points(world)[0].1;
    assert!((now[0] - before[0]).hypot(now[1] - before[1]) < 1e-3);
}

#[then("the retained annotation reads 40 and its raised point position returns")]
fn annotation_40_raised_returns(world: &mut ApplicationWorld) {
    world.expect_annotation("40");
    let before = with_state(|s| s.recorded_point.unwrap());
    let now = standalone_points(world)[0].1;
    assert!((now[0] - before[0]).hypot(now[1] - before[1]) > 0.1);
}

#[given("the two separate points created")]
fn two_separate_points_present(world: &mut ApplicationWorld) {
    let pts = standalone_points(world);
    assert_eq!(pts.len(), 2);
    with_state(|s| s.recorded_point = Some(pts[1].1));
}

#[when("General Dimension selects them and places the component")]
fn dimension_two_standalone_points(world: &mut ApplicationWorld) {
    let pts = standalone_points(world);
    world.key(ViewportPhysicalKey::D, false);
    world.pump(Vec::new());
    let p0 = world.sketch_pixel_of(pts[0].1);
    let p1 = world.sketch_pixel_of(pts[1].1);
    left_click(world, p0);
    left_click(world, p1);
    let place = world.sketch_pixel_of([
        pts[0].1[0].midpoint(pts[1].1[0]),
        pts[0].1[1].min(pts[1].1[1]) - 1.5,
    ]);
    left_click(world, place);
    world.pump(Vec::new());
}

#[then("the annotation reads 15 and Q visibly moves upward")]
fn annotation_15_q_moves(world: &mut ApplicationWorld) {
    world.expect_annotation("15");
    let before = with_state(|s| s.recorded_point.unwrap());
    let now = standalone_points(world)[1].1;
    assert!((now[0] - before[0]).hypot(now[1] - before[1]) > 0.1);
}

#[given("the standalone pair with accepted d68 equal to 15")]
fn standalone_pair_d68_15(world: &mut ApplicationWorld) {
    world.expect_annotation("15");
}

#[when("Measure selects both Points")]
fn measure_both_standalone_points(world: &mut ApplicationWorld) {
    let pts = standalone_points(world);
    world.key(ViewportPhysicalKey::M, false);
    world.pump(Vec::new());
    let p0 = world.sketch_pixel_of(pts[0].1);
    let p1 = world.sketch_pixel_of(pts[1].1);
    left_click(world, p0);
    left_click(world, p1);
    world.pump(Vec::new());
}

#[then("Delta Y is 15.000 mm and Delta Z is 22.021 mm")]
fn delta_y_15_z_22_021(world: &mut ApplicationWorld) {
    world.expect_measure("Selection 1: Point");
    world.expect_measure("Selection 2: Point");
    world.expect_measure("Y 15.000");
    world.expect_measure("Z 22.021");
}

#[then("Delta X is 0.000 mm and separation is 26.644 mm")]
fn delta_x_0_sep_26_644(world: &mut ApplicationWorld) {
    world.expect_measure("X 0.000");
    world.expect_measure("Minimum distance 26.644 mm");
}

#[given("the separate screen-horizontal segments created")]
fn parallel_segments_present(world: &mut ApplicationWorld) {
    assert_eq!(world.edited_geometry().lines().len(), 2);
    let upper = line_point_sketch(world, 1, 0.);
    with_state(|s| s.recorded_point = Some(upper));
}

#[when("General Dimension selects both interiors and places their gap")]
fn dimension_parallel_gap(world: &mut ApplicationWorld) {
    world.key(ViewportPhysicalKey::D, false);
    world.pump(Vec::new());
    let a = line_pixel(world, 0, 0.3);
    let b = line_pixel(world, 1, 0.3);
    left_click(world, a);
    left_click(world, b);
    let place = world.sketch_pixel_of([1.1, 2.2]);
    left_click(world, place);
    world.pump(Vec::new());
}

#[then("the gap annotation reads 25 and the upper line visibly moves upward")]
fn gap_25_upper_line_moves(world: &mut ApplicationWorld) {
    world.expect_annotation("25");
    let before = with_state(|s| s.recorded_point.unwrap());
    let now = line_point_sketch(world, 1, 0.);
    assert!((now[0] - before[0]).hypot(now[1] - before[1]) > 0.05);
}

#[when("Measure selects both Curves")]
fn measure_both_curves(world: &mut ApplicationWorld) {
    world.escape();
    world.key(ViewportPhysicalKey::M, false);
    world.pump(Vec::new());
    let a = line_pixel(world, 0, 0.3);
    let b = line_pixel(world, 1, 0.3);
    left_click(world, a);
    left_click(world, b);
    world.pump(Vec::new());
}

#[then("minimum distance and its Delta Y are 25.000 mm")]
fn min_dist_and_delta_y_25(world: &mut ApplicationWorld) {
    world.expect_measure("Selection 1: Curve");
    world.expect_measure("Selection 2: Curve");
    world.expect_measure("Minimum distance 25.000 mm");
    world.expect_measure("Y 25.000");
}

#[then("the angle is 0.00 degrees and each curve length is 43.670 mm")]
fn angle_0_length_43_670(world: &mut ApplicationWorld) {
    world.expect_measure("Angle 0.00 deg");
    world.expect_measure("Length 43.670 mm");
}

#[given(
    "the user places a line-gap dimension at 22.0210021 mm and edits it to 25 mm in this session"
)]
fn place_and_edit_gap_in_session(world: &mut ApplicationWorld) {
    let upper = line_point_sketch(world, 1, 0.);
    with_state(|s| s.recorded_point = Some(upper));
    dimension_parallel_gap(world);
    expect_editor_selected(world, "d69", "22.0210021 mm");
    type_keys_and_return(world, &["2", "5"]);
    world.expect_annotation("25");
    world.escape();
}

#[given("the accepted gap is 25 and Measure is closed")]
fn accepted_gap_25_measure_closed(world: &mut ApplicationWorld) {
    world.expect_annotation("25");
    assert!(world.state().measure.is_none());
}

#[then("the retained annotation reads 22.021 and the earlier upper-line position returns")]
fn annotation_22_021_returns(world: &mut ApplicationWorld) {
    world.expect_annotation("22.021");
    let before = with_state(|s| s.recorded_point.unwrap());
    let now = line_point_sketch(world, 1, 0.);
    assert!((now[0] - before[0]).hypot(now[1] - before[1]) < 1e-3);
}

#[then("the retained annotation reads 25 and its raised upper-line position returns")]
fn annotation_25_raised_returns(world: &mut ApplicationWorld) {
    world.expect_annotation("25");
    let before = with_state(|s| s.recorded_point.unwrap());
    let now = line_point_sketch(world, 1, 0.);
    assert!((now[0] - before[0]).hypot(now[1] - before[1]) > 0.05);
}
