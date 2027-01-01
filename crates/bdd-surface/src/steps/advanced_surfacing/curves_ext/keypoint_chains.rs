// SPDX-License-Identifier: GPL-2.0-only
//! Polylines, parallel lines, and chains of lines and arcs from the live tools (#4405).

use crate::{
    steps::{
        advanced_surfacing::{
            domain_checks::create_keypoint_line,
            geometry_probe::{
                Point3, SAME_POINT_CM, distance, dot, edge_poles, edge_samples, edit_arguments,
                minus,
            },
            shared::submit_line,
            tool_picks::{accept, begin, made, new_features, pick_edge_near},
        },
        drawing::panel_fields::enter_text,
        expect,
    },
    world::BddWorld,
};
use cucumber::{given, then, when};
use serde_json::json;

const REFERENCE: &str = "KpRefLine";
/// Three vertices in mm of the polyline that comes back to its first vertex.
const TRIANGLE: [[i32; 2]; 3] = [[0, 0], [200, 0], [100, 150]];
/// The cosine of the largest angle, 1e-6 rad, between two tangents that are equal.
const SAME_DIRECTION: f64 = 1e-12; // tol:angular

fn open_lines(world: &mut BddWorld, mode: &str) {
    begin(world, "Surface.KeypointLines");
    let chosen = world.click_widget_with_role(mode, "radio button");
    chosen.unwrap_or_else(|cause| panic!("the mode {mode:?}: {cause}"));
    expect::radio_chosen(world, mode);
}

/// Type each place, in mm, as the user does for a place without geometry.
pub(super) fn type_places(world: &mut BddWorld, places: &[[i32; 2]]) {
    for [x, y] in places {
        submit_line(world, &format!("{x},{y},0"));
    }
}

fn draw_parallel(world: &mut BddWorld, distance: &str) {
    open_lines(world, "Parallel Line");
    pick_edge_near(world, "Reference Line", [5.0, 0.0, 0.0]);
    enter_text(world, "Distance", distance);
    accept(world);
}

#[when("I create a polyline through four points")]
fn when_polyline_of_four_points(world: &mut BddWorld) {
    open_lines(world, "Polyline");
    type_places(world, &[[0, 0], [100, 0], [200, 100], [300, 100]]);
    accept(world);
}

#[given("I am drawing a polyline with three vertices")]
fn given_polyline_in_work(world: &mut BddWorld) {
    open_lines(world, "Polyline");
    type_places(world, &TRIANGLE);
}

#[when("I pick the first vertex again")]
fn when_first_vertex_again(world: &mut BddWorld) {
    type_places(world, &TRIANGLE[..1]);
    accept(world);
}

#[when("I create a parallel line at a distance of 10 mm")]
fn when_parallel_line(world: &mut BddWorld) {
    draw_parallel(world, "10 mm");
}

#[given("a parallel line offset 5 mm from a reference line")]
fn given_parallel_line(world: &mut BddWorld) {
    create_keypoint_line(world, REFERENCE, [0.0; 3], [10.0, 0.0, 0.0]);
    draw_parallel(world, "5 mm");
}

/// The new place is turned also, thus a copy of the old line does not stay parallel.
#[when("I move the reference line")]
fn when_reference_moves(world: &mut BddWorld) {
    let places = json!({ "points": [[0, 3, 0], [8, 9, 0]] });
    edit_arguments(world, REFERENCE, &places);
}

#[when("I place points that alternate line and arc segments")]
fn when_line_arc_chain(world: &mut BddWorld) {
    begin(world, "Surface.KeypointLineArc");
    type_places(world, &[[0, 0], [100, 0], [150, 50], [150, 120]]);
    accept(world);
}

#[given("a line segment ending at the origin along X")]
fn given_line_to_origin(world: &mut BddWorld) {
    begin(world, "Surface.KeypointLineArc");
    type_places(world, &[[-100, 0], [0, 0]]);
}

/// The second part of this tool is an arc.
#[when("in arc mode I pick a point further along X")]
fn when_arc_straight_ahead(world: &mut BddWorld) {
    type_places(world, &[[150, 0]]);
    accept(world);
}

