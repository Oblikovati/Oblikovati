// SPDX-License-Identifier: GPL-2.0-only
//! Point-to-overlapping-line coincidence and Measure span comparison.
use super::*;
use cucumber::{given, then, when};
use oblikovati_model::sketch::{PlanarConstraint, Sketch2D};
use oblikovati_viewport::ViewportPhysicalKey;

fn short_line_endpoints(geometry: &Sketch2D) -> [[f64; 2]; 2] {
    let mut lines: Vec<_> = geometry
        .lines()
        .iter()
        .map(|line| {
            let ends = line
                .endpoints
                .map(|id| geometry.point(id).expect("line endpoint").position);
            let len = (ends[1][0] - ends[0][0]).hypot(ends[1][1] - ends[0][1]);
            (len, ends)
        })
        .collect();
    lines.sort_by(|a, b| a.0.total_cmp(&b.0));
    lines[0].1
}

#[given("the sketch contains one free point and two overlapping collinear segments")]
fn verify_overlap_fixture(world: &mut ApplicationWorld) {
    let geometry = world.edited_geometry();
    assert_eq!(geometry.lines().len(), 2);
    assert_eq!(
        super::coincident_fixtures::free_standalone_points(&geometry).len(),
        1
    );
    world.key(ViewportPhysicalKey::F8, false);
    world.pump(Vec::new());
    world.record_initial_sketch();
}

#[when("the user invoke Coincident and select only the point")]
fn invoke_coincident_select_overlap_point(world: &mut ApplicationWorld) {
    let free = super::coincident_fixtures::free_standalone_points(&world.edited_geometry());
    assert_eq!(free.len(), 1);
    super::coincident_segments::invoke_coincident(world);
    let pixel = world.sketch_pixel_of(free[0].position);
    world.sketch_click(pixel);
}

#[then("the command requests a second curve or point")]
fn command_requests_second(world: &mut ApplicationWorld) {
    world.expect_status("Coincident: Select second curve or point");
    assert_eq!(world.state().sketch_selection.entities.len(), 1);
}

#[then("Ready returns without visible point movement")]
fn ready_without_point_movement(world: &mut ApplicationWorld) {
    assert!(world.state().sketch_at_ready);
    let before = &world
        .observed_sketch
        .as_ref()
        .expect("recorded sketch")
        .geometry;
    let initial = super::coincident_fixtures::free_standalone_points(before)[0];
    let current = world.edited_geometry();
    let now = current.point(initial.id).expect("free point").position;
    assert!((now[0] - initial.position[0]).hypot(now[1] - initial.position[1]) < 1e-9);
}

#[when("the user invoke Coincident, select the point, then select a line interior in the overlap")]
fn constrain_point_to_overlap_line(world: &mut ApplicationWorld) {
    let geometry = world.edited_geometry();
    let free = super::coincident_fixtures::free_standalone_points(&geometry)[0];
    let ends = short_line_endpoints(&geometry);
    let interior = [
        ends[0][0] * 0.7 + ends[1][0] * 0.3,
        ends[0][1] * 0.7 + ends[1][1] * 0.3,
    ];
    super::coincident_segments::invoke_coincident(world);
    let p_px = world.sketch_pixel_of(free.position);
    let l_px = world.sketch_pixel_of(interior);
    world.sketch_click(p_px);
    world.sketch_click(l_px);
}

#[then("the point lies on the supporting line and a Coincident marker appears")]
#[then("the constrained position returns")]
fn point_on_supporting_line(world: &mut ApplicationWorld) {
    let before = &world
        .observed_sketch
        .as_ref()
        .expect("recorded sketch")
        .geometry;
    let initial = super::coincident_fixtures::free_standalone_points(before)[0];
    let current = world.edited_geometry();
    assert!(
        current
            .constraints()
            .iter()
            .any(|item| matches!(item.relation, PlanarConstraint::PointOnLine { point, .. } if point == initial.id)),
        "expected PointOnLine constraint for {:?}",
        initial.id
    );
    let pos = current
        .point(initial.id)
        .expect("constrained point")
        .position;
    let ends = short_line_endpoints(&current);
    let dx = ends[1][0] - ends[0][0];
    let dy = ends[1][1] - ends[0][1];
    let dist = ((pos[0] - ends[0][0]) * dy - (pos[1] - ends[0][1]) * dx).abs() / dx.hypot(dy);
    assert!(dist < 1e-6, "point not on supporting line: dist={dist}");
    world.expect_annotation("C");
}

#[when("the user press Escape then Ctrl+Z")]
fn escape_then_undo(world: &mut ApplicationWorld) {
    world.escape();
    world.pump(Vec::new());
    world.undo();
}

