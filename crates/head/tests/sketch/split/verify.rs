// SPDX-License-Identifier: GPL-2.0-only
//! Assertions for `features/sketch/split` scenarios.
use super::super::super::ApplicationWorld;
use super::{
    arc_point_at, circle_center_and_radius, click_sketch_point, close_measure,
    line_midpoints_sorted, open_measure,
};
use crate::HeadSketchWork;
use cucumber::then;
use oblikovati_viewport::ViewportSketchPreview;

fn preview_marker_count(world: &mut ApplicationWorld) -> usize {
    let Some(ViewportSketchPreview::Resolved { members, .. }) = world.app().owner.sketch_preview()
    else {
        return 0;
    };
    members.len()
}

fn assert_no_error_dialog(world: &mut ApplicationWorld) {
    assert!(
        !world
            .frame
            .runs
            .iter()
            .any(|run| run.text.contains("Error") || run.text.contains("Failed")),
        "expected no error dialog"
    );
}

#[then("intersection markers appear and the overall line outline remains visible")]
fn intersection_markers_appear_and_line_visible(world: &mut ApplicationWorld) {
    assert_eq!(
        preview_marker_count(world),
        2,
        "expected 2 intersection markers in Split preview"
    );
    let geometry = world.edited_geometry();
    assert_eq!(
        geometry.lines().len(),
        3,
        "expected line divided into 3 segments"
    );
}

#[then("the command continues to request a curve to split")]
#[then("the Split selection prompt remains active")]
fn split_prompt_remains_active(world: &mut ApplicationWorld) {
    assert!(world.state().sketch_split_active, "expected Split active");
    world.expect_status("Select curve to split");
}

#[then("Split is checked and Cancel [ESC] is available")]
fn split_checked_and_cancel_available(world: &mut ApplicationWorld) {
    assert!(world.state().sketch_split_active, "expected Split active");
    assert!(
        world.frame.runs.iter().any(|r| r.text == "Split"),
        "expected Split menu item visible"
    );
    let _ = world.run("Cancel [ESC]");
}

#[then("Split continues to request a curve and no error dialog appears")]
fn split_continues_without_error(world: &mut ApplicationWorld) {
    assert!(world.state().sketch_split_active, "expected Split active");
    world.expect_status("Select curve to split");
    assert_no_error_dialog(world);
}

#[then("their lengths are 2.623 mm and 3.344 mm")]
fn line_portions_measure_2_623_and_3_344(world: &mut ApplicationWorld) {
    let mids = line_midpoints_sorted(world);
    assert_eq!(mids.len(), 2, "expected 2 split line portions");
    assert!(
        (mids[0].1 - 2.623).abs() < 1e-3 && (mids[1].1 - 3.344).abs() < 1e-3,
        "expected 2.623 mm and 3.344 mm, got {:.4} and {:.4}",
        mids[0].1,
        mids[1].1
    );
    close_measure(world);
    open_measure(world);
    click_sketch_point(world, mids[0].0);
    world.expect_measure("Length 2.623 mm");
    close_measure(world);
    open_measure(world);
    click_sketch_point(world, mids[1].0);
    world.expect_measure("Length 3.344 mm");
    click_sketch_point(world, mids[0].0);
}

#[then("their minimum distance is 0.000 mm and their angle is 0.00 degrees")]
fn line_portions_distance_and_angle(world: &mut ApplicationWorld) {
    world.expect_measure("Minimum distance 0.000 mm");
    world.expect_measure("Angle 0.00 deg");
}

#[then("one curve spans the former portions and measures 5.967 mm")]
fn one_curve_measures_5_967(world: &mut ApplicationWorld) {
    assert_eq!(world.edited_geometry().lines().len(), 1);
    world.expect_measure("Length 5.967 mm");
}

#[then("no visible shape change or error dialog appears")]
fn no_shape_change_or_error(world: &mut ApplicationWorld) {
    assert_no_error_dialog(world);
    let current = world.edited_geometry();
    let before = &world.observed_sketch.as_ref().unwrap().geometry;
    assert_eq!(current.circles().len(), before.circles().len());
    assert_eq!(current.arcs().len(), before.arcs().len());
}