/// The control vertices of each new curve. Each curve starts where the one before it ends.
fn chain(world: &BddWorld, count: usize) -> Vec<Vec<Point3>> {
    let names = new_features(world);
    let parts: Vec<Vec<Point3>> = names
        .iter()
        .map(|name| edge_poles(world, name, 0))
        .collect();
    assert_eq!(parts.len(), count, "the curves of the chain: {names:?}");
    for pair in parts.windows(2) {
        let gap = distance(pair[0][pair[0].len() - 1], pair[1][0]);
        assert!(gap <= SAME_POINT_CM, "a gap of {gap} cm in {parts:?}");
    }
    parts
}

fn assert_straight(part: &[Point3], ends: [Point3; 2]) {
    let gaps = [
        distance(part[0], ends[0]),
        distance(part[part.len() - 1], ends[1]),
    ];
    let is_same = part.len() == 2 && gaps.iter().all(|gap| *gap <= SAME_POINT_CM);
    assert!(is_same, "expected the line {ends:?}, got {part:?}");
}

#[then("three connected straight segments are created, each with editable keypoints")]
fn then_three_segments(world: &mut BddWorld) {
    let places = [
        [0.0; 3],
        [10.0, 0.0, 0.0],
        [20.0, 10.0, 0.0],
        [30.0, 10.0, 0.0],
    ];
    for (part, ends) in chain(world, 3).iter().zip(places.windows(2)) {
        assert_straight(part, [ends[0], ends[1]]);
    }
    let middle = new_features(world).remove(1);
    edit_arguments(
        world,
        &middle,
        &json!({ "points": [[10, 0, 0], [20, 5, 0]] }),
    );
    assert_straight(
        &edge_poles(world, &middle, 0),
        [places[1], [20.0, 5.0, 0.0]],
    );
}

/// The new curves are straight lines of two control vertices from corner to corner, and the last
/// one comes back to the first corner.
pub(super) fn assert_closed_chain(world: &BddWorld, corners: &[Point3]) {
    let next = corners.iter().cycle().skip(1);
    let parts = chain(world, corners.len());
    for (part, ends) in parts.iter().zip(corners.iter().zip(next)) {
        assert_straight(part, [*ends.0, *ends.1]);
    }
}

#[then("a closed polyline is created")]
fn then_closed_polyline(world: &mut BddWorld) {
    let parts = chain(world, 3);
    let first = TRIANGLE[0].map(|mm| f64::from(mm) / 10.0);
    assert_straight(&parts[2], [parts[1][1], [first[0], first[1], 0.0]]);
}

/// Each place of the new line is at the distance `wanted`, in cm, from the line `reference`.
fn assert_parallel(world: &BddWorld, reference: &str, wanted: f64) {
    let ends = edge_poles(world, reference, 0);
    let along = minus(ends[1], ends[0]);
    let length = dot(along, along).sqrt();
    for place in edge_samples(world, &made(world), 0, 5) {
        let to = minus(place, ends[0]);
        let beside = (along[0] * to[1] - along[1] * to[0]).abs() / length;
        let is_beside = (beside - wanted).abs() <= SAME_POINT_CM && to[2].abs() <= SAME_POINT_CM;
        assert!(
            is_beside,
            "expected {wanted} cm from {ends:?}, got {beside} at {place:?}"
        );
    }
}

#[then("a new line parallel to the first lies 10 mm away")]
fn then_parallel_line(world: &mut BddWorld) {
    assert_parallel(world, "KpLine1", 1.0);
}

#[then("the parallel line stays 5 mm from it")]
fn then_parallel_line_follows(world: &mut BddWorld) {
    assert_parallel(world, REFERENCE, 0.5);
}

#[then("a tangent-continuous chain of lines and arcs is created")]
fn then_tangent_chain(world: &mut BddWorld) {
    let parts = chain(world, 3);
    let counts = [parts[0].len() == 2, parts[1].len() > 2, parts[2].len() == 2];
    assert_eq!(
        counts, [true; 3],
        "expected a line, an arc and a line: {parts:?}"
    );
    for pair in parts.windows(2) {
        let last = pair[0].len() - 1;
        let arriving = minus(pair[0][last], pair[0][last - 1]);
        let leaving = minus(pair[1][1], pair[1][0]);
        let cosine =
            dot(arriving, leaving) / (dot(arriving, arriving) * dot(leaving, leaving)).sqrt();
        assert!(
            1.0 - cosine <= SAME_DIRECTION,
            "a corner: cosine {cosine} in {parts:?}"
        );
    }
}

#[then("a line segment is created")]
fn then_line_in_arc_mode(world: &mut BddWorld) {
    assert_straight(&chain(world, 2)[1], [[0.0; 3], [15.0, 0.0, 0.0]]);
}
