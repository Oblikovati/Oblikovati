// SPDX-License-Identifier: GPL-2.0-only
//! Offsets of a curve on a surface and in a plane, with a measure of the made curve (#4405).
use crate::{
    steps::{
        advanced_surfacing::{
            edit_panel::set_open_choice,
            geometry_probe::{
                Point3, SAME_POINT_CM, body_edges, edge_key, edge_samples, face_key, feature_body,
                largest, nearest_on_edge, nearest_on_surface,
            },
            shared::{add_named_feature, click_ui_widget, create_cv_curve},
            tool_picks::{accept, begin, made, pick_edge_near, pick_face_near, pick_from_corner},
            tool_windows::fill_field,
        },
        expect,
    },
    world::BddWorld,
};
use cucumber::{given, then, when};
use serde_json::json;

const EDIT_CURVE: &str = "Surface.EditCurve";
const PATCH: &str = "ArchedPatch";
const ON_PATCH: &str = "CurveOnPatch";
const BENT: &str = "TightBend";
/// The distance of each offset, and the largest error of it, in cm.
const OFFSET_CM: f64 = 0.5;
const FIT_CM: f64 = 1e-3;

type Flat = [f64; 2];

/// An arch along Y, with a curve that crosses it at an angle. The curve is the projection of a
/// curve above the patch, thus it lies on the patch.
#[given("a curve-on-surface lies on a curved patch")]
fn given_curve_on_arched_patch(world: &mut BddWorld) {
    let row = |y: f64| [[0.0, y, 0.0], [3.0, y, 3.0], [6.0, y, 3.0], [9.0, y, 0.0]];
    let args = json!({ "uCurves": [row(0.0), row(3.0), row(6.0), row(9.0)] });
    add_named_feature(world, "networkSurface", args, PATCH);
    let above = [
        [1.5, 1.0, 5.0],
        [3.0, 3.0, 5.0],
        [2.0, 6.0, 5.0],
        [3.5, 8.0, 5.0],
    ];
    create_cv_curve(world, "CurveAbovePatch", &above);
    let args = json!({
        "curve": { "referenceKey": edge_key(world, "CurveAbovePatch", 0) },
        "operation": "project",
        "surface": face_key(world, PATCH),
        "plane": "XY Plane"
    });
    add_named_feature(world, "editCurve", args, ON_PATCH);
}

#[when("I offset it by 5 mm on the surface")]
fn when_offset_on_surface(world: &mut BddWorld) {
    let places = edge_samples(world, ON_PATCH, 0, 9);
    begin(world, EDIT_CURVE);
    set_open_choice(world, "Operation", "Offset on Surface");
    // From above, the source of the projection covers the curve on the patch.
    pick_from_corner(world, "Curve", places[4]);
    pick_face_near(world, "Surface", [4.5, 4.5, 2.0]);
    fill_field(world, "Distance", "5 mm");
    accept(world);
}

/// A flat view of the arch keeps each distance along the surface: X becomes the length along the
/// front edge, and Y stays.
#[then(
    "a new curve-on-surface lies on the patch at 5 mm from the original, measured along the surface"
)]
fn then_offset_along_surface(world: &mut BddWorld) {
    let offset = edge_samples(world, &made(world), 0, 41);
    let (gap, _) = nearest_on_surface(world, PATCH, &offset);
    assert!(
        gap <= SAME_POINT_CM,
        "the offset is {gap} cm from the patch"
    );
    let front = front_edge(world);
    let source = unrolled(&front, &edge_samples(world, ON_PATCH, 0, 801));
    for at in unrolled(&front, &offset) {
        let distance = distance_to_line(&source, at);
        let error = (distance - OFFSET_CM).abs();
        assert!(
            error <= FIT_CM,
            "{at:?}: {distance} cm along the surface, expected {OFFSET_CM}"
        );
    }
}

fn front_edge(world: &BddWorld) -> Vec<Point3> {
    let edges = body_edges(world, feature_body(world, PATCH), 801);
    let is_front = |edge: &Vec<Point3>| edge.iter().all(|at| at[1].abs() < SAME_POINT_CM);
    let mut front = edges
        .into_iter()
        .find(is_front)
        .expect("the edge of the arch at Y 0");
    front.sort_by(|a, b| a[0].total_cmp(&b[0]));
    front
}

/// The places with X replaced by the length of `front` from its start to that X.
fn unrolled(front: &[Point3], places: &[Point3]) -> Vec<Flat> {
    let mut lengths = vec![0.0];
    for pair in front.windows(2) {
        let step = (pair[1][0] - pair[0][0]).hypot(pair[1][2] - pair[0][2]);
        lengths.push(lengths[lengths.len() - 1] + step);
    }
    let length = |x: f64| {
        let next = front
            .partition_point(|at| at[0] < x)
            .clamp(1, front.len() - 1);
        let ratio = (x - front[next - 1][0]) / (front[next][0] - front[next - 1][0]);
        lengths[next - 1] + ratio * (lengths[next] - lengths[next - 1])
    };
    places.iter().map(|at| [length(at[0]), at[1]]).collect()
}

