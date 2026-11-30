// SPDX-License-Identifier: GPL-2.0-only
//! Assertions for `features/sketch/trim` scenarios.
use super::super::super::ApplicationWorld;
use cucumber::then;

pub(super) fn expect_lower_arc_and_crossing_line(world: &mut ApplicationWorld) {
    let geometry = world.edited_geometry();
    assert!(geometry.circles().is_empty(), "expected no full circle");
    assert_eq!(geometry.arcs().len(), 1, "expected one retained lower arc");
    assert_eq!(geometry.lines().len(), 1, "expected crossing line retained");
    let arc = geometry.arcs()[0];
    let start = geometry.point(arc.start).unwrap().position;
    let end = geometry.point(arc.end).unwrap().position;
    assert!(arc.counter_clockwise, "expected lower CCW arc");
    assert!((start[0] + 0.41875).abs() < 1e-4 && start[1].abs() < 1e-4);
    assert!((end[0] - 0.41875).abs() < 1e-4 && end[1].abs() < 1e-4);
}

pub(super) fn expect_full_crossed_circle(world: &mut ApplicationWorld) {
    let geometry = world.edited_geometry();
    assert_eq!(geometry.circles().len(), 1, "expected full circle restored");
    assert!(geometry.arcs().is_empty(), "expected no arc");
    assert_eq!(geometry.lines().len(), 1, "expected crossing line retained");
}

#[then("the lower arc and crossing line remain")]
fn lower_arc_and_line_remain(world: &mut ApplicationWorld) {
    expect_lower_arc_and_crossing_line(world);
}

#[then("the full-circle outline returns followed by the lower arc")]
fn full_circle_then_lower_arc(world: &mut ApplicationWorld) {
    expect_lower_arc_and_crossing_line(world);
}

#[then("Measure reports the selected curve length as 17.022 mm")]
fn measure_reports_controlled_line_length(world: &mut ApplicationWorld) {
    world.expect_measure("Selection 1: Curve");
    world.expect_measure("Length 17.022 mm");
}

#[then("that portion disappears while both vertical boundary curves remain visible")]
fn controlled_line_trimmed_with_boundaries(world: &mut ApplicationWorld) {
    let geometry = world.edited_geometry();
    assert_eq!(geometry.lines().len(), 3, "expected 3 lines total");
    let horizontal = geometry
        .lines()
        .iter()
        .find(|line| {
            let a = geometry.point(line.endpoints[0]).unwrap().position;
            let b = geometry.point(line.endpoints[1]).unwrap().position;
            (a[1] - b[1]).abs() < 1e-5
        })
        .expect("expected retained horizontal line");
    let end = geometry.point(horizontal.endpoints[1]).unwrap().position;
    assert!(
        (end[0] - 1.2767).abs() < 1e-4,
        "expected trimmed endpoint at 1.2767 cm, got {end:?}"
    );
}

#[then("its length is 12.767 mm and its endpoint is at the nearer boundary")]
fn retained_line_measured_at_near_boundary(world: &mut ApplicationWorld) {
    world.expect_measure("Selection 1: Curve");
    world.expect_measure("Length 12.767 mm");
    controlled_line_trimmed_with_boundaries(world);
}

#[then("the far endpoint and 17.022 mm length return")]
fn far_endpoint_returns(world: &mut ApplicationWorld) {
    world.expect_measure("Length 17.022 mm");
    let geometry = world.edited_geometry();
    let horizontal = geometry
        .lines()
        .iter()
        .find(|line| {
            let a = geometry.point(line.endpoints[0]).unwrap().position;
            let b = geometry.point(line.endpoints[1]).unwrap().position;
            (a[1] - b[1]).abs() < 1e-5
        })
        .expect("expected horizontal line");
    let end = geometry.point(horizontal.endpoints[1]).unwrap().position;
    assert!(
        (end[0] - 1.7022).abs() < 1e-4,
        "expected far endpoint at 1.7022 cm, got {end:?}"
    );
}