#[then("the circle outline remains visible")]
fn circle_outline_remains_visible(world: &mut ApplicationWorld) {
    assert!(!world.state().sketch_split_active);
    world.expect_ready();
    assert_eq!(world.edited_geometry().circles().len(), 1);
}

#[then("two intersection markers appear")]
fn two_intersection_markers_appear(world: &mut ApplicationWorld) {
    assert_eq!(
        preview_marker_count(world),
        2,
        "expected 2 intersection markers for circle split"
    );
}

#[then("the full circular outline remains visible")]
fn full_circular_outline_remains_visible(world: &mut ApplicationWorld) {
    let geometry = world.edited_geometry();
    assert!(geometry.circles().is_empty());
    assert_eq!(geometry.arcs().len(), 2, "expected 2 semicircular arcs");
}

#[then("each curve has radius 2.553 mm, length 8.021 mm and sweep 180 degrees")]
fn each_semicircle_measures_radius_length_sweep(world: &mut ApplicationWorld) {
    world.expect_measure("Radius 2.553 mm");
    world.expect_measure("Length 8.021 mm");
    world.expect_measure("Sweep 180.00 deg");
    world.expect_measure("Center X 14.568 Y -4.085 Z 0.000 mm");
    let (center, radius) = circle_center_and_radius(world);
    close_measure(world);
    open_measure(world);
    click_sketch_point(world, arc_point_at(center, radius, -60.0));
    world.expect_measure("Radius 2.553 mm");
    world.expect_measure("Length 8.021 mm");
    world.expect_measure("Sweep 180.00 deg");
}

#[then("both centers are X 14.568 Y -4.085 Z 0.000 mm")]
fn both_centers_match(world: &mut ApplicationWorld) {
    world.expect_measure("Center X 14.568 Y -4.085 Z 0.000 mm");
}

#[then("one full-circle curve measures 16.043 mm and 360 degrees")]
fn full_circle_measures_16_043_and_360(world: &mut ApplicationWorld) {
    assert_eq!(world.edited_geometry().circles().len(), 1);
    world.expect_measure("Length 16.043 mm");
    world.expect_measure("Angle 360.00 deg");
}

#[then("the upper semicircle highlights separately and measures 8.021 mm and 180 degrees")]
fn upper_semicircle_measures_8_021_and_180(world: &mut ApplicationWorld) {
    assert_eq!(world.edited_geometry().arcs().len(), 2);
    world.expect_measure("Length 8.021 mm");
    world.expect_measure("Sweep 180.00 deg");
}

#[then("its displayed radius and center match the full circle")]
fn displayed_radius_and_center_match(world: &mut ApplicationWorld) {
    world.expect_measure("Radius 2.553 mm");
    world.expect_measure("Center X 14.568 Y -4.085 Z 0.000 mm");
}

#[then("the entire semicircle highlights as one curve")]
fn entire_semicircle_is_one_curve(world: &mut ApplicationWorld) {
    assert_eq!(world.edited_geometry().arcs().len(), 1);
}

#[then("Measure reports length 8.021 mm and sweep 180 degrees")]
fn measure_reports_8_021_and_180(world: &mut ApplicationWorld) {
    world.expect_measure("Length 8.021 mm");
    world.expect_measure("Sweep 180.00 deg");
}

#[then("an interior marker appears while the line outline remains visible")]
fn interior_marker_appears_and_line_visible(world: &mut ApplicationWorld) {
    assert_eq!(preview_marker_count(world), 1, "expected 1 interior marker");
    assert_eq!(world.edited_geometry().lines().len(), 2);
}

#[then("only that portion highlights and measures 103.602 mm")]
fn left_portion_measures_103_602(world: &mut ApplicationWorld) {
    assert_eq!(world.edited_geometry().lines().len(), 2);
    world.expect_measure("Length 103.602 mm");
}

#[then("the entire line highlights and measures 206.514 mm")]
fn entire_line_measures_206_514(world: &mut ApplicationWorld) {
    assert_eq!(world.edited_geometry().lines().len(), 1);
    world.expect_measure("Length 206.514 mm");
}
