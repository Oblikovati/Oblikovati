// SPDX-License-Identifier: GPL-2.0-only
//! Canonical fixture and step bindings for `features/sketch/arc-center-point`.
use super::*;
use oblikovati_model::{quantity::Dimension, units::UnitsOfMeasure};

fn millimetre_point(point: [f64; 2]) -> [f64; 2] {
    let units = UnitsOfMeasure::default();
    point.map(|value| units.from_preferred(value, Dimension::Length).value)
}

fn copy_fixture(world: &mut ApplicationWorld, relative: &str) -> std::path::PathBuf {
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

fn open_fixture_with_sketch(world: &mut ApplicationWorld, relative: &str) {
    let path = copy_fixture(world, relative);
    world.open_fixture(&path);
    enter_sketch1(world);
    world.remember_sketch_baseline();
}

#[given("an editable planar sketch is active")]
fn editable_planar_sketch_active(world: &mut ApplicationWorld) {
    world.ensure_editable_sketch();
}

#[given("`fixtures/cad/ellipse/empty-yz.opd` is open with Sketch1 active and Ready")]
fn empty_yz_ready(world: &mut ApplicationWorld) {
    open_fixture_with_sketch(world, "fixtures/cad/ellipse/empty-yz.opd");
    world.expect_ready();
}

#[given("the MCAD Software has `fixtures/cad/planar-sketch-empty-xy.opd` open")]
fn planar_xy_open(world: &mut ApplicationWorld) {
    let path = copy_fixture(world, "fixtures/cad/planar-sketch-empty-xy.opd");
    world.open_fixture(&path);
}

#[given("its empty XY planar sketch is active and Ready")]
fn planar_xy_active_ready(world: &mut ApplicationWorld) {
    enter_sketch1(world);
    world.remember_sketch_baseline();
    world.expect_ready();
}

#[given("`fixtures/cad/arc-center-point/arc-4-90.opd` is open with Sketch1 active")]
fn arc_4_90_active(world: &mut ApplicationWorld) {
    open_fixture_with_sketch(world, "fixtures/cad/arc-center-point/arc-4-90.opd");
    assert_eq!(arc_count(world), 1, "expected one arc in arc-4-90.opd");
}

#[given("`fixtures/cad/arc-center-point/arc-4-90-guided.opd` is open with Sketch1 active")]
fn arc_4_90_guided_active(world: &mut ApplicationWorld) {
    open_fixture_with_sketch(world, "fixtures/cad/arc-center-point/arc-4-90-guided.opd");
    assert_eq!(
        arc_count(world),
        1,
        "expected one arc in arc-4-90-guided.opd"
    );
}

// arc-center-point-08
#[when("the user invokes Center Point Arc and selects three distinct points")]
fn invoke_and_select_three_points(world: &mut ApplicationWorld) {
    pointer_arc(world);
    world.hover([1200, 760]);
}

#[then("the arc appears with the selected center, start point, and end direction")]
fn arc_appears_selected(world: &mut ApplicationWorld) {
    arc_created(world);
}

// arc-center-point-09
#[then("the radius is 4.000 mm and diameter is 8.000 mm")]
fn fixture_radius_and_diameter(world: &mut ApplicationWorld) {
    world.expect_measure("Radius 4.000 mm");
    world.expect_measure("Diameter 8.000 mm");
}

#[then("the length is 6.283 mm")]
fn fixture_length(world: &mut ApplicationWorld) {
    world.expect_measure("Length 6.283 mm");
}

// arc-center-point-10 and arc-center-point-11
#[when("the user invokes Center Point Arc and selects the sketch origin as its center")]
fn invoke_and_select_origin(world: &mut ApplicationWorld) {
    select_tool(world);
    let origin = world.sketch_pixel_of([0., 0.]);
    world.sketch_click(origin);
}

#[when("the user clicks the same origin as the start point")]
fn click_same_origin(world: &mut ApplicationWorld) {
    let origin = world.sketch_pixel_of([0., 0.]);
    world.sketch_click(origin);
}

#[then("Center Point Arc requests a radius")]
fn requests_radius(world: &mut ApplicationWorld) {
    world.expect_status("Select start point");
    world.expect_hud_shows_length();
}

#[when("the user clicks the 4 mm point on the positive sketch X axis")]
fn click_4mm_pos_x(world: &mut ApplicationWorld) {
    let at = world.sketch_pixel_of(millimetre_point([4., 0.]));
    world.sketch_click(at);
}

#[when("the user clicks the 4 mm point on the positive sketch Y axis")]
fn click_4mm_pos_y(world: &mut ApplicationWorld) {
    let at = world.sketch_pixel_of(millimetre_point([0., 4.]));
    world.sketch_click(at);
}

#[then("Measure reports radius 4.000 mm, sweep 90.00 degrees, and length 6.283 mm")]
fn typed_rows_with_comma(world: &mut ApplicationWorld) {
    typed_rows(world);
}

#[then("its center is the sketch origin")]
#[then("its center remains at the sketch origin")]
fn center_is_origin(world: &mut ApplicationWorld) {
    world.expect_measure("Center X 0.000 Y 0.000 Z 0.000 mm");
}

// arc-center-point-12 and arc-center-point-13
#[when("the user starts General Dimension and selects the arc radius")]
fn start_general_dimension_on_arc(world: &mut ApplicationWorld) {
    world
        .app()
        .window
        .native
        .view
        .navigate(oblikovati_viewport::ViewportNavigation::Fit { margin: 0.15 })
        .unwrap();
    world.pump(Vec::new());
    world.key(ViewportPhysicalKey::D, false);
    let at = arc_fraction_pixel(world, 0.25);
    world.sketch_click(at);
    world.sketch_click([at[0] - 80, at[1] - 80]);
    world.pump(Vec::new());
    world.pump(Vec::new());
}

#[then("the radius dimension editor opens with 4 mm selected")]
fn radius_editor_opens_four(world: &mut ApplicationWorld) {
    assert!(
        diagnostics::window_geometry("Edit Dimension").is_some(),
        "expected Edit Dimension dialog to open"
    );
    let text = world.window_text("Edit Dimension");
    assert!(text.contains("4mm"), "expected 4mm in {text:?}");
}

#[then("Measure reports radius 5.000 mm, length 7.854 mm and the sketch origin as center")]
fn measure_radius_five_origin(world: &mut ApplicationWorld) {
    world.expect_measure("Radius 5.000 mm");
    world.expect_measure("Length 7.854 mm");
    world.expect_measure("Center X 0.000 Y 0.000 Z 0.000 mm");
}

// arc-center-point-14
#[when("the user creates a center-point arc at the origin with radius 5 mm and sweep 90 degrees")]
fn create_origin_arc_5_90(world: &mut ApplicationWorld) {
    select_tool(world);
    let origin = world.sketch_pixel_of([0., 0.]);
    let pos_x = world.sketch_pixel_of(millimetre_point([5., 0.]));
    let pos_y = world.sketch_pixel_of(millimetre_point([0., 5.]));
    world.sketch_click(origin);
    world.hover(pos_x);
    world.type_text("5");
    world.key(ViewportPhysicalKey::Tab, false);
    world.sketch_click(pos_x);
    world.type_text("90");
    world.key(ViewportPhysicalKey::Tab, false);
    world.sketch_click(pos_y);
    world.escape();
    world.pump(Vec::new());
}

#[then("the arc's radius and sweep annotations are visible")]
fn radius_and_sweep_annotations_visible(world: &mut ApplicationWorld) {
    world.expect_annotation("5");
    world.expect_annotation("90.00");
}