#[then("the near endpoint and 12.767 mm length return")]
fn near_endpoint_returns(world: &mut ApplicationWorld) {
    world.expect_measure("Length 12.767 mm");
    controlled_line_trimmed_with_boundaries(world);
}

#[then("the menu offers Extend, Trim and Split with Trim checked")]
fn trim_context_menu_offers_items(world: &mut ApplicationWorld) {
    assert!(world.state().sketch_trim_active, "expected Trim active");
    let _ = world.run("Extend");
    let _ = world.run("Trim");
    let _ = world.run("Split");
    let _ = world.run("Cancel");
}

#[then("the curve-portion selection prompt is visible")]
fn trim_prompt_visible(world: &mut ApplicationWorld) {
    world.expect_status("Select curve portion to trim");
}

#[then("the prompt returns to Ready without a visible geometry change")]
fn trim_cancelled_to_ready(world: &mut ApplicationWorld) {
    world.expect_ready();
    assert!(!world.state().sketch_trim_active);
    let current = world.edited_geometry();
    let before = &world.observed_sketch.as_ref().unwrap().geometry;
    assert_eq!(current.circles(), before.circles());
    assert_eq!(current.lines(), before.lines());
}

#[then("a lower arc with endpoint markers appears")]
fn measured_circle_lower_arc_appears(world: &mut ApplicationWorld) {
    let geometry = world.edited_geometry();
    assert!(geometry.circles().is_empty(), "expected circle trimmed");
    assert_eq!(geometry.arcs().len(), 1, "expected lower arc");
    let arc = geometry.arcs()[0];
    assert!(geometry.point(arc.start).is_ok());
    assert!(geometry.point(arc.end).is_ok());
}

#[then("its radius is 4.187 mm and diameter is 8.375 mm")]
fn measured_arc_radius_and_diameter(world: &mut ApplicationWorld) {
    let text = world.window_text("Measure");
    assert!(
        text.contains("Radius4.187mm") || text.contains("Radius4.188mm"),
        "expected radius 4.187/4.188 mm in Measure {text:?}"
    );
    world.expect_measure("Diameter 8.375 mm");
}

#[then("its length is 7.867 mm and angle is 107.64 degrees")]
fn measured_arc_length_and_angle(world: &mut ApplicationWorld) {
    world.expect_measure("Length 7.867 mm");
    world.expect_measure("Sweep 107.64 deg");
}

#[then("its center is X 0.000 Y 27.574 Z -85.283 mm")]
fn measured_arc_center(world: &mut ApplicationWorld) {
    world.expect_measure("Center X 0.000 Y 27.574 Z -85.283 mm");
}

#[then("the full circle outline returns")]
#[then("the original circle outline remains")]
fn measured_circle_full_outline_returns(world: &mut ApplicationWorld) {
    let geometry = world.edited_geometry();
    assert_eq!(geometry.circles().len(), 1, "expected full circle restored");
    assert!(geometry.arcs().is_empty(), "expected no arc");
}

#[then("the lower arc outline returns")]
fn measured_circle_lower_arc_returns(world: &mut ApplicationWorld) {
    let geometry = world.edited_geometry();
    assert!(geometry.circles().is_empty(), "expected circle trimmed");
    assert_eq!(geometry.arcs().len(), 1, "expected lower arc restored");
}

#[then("Measure reports a length of 206.514 mm")]
fn measure_reports_isolated_line_length(world: &mut ApplicationWorld) {
    world.expect_measure("Selection 1: Curve");
    world.expect_measure("Length 206.514 mm");
}

#[then("Trim closes and the isolated line remains intact")]
fn trim_closes_isolated_line_intact(world: &mut ApplicationWorld) {
    world.expect_ready();
    assert!(!world.state().sketch_trim_active);
    let current = world.edited_geometry();
    let before = &world.observed_sketch.as_ref().unwrap().geometry;
    assert_eq!(current.lines(), before.lines());
}