fn distance_to_line(line: &[Flat], at: Flat) -> f64 {
    let to_span = |pair: &[Flat]| {
        let (a, along) = (pair[0], [pair[1][0] - pair[0][0], pair[1][1] - pair[0][1]]);
        let square = (along[0] * along[0] + along[1] * along[1]).max(f64::MIN_POSITIVE);
        let ratio = ((at[0] - a[0]) * along[0] + (at[1] - a[1]) * along[1]) / square;
        let ratio = ratio.clamp(0.0, 1.0);
        (at[0] - a[0] - ratio * along[0]).hypot(at[1] - a[1] - ratio * along[1])
    };
    line.windows(2).map(to_span).fold(f64::INFINITY, f64::min)
}

/// The smallest radius of the bend is less than the distance of the offset.
#[given("a curve with a tight bend and Cut Curve Loops on")]
fn given_tight_bend(world: &mut BddWorld) {
    let cvs = [[0.0; 3], [4.0, 6.0, 0.0], [4.2, 6.0, 0.0], [5.0, 0.0, 0.0]];
    create_cv_curve(world, BENT, &cvs);
    begin(world, EDIT_CURVE);
    set_open_choice(world, "Operation", "Offset");
    click_ui_widget(world, "Cut Curve Loops");
    expect::widget_checked(world, &["Cut Curve Loops"], true);
}

/// The curve goes to the right around the bend, thus the inner side is the negative one.
#[when("I offset it inward beyond the bend radius")]
fn when_offset_inward(world: &mut BddWorld) {
    let places = edge_samples(world, BENT, 0, 9);
    pick_edge_near(world, "Curve", places[2]);
    let pressed = world.click_widget_with_role("Plane", "button");
    pressed.unwrap_or_else(|e| panic!("press \"Plane\": {e}"));
    click_ui_widget(world, "XY Plane");
    fill_field(world, "Distance", "-5 mm");
    accept(world);
}

/// An offset with a loop crosses itself, and the places of the loop are too near to the source.
#[then("the result has no self-intersection loop")]
fn then_no_loop(world: &mut BddWorld) {
    let offset = edge_samples(world, &made(world), 0, 401);
    let flat: Vec<Flat> = offset.iter().map(|at| [at[0], at[1]]).collect();
    assert_eq!(first_crossing(&flat), None, "the offset crosses itself");
    let distances = nearest_on_edge(world, BENT, 0, &offset).distances;
    let nearest = distances.iter().copied().fold(f64::INFINITY, f64::min);
    let farthest = largest(&distances);
    assert!(
        nearest >= OFFSET_CM - FIT_CM && farthest <= OFFSET_CM + FIT_CM,
        "expected each place 0.5 cm from the source, got {nearest} to {farthest} cm"
    );
}

/// The first two spans of the polyline that cross each other, without the neighbours.
fn first_crossing(line: &[Flat]) -> Option<(usize, usize)> {
    let last = line.len() - 1;
    let pairs = (0..last).flat_map(|i| (i + 2..last).map(move |j| (i, j)));
    let side = |p: Flat, q: Flat, at: Flat| {
        (q[0] - p[0]) * (at[1] - p[1]) - (q[1] - p[1]) * (at[0] - p[0]) > 0.0
    };
    let crosses = |i: usize, j: usize| {
        let [a, b, c, d] = [line[i], line[i + 1], line[j], line[j + 1]];
        side(a, b, c) != side(a, b, d) && side(c, d, a) != side(c, d, b)
    };
    pairs.into_iter().find(|&(i, j)| crosses(i, j))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_loop_is_a_crossing_of_two_spans() {
        let open = [[0.0, 0.0], [2.0, 0.0], [2.0, 2.0], [0.0, 2.0]];
        assert_eq!(first_crossing(&open), None);
        let looped = [[0.0, 0.0], [2.0, 0.0], [2.0, 2.0], [1.0, -1.0]];
        assert_eq!(first_crossing(&looped), Some((0, 2)));
    }

    #[test]
    fn a_slope_is_longer_than_its_view_from_above() {
        let slope = [[0.0; 3], [3.0, 0.0, 4.0]];
        assert_eq!(unrolled(&slope, &[[1.5, 7.0, 2.0]]), [[2.5, 7.0]]);
    }

    #[test]
    fn the_distance_goes_to_the_nearest_span() {
        assert_eq!(distance_to_line(&[[0.0, 0.0], [4.0, 0.0]], [2.0, 3.0]), 3.0);
    }
}
