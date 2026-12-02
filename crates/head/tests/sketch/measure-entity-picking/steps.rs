// SPDX-License-Identifier: GPL-2.0-only
//! Native Measure entity picking on sketch arcs and lines (#4034, #4184).
use super::super::{ApplicationWorld, diagnostics, scenario_root};
use cucumber::{given, then, when};
use oblikovati_viewport::ViewportPhysicalKey;
use std::path::PathBuf;

const PLANAR_KIT: &str = "fixtures/cad/viewport/planar-kit.opd";

fn copy_fixture(world: &mut ApplicationWorld, relative: &str) -> PathBuf {
    let source = scenario_root().join(relative);
    let name = source
        .file_name()
        .expect("expected fixture file name")
        .to_owned();
    let path = world.scratch_folder().join(name);
    std::fs::copy(&source, &path).unwrap_or_else(|error| {
        panic!("fixture {source:?}: expected a readable native Part: {error}")
    });
    path
}

fn enter_sketch1(world: &mut ApplicationWorld) {
    world.pump(Vec::new());
    let center = world
        .frame
        .runs
        .iter()
        .find(|run| run.text.starts_with("[DOF") || run.text == "Sketch1")
        .expect("expected the saved Sketch1 row")
        .center();
    let point = diagnostics::pointer_pixels(center);
    world.double_click(point);
    world.pump(Vec::new());
    world.pump(Vec::new());
}

fn open_measure(world: &mut ApplicationWorld) {
    world.key(ViewportPhysicalKey::M, false);
    world.pump(Vec::new());
    assert!(
        diagnostics::window_geometry("Measure").is_some(),
        "expected Measure panel to open"
    );
    world.record_initial_sketch();
}

fn arc_point_at_fraction(world: &mut ApplicationWorld, fraction: f64) -> [f64; 2] {
    let geometry = world.edited_geometry();
    let arc = geometry
        .arcs()
        .first()
        .expect("expected an arc in the active sketch");
    let center = geometry.point(arc.center).unwrap().position;
    let start = geometry.point(arc.start).unwrap().position;
    let end = geometry.point(arc.end).unwrap().position;
    let radius = (start[0] - center[0]).hypot(start[1] - center[1]);
    let start_angle = (start[1] - center[1]).atan2(start[0] - center[0]);
    let end_angle = (end[1] - center[1]).atan2(end[0] - center[0]);
    let angle = if arc.counter_clockwise {
        let mut sweep = (end_angle - start_angle).rem_euclid(std::f64::consts::TAU);
        if sweep == 0. {
            sweep = std::f64::consts::TAU;
        }
        start_angle + sweep * fraction
    } else {
        let mut sweep = (start_angle - end_angle).rem_euclid(std::f64::consts::TAU);
        if sweep == 0. {
            sweep = std::f64::consts::TAU;
        }
        start_angle - sweep * fraction
    };
    [
        center[0] + radius * angle.cos(),
        center[1] + radius * angle.sin(),
    ]
}

fn isolated_measured_line_index(world: &mut ApplicationWorld) -> usize {
    let geometry = world.edited_geometry();
    geometry
        .lines()
        .iter()
        .enumerate()
        .find(|(_, line)| {
            let start = geometry.point(line.endpoints[0]).unwrap().position;
            let end = geometry.point(line.endpoints[1]).unwrap().position;
            let length_cm = (end[0] - start[0]).hypot(end[1] - start[1]);
            (length_cm - 1.3854).abs() < 1e-3
        })
        .map(|(index, _)| index)
        .expect("expected isolated 13.854 mm measured line in planar-kit.opd")
}

#[given("`fixtures/cad/viewport/planar-kit.opd` is open with Sketch1 being edited")]
fn planar_kit_sketch1_open(world: &mut ApplicationWorld) {
    let path = copy_fixture(world, PLANAR_KIT);
    world.open_fixture(&path);
    enter_sketch1(world);
    world.remember_sketch_baseline();
    world.record_initial_sketch();
}

#[given("Measure is open and the arc midpoint is selectable")]
fn measure_open_arc_midpoint(world: &mut ApplicationWorld) {
    assert!(
        !world.edited_geometry().arcs().is_empty(),
        "expected an arc in planar-kit.opd Sketch1"
    );
    open_measure(world);
}

#[when("the user selects the arc midpoint")]
fn select_midpoint(world: &mut ApplicationWorld) {
    let midpoint = arc_point_at_fraction(world, 0.5);
    let position = world.sketch_pixel_of(midpoint);
    hover(world, position);
    assert!(matches!(
        world.app().window.native.tool_hover.as_ref(),
        Some(oblikovati_viewport::ViewportSketchFeedback::Point { .. })
    ));
    world.save_capture("measure-midpoint-hover-4034");
    click(world, position);
}

#[then("the selection is identified as a Middle Point")]
fn midpoint_identified(world: &mut ApplicationWorld) {
    world.expect_measure("Selection 1: Middle Point");
    world.save_capture("measure-arc-midpoint-4034");
    let midpoint = arc_point_at_fraction(world, 0.5);
    let position = world.sketch_pixel_of(midpoint);
    hover(world, position);
    assert!(world.app().window.native.tool_hover.is_none());
}

#[when("the user clears the selection and selects the arc near its start")]
fn clear_and_select_curve(world: &mut ApplicationWorld) {
    click(world, [1100, 650]);
    let near_start = arc_point_at_fraction(world, 0.15);
    let position = world.sketch_pixel_of(near_start);
    hover(world, position);
    assert!(matches!(
        world.app().window.native.tool_hover.as_ref(),
        Some(oblikovati_viewport::ViewportSketchFeedback::Entities(_))
    ));
    world.save_capture("measure-curve-hover-4034");
    click(world, position);
}

#[then("the selection is identified as a Curve")]
fn curve_identified(world: &mut ApplicationWorld) {
    world.expect_measure("Selection 1: Curve");
    let current = world.edited_geometry();
    let before = &world.observed_sketch.as_ref().unwrap().geometry;
    assert_eq!(current.arcs(), before.arcs());
}

#[given("Measure is open and the isolated measured line is visible")]
fn measure_open_isolated_line(world: &mut ApplicationWorld) {
    let _ = isolated_measured_line_index(world);
    open_measure(world);
}

#[when("the user selects the line in the viewport")]
fn select_isolated_line(world: &mut ApplicationWorld) {
    let index = isolated_measured_line_index(world);
    let position = world.line_point(index, 0.25);
    hover(world, position);
    assert!(matches!(
        world.app().window.native.tool_hover.as_ref(),
        Some(oblikovati_viewport::ViewportSketchFeedback::Entities(_))
    ));
    click(world, position);
}

#[then("Measure reports Selection 1 as Curve")]
fn measure_reports_curve(world: &mut ApplicationWorld) {
    world.expect_measure("Selection 1: Curve");
}

#[then("Measure reports the line length as 13.854 millimeters")]
fn measure_reports_line_length(world: &mut ApplicationWorld) {
    world.expect_measure("Length 13.854 mm");
}

fn click(world: &mut ApplicationWorld, position: [i32; 2]) {
    #[cfg(target_os = "linux")]
    super::super::x11_input::click(position);
    #[cfg(not(target_os = "linux"))]
    world.click(position);
    world.pump(Vec::new());
}

fn hover(world: &mut ApplicationWorld, position: [i32; 2]) {
    #[cfg(target_os = "linux")]
    super::super::x11_input::move_pointer(position);
    #[cfg(not(target_os = "linux"))]
    world.pump(vec![super::super::super::pointer_motion(position)]);
    world.pump(Vec::new());
}
