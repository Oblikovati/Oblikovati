// SPDX-License-Identifier: GPL-2.0-only
//! Cloud to Mesh and Geometry Mapping steps (#4304).

use crate::steps::advanced_surfacing::{
    audit::{
        collections::add_flat_patch,
        notes::{recall, remember},
        saved_clouds::attach_cloud,
    },
    curves_ext::{
        derived_curves::assert_no_derived_curve, two_curve_tools::assert_no_combined_curve,
    },
    domain_checks::create_keypoint_line,
    eval::blackbox::assert_accessible_text_contains,
    geometry_probe::{Point3, distance, edge_samples},
    shared::{add_named_feature, click_ui_widget, create_cv_curve},
    subd_mesh_ext::meshes::{distance_to, triangles_of},
    tool_picks::{accept, begin, made},
    tool_windows::{choose_in_tool, fill_field, open_tool},
};
use crate::steps::expect;
use crate::world::BddWorld;
use cucumber::{given, then, when};
use serde_json::json;

const CLOUD: &str = "PanelScan";
const TO_MESH: &str = "Cloud to Mesh";
const MAPPING: &str = "Geometry Mapping";
const LAYOUT: &str = "LayoutCurve";
const TARGET: &str = "MappingTarget";
/// Points of the scan along each side.
const POINTS: usize = 21;
/// Largest distance in cm between a mapped point and its place on the target.
const MAPPED_CM: f64 = 0.01;

/// Points on a panel with a low arch, `spacing` cm apart.
fn scanned_panel(spacing: f64) -> Vec<Point3> {
    let at = |index: usize| {
        let [x, y] = [index % POINTS, index / POINTS].map(|step| step as f64 * spacing);
        [x, y, x * (20.0 * spacing - x) / 100.0]
    };
    (0..POINTS * POINTS).map(at).collect()
}

#[given("a point cloud of a scanned panel")]
fn given_point_cloud_scanned_panel(world: &mut BddWorld) {
    attach_cloud(world, CLOUD, &scanned_panel(0.5));
}

/// Run the tool on the cloud of the scenario.
///
/// # Example
/// `convert_cloud(world);`
pub(crate) fn convert_cloud(world: &mut BddWorld) {
    begin(world, TO_MESH);
    click_ui_widget(world, CLOUD);
    accept(world);
}

#[then("a triangulated mesh through the cloud points is created")]
fn then_triangulated_mesh_created(world: &mut BddWorld) {
    let mesh = made(world);
    let triangles = triangles_of(world, &mesh);
    let points = scanned_panel(0.5);
    let gaps = points.iter().map(|point| distance_to(&triangles, *point));
    let worst = gaps.fold(0.0, f64::max);
    assert!(worst < 0.01, "a cloud point is {worst} cm from the mesh");
}

#[given(regex = r"^a cloud with median spacing ([0-9.]+) mm$")]
fn given_cloud_median_spacing(world: &mut BddWorld, spacing_mm: f64) {
    attach_cloud(world, CLOUD, &scanned_panel(spacing_mm / 10.0));
}

#[when("I click Estimate Tolerances")]
fn when_click_estimate_tolerances(world: &mut BddWorld) {
    open_tool(world, TO_MESH);
    click_ui_widget(world, CLOUD);
    click_ui_widget(world, "Estimate Tolerances");
}

#[then(regex = r"^Vertex Tolerance is ([0-9.]+) and Grouping Tolerance is ([0-9.]+)$")]
fn then_estimated_tolerances(world: &mut BddWorld, vtol: f64, gtol: f64) {
    for (field, expected) in [("Vertex Tolerance", vtol), ("Grouping Tolerance", gtol)] {
        let shown = expect::number_in_field(world, field);
        assert!(
            (shown - expected).abs() < 1e-3,
            "{field}: expected {expected}, got {shown}"
        );
    }
}

#[then(regex = r#"^no curve is created and the prompt reads "([^"]+)"$"#)]
fn then_no_curve_created_prompt(world: &mut BddWorld, expected: String) {
    assert_no_derived_curve(world);
    assert_no_combined_curve(world);
    assert_accessible_text_contains(world, &expected);
}