#[then("the original visible point position returns")]
fn original_point_position_returns(world: &mut ApplicationWorld) {
    let before = &world
        .observed_sketch
        .as_ref()
        .expect("recorded sketch")
        .geometry;
    let initial = super::coincident_fixtures::free_standalone_points(before)[0];
    let current = world.edited_geometry();
    assert_eq!(current.geometric_constraints().count(), 0);
    let now = current.point(initial.id).expect("free point").position;
    assert!((now[0] - initial.position[0]).hypot(now[1] - initial.position[1]) < 1e-6);
}

#[when("the user measure the point and the 17.120 mm segment")]
fn measure_point_and_short_segment(world: &mut ApplicationWorld) {
    let before = &world
        .observed_sketch
        .as_ref()
        .expect("recorded sketch")
        .geometry;
    let free_id = super::coincident_fixtures::free_standalone_points(before)[0].id;
    let current = world.edited_geometry();
    let pos = current.point(free_id).expect("constrained point").position;
    let ends = short_line_endpoints(&current);
    let interior = [
        ends[0][0] * 0.7 + ends[1][0] * 0.3,
        ends[0][1] * 0.7 + ends[1][1] * 0.3,
    ];
    world.key(ViewportPhysicalKey::M, false);
    let p_px = world.sketch_pixel_of(pos);
    let l_px = world.sketch_pixel_of(interior);
    world.sketch_click(p_px);
    world.sketch_click(l_px);
}

#[then("Measure identifies a Point and a Curve of length 17.120 mm")]
fn measure_identifies_point_and_short_curve(world: &mut ApplicationWorld) {
    world.expect_measure("Selection 1: Point");
    world.expect_measure("Selection 2: Curve");
    world.expect_measure("Length 17.120 mm");
}

#[then("the minimum distance is 0.000 mm at displayed precision")]
fn minimum_distance_zero(world: &mut ApplicationWorld) {
    world.expect_measure("Minimum distance 0.000 mm");
}

#[then("the maximum distance is 23.939 mm")]
fn maximum_distance_recorded(world: &mut ApplicationWorld) {
    world.expect_measure("Maximum distance 23.939 mm");
}

#[given("the point-to-line Coincident relation is retained")]
fn verify_retained_point_on_line(world: &mut ApplicationWorld) {
    let geometry = world.edited_geometry();
    assert!(
        geometry
            .constraints()
            .iter()
            .any(|item| matches!(item.relation, PlanarConstraint::PointOnLine { .. })),
        "expected retained PointOnLine constraint"
    );
}

#[when("the user use Measure to select the two recorded line-span locations")]
fn measure_line_span_endpoints(world: &mut ApplicationWorld) {
    let ends = short_line_endpoints(&world.edited_geometry());
    world.key(ViewportPhysicalKey::M, false);
    for end in ends {
        let px = world.sketch_pixel_of(end);
        world.sketch_click(px);
    }
}

#[then(
    "their displayed Point positions are (0.000, -19.874, 32.017) and (0.000, -29.952, 18.178) millimetres"
)]
fn displayed_span_positions(world: &mut ApplicationWorld) {
    world.expect_measure("Position X 0.000 Y -19.874 Z 32.017 mm");
    world.expect_measure("Position X 0.000 Y -29.952 Z 18.178 mm");
}

#[then("their separation is 17.120 mm")]
fn displayed_span_separation(world: &mut ApplicationWorld) {
    world.expect_measure("Minimum distance 17.120 mm");
}

#[then("the selected short Curve also measures 17.120 mm")]
fn measure_short_curve_also(world: &mut ApplicationWorld) {
    let ends = short_line_endpoints(&world.edited_geometry());
    let interior = [
        ends[0][0] * 0.7 + ends[1][0] * 0.3,
        ends[0][1] * 0.7 + ends[1][1] * 0.3,
    ];
    world.sketch_click([1100, 650]);
    let px = world.sketch_pixel_of(interior);
    world.sketch_click(px);
    world.expect_measure("Selection 1: Curve");
    world.expect_measure("Length 17.120 mm");
}

#[then(
    "interpreting those measured points as endpoints, a projection of the constrained point falls beyond the first end of the span"
)]
fn projection_beyond_first_end(world: &mut ApplicationWorld) {
    let geometry = world.edited_geometry();
    let free = super::coincident_fixtures::free_standalone_points(&geometry)[0].position;
    let ends = short_line_endpoints(&geometry);
    let dx = ends[1][0] - ends[0][0];
    let dy = ends[1][1] - ends[0][1];
    let t = ((free[0] - ends[0][0]) * dx + (free[1] - ends[0][1]) * dy) / (dx * dx + dy * dy);
    assert!(
        t < 0.0,
        "expected projection parameter t < 0 (beyond first end), got t={t}"
    );
}
