// SPDX-License-Identifier: GPL-2.0-only
//! Canonical fixture and step bindings for `features/sketch/arc-three-point` (scenarios 05-16).
use super::*;
use oblikovati_model::{quantity::Dimension, units::UnitsOfMeasure};

pub(super) fn millimetre_point(point: [f64; 2]) -> [f64; 2] {
    let units = UnitsOfMeasure::default();
    point.map(|value| units.from_preferred(value, Dimension::Length).value)
}

pub(super) fn copy_fixture(world: &mut ApplicationWorld, relative: &str) -> std::path::PathBuf {
    let source = super::super::super::scenario_root().join(relative);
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

pub(super) fn enter_sketch1(world: &mut ApplicationWorld) {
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

pub(super) fn open_fixture_with_sketch(world: &mut ApplicationWorld, relative: &str) {
    let path = copy_fixture(world, relative);
    world.open_fixture(&path);
    enter_sketch1(world);
    world.remember_sketch_baseline();
}

pub(super) fn fit_sketch_view(world: &mut ApplicationWorld) {
    world
        .app()
        .window
        .native
        .view
        .navigate(oblikovati_viewport::ViewportNavigation::Fit { margin: 0.25 })
        .unwrap();
    world.pump(Vec::new());
}

// Fixture openings
#[given("`fixtures/cad/arc-three-point/major.opd` is open with Sketch1 active")]
fn major_arc_active(world: &mut ApplicationWorld) {
    open_fixture_with_sketch(world, "fixtures/cad/arc-three-point/major.opd");
    fit_sketch_view(world);
    assert_eq!(arcs(world), 1, "expected one arc in major.opd");
}

#[given("`fixtures/cad/arc-three-point/minor-kit.opd` is open with Sketch1 active")]
fn minor_kit_active(world: &mut ApplicationWorld) {
    open_fixture_with_sketch(world, "fixtures/cad/arc-three-point/minor-kit.opd");
    fit_sketch_view(world);
    assert_eq!(arcs(world), 1, "expected one arc in minor-kit.opd");
}

#[given("`fixtures/cad/arc-three-point/minor-guided.opd` is open with Sketch1 active")]
fn minor_guided_active(world: &mut ApplicationWorld) {
    open_fixture_with_sketch(world, "fixtures/cad/arc-three-point/minor-guided.opd");
    fit_sketch_view(world);
    assert_eq!(arcs(world), 1, "expected one arc in minor-guided.opd");
    world.record_initial_sketch();
}

// arc-three-point-05 & arc-three-point-09
#[then("radius is 4.751 mm and sweep 188.83 degrees")]
fn major_radius_and_sweep(world: &mut ApplicationWorld) {
    expect_rows(world, &["Radius 4.751 mm", "Sweep 188.83 deg"]);
}

#[then("its displayed radius is 4.751 mm")]
fn displayed_radius_major(world: &mut ApplicationWorld) {
    world.expect_measure("Radius 4.751 mm");
}

#[then("its angle is 188.83 degrees")]
fn displayed_angle_major(world: &mut ApplicationWorld) {
    world.expect_measure("Sweep 188.83 deg");
}

// arc-three-point-06, 07, 10
#[when("the user chooses Three Point Arc and clicks the sketch origin as the start point")]
#[when("the user invokes Three Point Arc and clicks the sketch origin as the start point")]
fn choose_and_click_origin(world: &mut ApplicationWorld) {
    select_tool(world);
    let origin = world.sketch_pixel_of([0., 0.]);
    world.sketch_click(origin);
}

#[when("the user clicks the sketch origin and then a distinct point on the positive sketch Y axis")]
fn click_origin_then_pos_y(world: &mut ApplicationWorld) {
    let origin = world.sketch_pixel_of([0., 0.]);
    let pos_y = world.sketch_pixel_of(millimetre_point([0., 4.]));
    world.sketch_click(origin);
    world.sketch_click(pos_y);
}

#[when("the user clicks the same origin again for the end")]
fn click_same_origin_end(world: &mut ApplicationWorld) {
    let origin = world.sketch_pixel_of([0., 0.]);
    world.sketch_click(origin);
}

#[when("the user clicks a distinct endpoint on the positive sketch Y axis")]
fn click_distinct_pos_y(world: &mut ApplicationWorld) {
    let pos_y = world.sketch_pixel_of(millimetre_point([0., 4.]));
    world.sketch_click(pos_y);
}

// arc-three-point-08
#[when("the user invokes Three Point Arc and selects three noncollinear points")]
fn invoke_and_select_three(world: &mut ApplicationWorld) {
    pointer_arc(world);
}

#[then("the arc remains visible")]
fn arc_remains_visible(world: &mut ApplicationWorld) {
    assert_eq!(arcs(world), 1, "expected arc to remain");
    let (from, to) = (
        arc_fraction_pixel(world, 0.2),
        arc_fraction_pixel(world, 0.3),
    );
    world.expect_segment_drawn(from, to);
}

// arc-three-point-11
#[when("the user opens Measure and selects the three-point arc")]
fn open_measure_select_arc(world: &mut ApplicationWorld) {
    measure_arc(world);
}

#[then("the selection is a Curve")]
fn selection_is_curve(world: &mut ApplicationWorld) {
    world.expect_measure("Curve");
}

#[then("radius is 4.294 mm")]
fn radius_4_294(world: &mut ApplicationWorld) {
    world.expect_measure("Radius 4.294 mm");
}

#[then("angle is 167.57 degrees")]
fn angle_167_57(world: &mut ApplicationWorld) {
    world.expect_measure("Sweep 167.57 deg");
}

// arc-three-point-12 & arc-three-point-13
pub(super) fn place_arc_radius_dimension(world: &mut ApplicationWorld) {
    fit_sketch_view(world);
    world.key(ViewportPhysicalKey::D, false);
    let at = arc_fraction_pixel(world, 0.5);
    world.sketch_click(at);
    world.sketch_click([at[0] + 60, at[1] - 60]);
    world.pump(Vec::new());
    world.pump(Vec::new());
}

#[when("the user starts General Dimension and selects the three-point arc radius")]
fn start_dimension_select_arc_radius(world: &mut ApplicationWorld) {
    place_arc_radius_dimension(world);
}

#[then("the radius editor opens with the measured value selected")]
fn radius_editor_opens_measured(world: &mut ApplicationWorld) {
    assert!(
        diagnostics::window_geometry("Edit Dimension").is_some(),
        "expected Edit Dimension dialog to open"
    );
    let text = world.window_text("Edit Dimension");
    assert!(
        text.contains("4.2941329mm") || text.contains("4.294mm"),
        "expected measured value in {text:?}"
    );
}

#[then("the radius annotation remains 4.294")]
fn radius_annotation_remains(world: &mut ApplicationWorld) {
    world.expect_annotation("4.294");
}

#[when("the user reopens the radius annotation")]
fn reopen_radius_annotation(world: &mut ApplicationWorld) {
    exit_tool(world);
    world.open_dimension_label("4.294");
}

#[then("its stored value remains 4.2941329 mm")]
fn stored_value_remains(world: &mut ApplicationWorld) {
    let text = world.window_text("Edit Dimension");
    assert!(
        text.contains("4.2941329mm"),
        "expected 4.2941329mm in {text:?}"
    );
}

#[then("radius is 6.000 mm")]
fn radius_6_000(world: &mut ApplicationWorld) {
    world.expect_measure("Radius 6.000 mm");
}

#[then("the displayed center remains at the sketch origin")]
fn displayed_center_origin(world: &mut ApplicationWorld) {
    world.expect_measure("Center X 0.000 Y 0.000 Z 0.000 mm");
}

#[then("the arc endpoints visibly move while the surrounding geometry remains unchanged")]
fn arc_endpoints_moved_surrounding_unchanged(world: &mut ApplicationWorld) {
    let after = world.edited_geometry();
    let before = &world.observed_sketch.as_ref().unwrap().geometry;
    let before_arc = before.arcs()[0];
    let after_arc = after.arcs()[0];
    let before_start = before.point(before_arc.start).unwrap().position;
    let after_start = after.point(after_arc.start).unwrap().position;
    let moved = (after_start[0] - before_start[0]).hypot(after_start[1] - before_start[1]);
    assert!(moved > 0.05, "expected arc start to move, delta={moved}");
    assert_eq!(after.ellipses(), before.ellipses(), "ellipses unchanged");
    assert_eq!(after.circles(), before.circles(), "circles unchanged");
}

// arc-three-point-14
#[when("the user start Three Point Arc and select its start point")]
fn start_tool_and_origin(world: &mut ApplicationWorld) {
    select_tool(world);
    world.sketch_click(ROW_START);
    world.hover([ROW_START[0] + 1, ROW_START[1]]);
}

#[when("the user enter 6 in the endpoint distance field")]
fn enter_6_endpoint_distance(world: &mut ApplicationWorld) {
    world.type_text("6");
}

#[when("the user enter 0 in the angle field")]
fn enter_0_angle(world: &mut ApplicationWorld) {
    world.type_text("0");
}

#[then("Select point on arc is shown with 3.000 mm in the selected field")]
fn point_on_arc_with_3mm(world: &mut ApplicationWorld) {
    world.expect_status("Select point on arc");
    let text = world.window_text("##sketch-hud");
    assert!(
        text.contains("3.000mm") || text.contains("3.000"),
        "expected 3.000 mm in {text:?}"
    );
}

#[then("Select end of arc is shown with zero distance and angle fields")]
fn end_of_arc_zero_fields(world: &mut ApplicationWorld) {
    world.expect_status("Select end of arc");
    let text = world.window_text("##sketch-hud");
    assert!(
        text.contains("0.000"),
        "expected zero distance/angle fields in {text:?}"
    );
}

#[then("no new arc is visible")]
fn no_new_arc_visible(world: &mut ApplicationWorld) {
    assert_eq!(arcs(world), 0, "expected no arc");
}

#[then("Ready returns and no new arc is visible")]
fn ready_and_no_arc(world: &mut ApplicationWorld) {
    world.expect_ready();
    assert_eq!(arcs(world), 0, "expected no arc");
}

// arc-three-point-15
#[when("the user invokes Three Point Arc and selects two distinct endpoints")]
fn invoke_and_select_two_endpoints(world: &mut ApplicationWorld) {
    select_tool(world);
    let start = world.sketch_pixel_of(millimetre_point([-5., 0.]));
    let end = world.sketch_pixel_of(millimetre_point([5., 0.]));
    world.hover(start);
    world.sketch_click(start);
    world.hover(end);
    world.sketch_click(end);
}

#[then("the radius input field is available")]
fn radius_input_available(world: &mut ApplicationWorld) {
    world.expect_status("Select point on arc");
    assert!(
        diagnostics::window_geometry("##sketch-hud").is_some(),
        "expected sketch HUD radius input"
    );
}

#[then("Select point on arc remains active")]
fn point_on_arc_remains_active(world: &mut ApplicationWorld) {
    world.expect_status("Select point on arc");
}

#[when("the user clicks a point above the chord")]
fn click_above_chord(world: &mut ApplicationWorld) {
    let above = world.sketch_pixel_of(millimetre_point([0., 8.]));
    world.hover(above);
    world.sketch_click(above);
}

#[then("an upper-bowed arc with radial dimension 6 is displayed")]
fn upper_bowed_with_dim_6(world: &mut ApplicationWorld) {
    assert_eq!(arcs(world), 1, "expected one arc");
    let arc = newest_arc(world);
    let geometry = world.edited_geometry();
    let start = geometry.point(arc.start).unwrap().position;
    let end = geometry.point(arc.end).unwrap().position;
    let center = geometry.point(arc.center).unwrap().position;
    let chord_y = (start[1] + end[1]) * 0.5;
    let radius = (start[0] - center[0]).hypot(start[1] - center[1]);
    let start_angle = (start[1] - center[1]).atan2(start[0] - center[0]);
    let end_angle = (end[1] - center[1]).atan2(end[0] - center[0]);
    let mut sweep = end_angle - start_angle;
    if arc.counter_clockwise && sweep <= 0. {
        sweep += std::f64::consts::TAU;
    } else if !arc.counter_clockwise && sweep >= 0. {
        sweep -= std::f64::consts::TAU;
    }
    let mid_y = center[1] + radius * (start_angle + sweep * 0.5).sin();
    assert!(
        mid_y > chord_y,
        "expected upper-bowed arc in sketch coords (mid_y={mid_y} > chord_y={chord_y})"
    );
    world.expect_annotation("6");
}

#[then("the arc and its radial dimension are retained")]
fn arc_and_dim_retained(world: &mut ApplicationWorld) {
    world.expect_ready();
    assert_eq!(arcs(world), 1, "expected arc retained");
    world.expect_annotation("6");
}

#[then("the arc remains measurable")]
fn arc_remains_measurable(world: &mut ApplicationWorld) {
    world.expect_measure("Curve");
}

// arc-three-point-16
#[when("the user invokes Three Point Arc and selects two endpoints on the same sketch row")]
fn invoke_and_select_same_row(world: &mut ApplicationWorld) {
    select_tool(world);
    world.sketch_click(ROW_START);
    world.sketch_click(ROW_END);
}

#[when("the user clicks between the endpoints on that row for the third point")]
fn click_between_same_row(world: &mut ApplicationWorld) {
    world.sketch_click(ROW_BETWEEN);
}

#[then("a new arc commits and Select start of arc returns")]
fn new_arc_commits_start_returns(world: &mut ApplicationWorld) {
    assert_eq!(arcs(world), 1, "expected one committed arc");
    world.expect_status("Select start of arc");
}