/// The target is a quarter of a cylinder with the radius 10 cm, thus U is an arc length.
#[given("a planar curve in the XY plane and a curved target surface")]
fn given_planar_curve_and_curved_target(world: &mut BddWorld) {
    let layout = [[0.0; 3], [2.0, 3.0, 0.0], [4.0, 3.0, 0.0], [6.0, 0.0, 0.0]];
    create_cv_curve(world, LAYOUT, &layout);
    let args = json!({
        "shape": "cylinder", "radius": "10 cm", "height": "20 cm"
    });
    add_named_feature(world, "surfacePrimitive", args, TARGET);
}

/// Map the layout to the target with the ranges of the panel in mm.
fn map_layout(world: &mut BddWorld, ranges: &[(&str, f64)]) {
    begin(world, MAPPING);
    for (field, value) in ranges {
        fill_field(world, field, &value.to_string());
    }
    for name in [LAYOUT, TARGET] {
        click_ui_widget(world, name);
    }
    accept(world);
}

#[when("I map world X to U and world Y to V by arc length over the curve's bounding box")]
fn when_map_xy_to_uv(world: &mut BddWorld) {
    choose_in_tool(world, MAPPING, "Mapping Type", "Arc Length Base");
    let high = edge_samples(world, LAYOUT, 0, 101);
    let top = high.iter().map(|point| point[1]).fold(0.0, f64::max);
    let box_mm = [("Map Max U", 60.0), ("Map Max V", top * 10.0)];
    map_layout(world, &box_mm);
}

/// The mapped curve has the same length as the layout, and each point is on the cylinder.
#[then("a curve-on-surface reproduces the curve's layout across the target surface")]
fn then_cos_reproduces_layout(world: &mut BddWorld) {
    let mapped = edge_samples(world, &made(world), 0, 101);
    let off = mapped.iter().map(|[x, y, _]| (x.hypot(*y) - 10.0).abs());
    let off = off.fold(0.0, f64::max);
    assert!(off < MAPPED_CM, "the curve is {off} cm from the target");
    let layout = edge_samples(world, LAYOUT, 0, 101);
    let [expected, read] = [&layout, &mapped].map(|curve| length(curve));
    assert!(
        (expected - read).abs() < 0.05,
        "expected a length of {expected} cm, got {read} cm"
    );
}

fn length(places: &[Point3]) -> f64 {
    places
        .windows(2)
        .map(|pair| distance(pair[0], pair[1]))
        .sum()
}

/// The numbers of the scenario are mm.
#[given(
    regex = r"^a line from x=([\-0-9.]+) to x=([\-0-9.]+) and Map Min U ([0-9.]+), Max U ([0-9.]+)$"
)]
fn given_line_and_map_range(world: &mut BddWorld, x0: f64, x1: f64, min_u: f64, max_u: f64) {
    let [start, end] = [x0, x1].map(|x| [x / 10.0, 0.5, 0.0]);
    create_keypoint_line(world, LAYOUT, start, end);
    add_flat_patch(world, TARGET, [0.0, 10.0], [0.0, 10.0]);
    remember(world, "map-range", &[min_u, max_u]);
}

#[when("I map it onto a surface")]
fn when_map_line_onto_surface(world: &mut BddWorld) {
    let range = recall(world, "map-range");
    map_layout(world, &[("Map Min U", range[0]), ("Map Max U", range[1])]);
}

/// The range of 10 mm covers the full target of 10 cm, thus the scale along U is 10.
#[then(regex = r"^only the part from x=([0-9.]+) to x=([0-9.]+) becomes a curve-on-surface$")]
fn then_clipped_part_becomes_cos(world: &mut BddWorld, exp_x0: f64, exp_x1: f64) {
    let ends = edge_samples(world, &made(world), 0, 2);
    let mut read = [ends[0][0], ends[1][0]];
    read.sort_by(f64::total_cmp);
    for (at, expected) in read.into_iter().zip([exp_x0, exp_x1]) {
        assert!(
            (at - expected).abs() < MAPPED_CM,
            "expected a part from {exp_x0} to {exp_x1} cm on the target, got {read:?}"
        );
    }
}
