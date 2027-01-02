// SPDX-License-Identifier: GPL-2.0-only
//! Curves and surfaces that a detach tool must divide into pieces (#4405).

use crate::{
    steps::{
        advanced_surfacing::{
            assertions::live_bodies,
            audit::drawn_panels::{click_place, look_down_at},
            domain_checks::{create_keypoint_circle, create_keypoint_line},
            geometry_probe::{Point3, SAME_POINT_CM, body_edges, distance, edge_samples},
            shared::{add_named_feature, list_model_features, start_named_tool},
            tool_picks::{accept, begin, made, pick_edge_near, pick_face_near},
        },
        expect,
    },
    world::BddWorld,
};
use cucumber::{given, then, when};
use serde_json::json;

type Line = [Point3; 2];

/// Places on each line, with its two ends.
const PLACES: usize = 9;
const VIEW_CENTER: Point3 = [5.0, 5.0, 0.0];

const PAIRWISE_LINES: [Line; 3] = [
    [[0.0, 2.0, 0.0], [10.0, 2.0, 0.0]],
    [[2.0, 0.0, 0.0], [6.0, 8.0, 0.0]],
    [[8.0, 0.0, 0.0], [4.0, 8.0, 0.0]],
];

const MIDPOINT_LINES: [Line; 2] = [
    [[0.0, 5.0, 0.0], [10.0, 5.0, 0.0]],
    [[5.0, 0.0, 0.0], [5.0, 10.0, 0.0]],
];

fn create_lines(world: &mut BddWorld, lines: &[Line]) {
    for (index, [start, end]) in lines.iter().enumerate() {
        create_keypoint_line(world, &format!("CrossLine{index}"), *start, *end);
    }
}

#[given("three curves crossing pairwise")]
fn given_three_curves_crossing_pairwise(world: &mut BddWorld) {
    create_lines(world, &PAIRWISE_LINES);
}

#[given("two straight lines crossing at their midpoints")]
fn given_two_lines_crossing_midpoints(world: &mut BddWorld) {
    create_lines(world, &MIDPOINT_LINES);
}

#[when("I intersect and detach them")]
fn when_intersect_and_detach(world: &mut BddWorld) {
    let lines: Vec<_> = live_bodies(world)
        .into_iter()
        .flat_map(|body| body_edges(world, body, PLACES))
        .collect();
    start_named_tool(world, "Intersect Curves and Detach");
    look_down_at(world, VIEW_CENTER);
    for line in &lines {
        // No other line comes near this place.
        click_place(world, line[1]);
    }
    expect::status(world, &[&format!("{} items selected", lines.len())]);
    world.tap_key("enter").expect("press Enter");
}

/// Fraction along `line`, in the XY plane, where `other` crosses it between its two ends.
fn crossing(line: Line, other: Line) -> Option<f64> {
    let run = |[start, end]: Line| [end[0] - start[0], end[1] - start[1]];
    let cross = |a: [f64; 2], b: [f64; 2]| a[0] * b[1] - a[1] * b[0];
    let gap = run([line[0], other[0]]);
    let turn = cross(run(line), run(other));
    let at = cross(gap, run(other)) / turn;
    let on_other = cross(gap, run(line)) / turn;
    let inside = |t: f64| t > 0.0 && t < 1.0;
    (inside(at) && inside(on_other)).then_some(at)
}

/// The pieces of `line` between its ends and the places where the other lines cross it.
fn pieces_of(line: Line, lines: &[Line]) -> Vec<Line> {
    let mut stops: Vec<_> = lines.iter().filter_map(|o| crossing(line, *o)).collect();
    stops.extend([0.0, 1.0]);
    stops.sort_by(f64::total_cmp);
    let place = |t: f64| [0, 1, 2].map(|i| line[0][i] + t * (line[1][i] - line[0][i]));
    stops
        .windows(2)
        .map(|pair| [place(pair[0]), place(pair[1])])
        .collect()
}

fn same_piece(a: Line, b: Line) -> bool {
    let near = |p: Point3, q: Point3| distance(p, q) <= SAME_POINT_CM;
    (near(a[0], b[0]) && near(a[1], b[1])) || (near(a[0], b[1]) && near(a[1], b[0]))
}

/// The curves in the document are the pieces of `lines`, and there are no other curves.
fn assert_split_at_crossings(world: &BddWorld, lines: &[Line]) {
    let expected: Vec<_> = lines.iter().flat_map(|l| pieces_of(*l, lines)).collect();
    let found: Vec<_> = live_bodies(world)
        .into_iter()
        .flat_map(|body| body_edges(world, body, 2))
        .map(|ends| [ends[0], ends[1]])
        .collect();
    let missing = expected
        .iter()
        .find(|e| !found.iter().any(|f| same_piece(**e, *f)));
    assert!(
        missing.is_none() && found.len() == expected.len(),
        "expected the pieces {expected:?}, got {found:?}"
    );
}

#[then("each curve is split at its crossings into separate segments")]
fn then_each_curve_split_into_segments(world: &mut BddWorld) {
    assert_split_at_crossings(world, &PAIRWISE_LINES);
}

#[then("four line segments exist")]
fn then_four_line_segments_exist(world: &mut BddWorld) {
    assert_split_at_crossings(world, &MIDPOINT_LINES);
}

const CIRCLE: &str = "ClosedCircle";
const RADIUS_CM: f64 = 2.0;
/// Where the circle starts, and the place at the middle of its parameter range.
const START: Point3 = [0.0, -RADIUS_CM, 0.0];
const MIDDLE: Point3 = [0.0, RADIUS_CM, 0.0];
const POINTS: usize = 9;

#[given("a closed periodic circle")]
fn given_closed_circle(world: &mut BddWorld) {
    create_keypoint_circle(world, CIRCLE, "20 mm");
    assert_ends_at(&edge_samples(world, CIRCLE, 0, POINTS), START);
}

#[given("a single untrimmed patch")]
fn given_untrimmed_patch(world: &mut BddWorld) {
    let row = |y: f64| [0.0, 5.0, 10.0].map(|x| [x, y, 0.0]);
    let args = json!({ "uCurves": [row(0.0), row(5.0), row(10.0)] });
    add_named_feature(world, "networkSurface", args, "Patch");
}

#[when("I detach it at one parameter")]
fn when_detach_circle(world: &mut BddWorld) {
    begin(world, "Detach");
    pick_edge_near(world, "Curve", [RADIUS_CM, 0.0, 0.0]);
    accept_in_middle(world);
}

#[when("I detach it along an interior isoparm at its middle")]
fn when_detach_patch(world: &mut BddWorld) {
    begin(world, "Detach");
    pick_face_near(world, "Surface", [5.0, 5.0, 0.0]);
    accept_in_middle(world);
}

fn accept_in_middle(world: &mut BddWorld) {
    expect::field_value(world, "Parameter", "0.5");
    accept(world);
}

fn assert_ends_at(points: &[Point3], place: Point3) {
    let ends = [points[0], points[points.len() - 1]];
    let is_there = ends
        .iter()
        .all(|end| distance(*end, place) <= SAME_POINT_CM);
    assert!(is_there, "expected both ends at {place:?}, got {ends:?}");
}

/// The curve goes one time around the same circle, and its two ends are at the place of the
/// detach. The arcs of the circle meet on the axes, thus each second point is there.
#[then("one open curve with the same shape results")]
fn then_one_open_curve(world: &mut BddWorld) {
    let name = made(world);
    assert_eq!(live_bodies(world).len(), 1, "the open curve and no source");
    let points = edge_samples(world, &name, 0, POINTS);
    assert_ends_at(&points, MIDDLE);
    for at in &points {
        let gap = (distance(*at, [0.0; 3]) - RADIUS_CM).abs();
        assert!(gap <= SAME_POINT_CM, "{name}: {at:?} is {gap} cm off");
    }
    let corners = [[-RADIUS_CM, 0.0, 0.0], START, [RADIUS_CM, 0.0, 0.0]];
    for (at, corner) in points[2..].iter().step_by(2).zip(corners) {
        assert!(distance(*at, corner) <= SAME_POINT_CM, "{name}: {points:?}");
    }
}

#[then("two patches replace the original and meet along the former isoparm")]
fn then_two_patches_meet_at_isoparm(world: &mut BddWorld) {
    let bodies = live_bodies(world);
    let features = list_model_features(world);
    let [first, second] = bodies.as_slice() else {
        panic!("expected two patches in place of the original, got {features:?}");
    };
    let ends = |name: &str, count: i64| -> Vec<Line> {
        let edges = 0..usize::try_from(count).expect("edge count");
        let samples = edges.map(|index| edge_samples(world, name, index, 2));
        samples.map(|s| [s[0], s[1]]).collect()
    };
    let near = ends(&first.feature_name, first.edges);
    let far = ends(&second.feature_name, second.edges);
    let shared = near.iter().any(|a| far.iter().any(|b| same_piece(*a, *b)));
    assert!(shared, "expected a common edge, got {near:?} and {far:?}");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_line_of_a_pairwise_crossing_has_three_pieces() {
        for line in PAIRWISE_LINES {
            assert_eq!(pieces_of(line, &PAIRWISE_LINES).len(), 3, "{line:?}");
        }
    }

    #[test]
    fn a_crossing_at_the_midpoint_divides_a_line_into_halves() {
        let [across, _] = MIDPOINT_LINES;
        let halves = pieces_of(across, &MIDPOINT_LINES);
        let middle = [5.0, 5.0, 0.0];
        assert_eq!(halves, [[across[0], middle], [middle, across[1]]]);
    }

    #[test]
    fn a_piece_is_the_same_in_the_opposite_direction() {
        let [start, end] = MIDPOINT_LINES[0];
        assert!(same_piece([start, end], [end, start]));
        assert!(!same_piece([start, end], MIDPOINT_LINES[1]));
    }
}
