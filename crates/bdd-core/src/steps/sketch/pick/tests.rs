// SPDX-License-Identifier: GPL-2.0-only

use super::{
    chooser::candidate,
    dimension_node,
    framing::extent,
    sector::in_sector,
    shapes::{ScreenSketch, Side},
    view::SketchView,
};
use crate::a11y::A11yNode;
use oblikovati_api::{
    types::{ORTHOGRAPHIC_PROJECTION, Point, Vector},
    wire::{CameraView, SketchCoordinateFrameView, SketchEntityInfo},
};

const WINDOW: [i16; 4] = [100, 50, 800, 600];

/// The eye is on +X, thus the sketch X axis (-Z of the model) goes to the right.
fn right_view() -> SketchView {
    let camera = CameraView {
        eye: Point {
            x: 10.0,
            y: 0.0,
            z: 0.0,
        },
        target: Point {
            x: 0.0,
            y: 0.0,
            z: 0.0,
        },
        up: Vector {
            x: 0.0,
            y: 1.0,
            z: 0.0,
        },
        // 60 units of height over 600 pixels: 0.1 cm for each pixel.
        fov: 2.0 * 3.0_f64.atan(),
        projection: ORTHOGRAPHIC_PROJECTION,
    };
    let frame = SketchCoordinateFrameView {
        origin: Some(vec![0.0; 3]),
        x_axis: Some(vec![0.0, 0.0, -1.0]),
        y_axis: Some(vec![0.0, 1.0, 0.0]),
        ..Default::default()
    };
    SketchView::new(&camera, &frame, WINDOW).unwrap()
}

fn entity(kind: &str, points: &[[f64; 2]], radius: f64) -> SketchEntityInfo {
    SketchEntityInfo {
        kind: kind.into(),
        points: Some(points.iter().map(|p| Some(p.to_vec())).collect()),
        radius,
        ..Default::default()
    }
}

/// A rectangle of 10 by 6, and a line that crosses its left side.
fn rectangle_and_line() -> Vec<SketchEntityInfo> {
    let corners = [[0.0, 0.0], [10.0, 0.0], [10.0, 6.0], [0.0, 6.0]];
    let side = |i: usize| entity("line", &[corners[i], corners[(i + 1) % 4]], 0.0);
    let mut entities: Vec<_> = (0..4).map(side).collect();
    entities.push(entity("line", &[[-4.0, 2.0], [4.0, 2.0]], 0.0));
    entities
}

fn assert_near(got: [f64; 2], wanted: [f64; 2]) {
    let gap = (got[0] - wanted[0]).hypot(got[1] - wanted[1]);
    assert!(gap < 1.0e-6, "expected {wanted:?}, got {got:?}");
}

fn node(name: &str, role: &str) -> A11yNode {
    A11yNode {
        name: name.into(),
        role: role.into(),
        bounds: Some([0, 0, 20, 10]),
        enabled: true,
        checked: false,
        focused: false,
        value: String::new(),
        modal: false,
    }
}

#[test]
fn a_sketch_point_is_at_its_pixel() {
    let view = right_view();
    assert_near(view.pixel([0.0, 0.0]).unwrap(), [500.0, 350.0]);
    assert_near(view.pixel([5.0, 2.0]).unwrap(), [550.0, 330.0]);
}

#[test]
fn the_sides_and_the_corner_are_as_the_user_sees_them() {
    let shapes = ScreenSketch::new(&rectangle_and_line(), &right_view());
    assert_eq!(shapes.edge(Side::Top).unwrap()[1], 290.0);
    assert_eq!(shapes.edge(Side::Left).unwrap()[0], 500.0);
    assert_eq!(shapes.edge(Side::Right).unwrap()[0], 600.0);
    assert_near(shapes.upper_left_corner().unwrap(), [500.0, 290.0]);
}

#[test]
fn the_separate_line_is_not_a_side() {
    let shapes = ScreenSketch::new(&rectangle_and_line(), &right_view());
    assert_near(shapes.line_end().unwrap(), [540.0, 330.0]);
    assert_near(shapes.crossing().unwrap(), [500.0, 330.0]);
    let cause = shapes.junction().unwrap_err();
    assert!(cause.contains("branch line"), "{cause}");
}

#[test]
fn a_branch_line_starts_at_the_junction() {
    let mut entities = rectangle_and_line();
    entities.pop();
    entities.push(entity("line", &[[4.0, 6.0], [4.0, 9.0]], 0.0));
    let shapes = ScreenSketch::new(&entities, &right_view());
    assert_near(shapes.junction().unwrap(), [540.0, 290.0]);
}

#[test]
fn a_leader_ends_on_the_arc_below_its_text() {
    let arc = entity("arc", &[[0.0, 0.0], [5.0, 0.0], [0.0, 5.0]], 5.0);
    let shapes = ScreenSketch::new(&[arc], &right_view());
    assert_near(shapes.leader_end([500.0, 250.0]).unwrap(), [500.0, 300.0]);
    let [x, y] = shapes.arc().unwrap();
    assert!(
        x > 500.0 && y < 350.0,
        "expected the first quarter, got [{x}, {y}]"
    );
}

/// A leader at 45 degrees starts below its text, although the text is a little higher (#4430).
#[test]
fn a_leader_at_45_degrees_starts_below_its_text() {
    let arc = entity("arc", &[[0.0, 0.0], [5.0, 0.0], [0.0, 5.0]], 5.0);
    let shapes = ScreenSketch::new(&[arc], &right_view());
    let [center, _] = shapes.arcs[0];
    let text = [center[0] - 200.0, center[1] - 205.0];
    let start = shapes.leader_start(text, [40.0, 10.0]).unwrap();
    assert_near(start, [text[0], text[1] + 10.0]);
    let steep = [center[0] - 100.0, center[1] - 205.0];
    let start = shapes.leader_start(steep, [40.0, 10.0]).unwrap();
    assert_near(start, [steep[0] - 25.0, steep[1]]);
}

#[test]
fn the_bottom_edge_is_the_lowest_side() {
    let shapes = ScreenSketch::new(&rectangle_and_line(), &right_view());
    let [top, bottom] = [Side::Top, Side::Bottom].map(|side| shapes.edge(side).unwrap()[1]);
    assert!(bottom > top, "expected below {top}, got {bottom}");
}

#[test]
fn a_major_arc_has_its_curve_at_the_other_side_of_its_start() {
    let arc = entity("arc", &[[0.0, 0.0], [5.0, 0.0], [0.0, 5.0]], 5.0);
    let shapes = ScreenSketch::new(&[arc], &right_view());
    let [minor, major] = [shapes.arc_near_start(), shapes.major_arc_near_start()];
    let [minor, major] = [minor.unwrap()[1], major.unwrap()[1]];
    assert!(minor < 350.0 && major > 350.0, "got {minor} and {major}");
}

#[test]
fn an_empty_place_is_away_from_each_curve() {
    let shapes = ScreenSketch::new(&rectangle_and_line(), &right_view());
    let window = WINDOW.map(f64::from);
    let first = shapes.empty_place(window, &[]);
    let second = shapes.empty_place(window, &[first]);
    let apart = (first[0] - second[0]).hypot(first[1] - second[1]);
    assert!(
        apart > 40.0,
        "expected two places, got {first:?} and {second:?}"
    );
    assert!(
        first[1] > 390.0,
        "expected a place below the rectangle, got {first:?}"
    );
}

/// Scenario equation-curve-28: the right click on an empty place was on the equation curve (#4430).
#[test]
fn an_empty_place_is_away_from_an_equation_curve_and_a_spline() {
    let view = right_view();
    let usual = ScreenSketch::default().empty_place(WINDOW.map(f64::from), &[]);
    // The curve goes through the place that an empty sketch gives.
    let [x, y] = [(usual[0] - 500.0) / 10.0, (350.0 - usual[1]) / 10.0];
    for kind in ["equationCurve", "spline", "controlSpline"] {
        let curve = entity(kind, &[[x - 5.0, y - 5.0], [x + 5.0, y + 5.0]], 0.0);
        let shapes = ScreenSketch::new(&[curve], &view);
        assert!(shapes.clearance(usual, &[]) < 1.0, "{kind}");
        let place = shapes.empty_place(WINDOW.map(f64::from), &[]);
        assert!(shapes.clearance(place, &[]) > 28.0, "{kind}: {place:?}");
    }
}

#[test]
fn a_sketch_with_no_circle_has_no_pick() {
    let shapes = ScreenSketch::new(&rectangle_and_line(), &right_view());
    let cause = shapes.circle_center().unwrap_err();
    assert!(cause.contains("5 line(s), 0 circle(s)"), "{cause}");
}

#[test]
fn a_dimension_is_found_by_its_value() {
    let nodes = [
        node("20", "button"),
        node("120.000", "label"),
        node("(20.000)", "label"),
    ];
    assert_eq!(dimension_node(&nodes, 20.0).unwrap().name, "(20.000)");
    assert!(dimension_node(&nodes, 2.0).is_none());
}

#[test]
fn a_candidate_is_a_row_of_the_list() {
    let rows = [
        "Curve",
        "Select Other",
        "1. Point (Sketch1)",
        "2. Curve (Sketch1)",
        "3. Curve (Sketch1)",
    ];
    let nodes = rows.map(|name| node(name, "button"));
    assert_eq!(
        candidate(&nodes, "Curve", 1).unwrap().name,
        "3. Curve (Sketch1)"
    );
    assert!(candidate(&nodes[..1], "Curve", 0).is_none());
}

#[test]
fn the_view_frames_all_curves_with_their_radius() {
    let shapes = [
        entity("circle", &[[1.0, 1.0]], 2.0),
        entity("line", &[[0.0, 0.0], [7.0, 1.0]], 0.0),
    ];
    assert_eq!(extent(&shapes), Some(([3.0, 1.0], 8.0)));
    assert_eq!(extent(&[]), None);
}

#[test]
fn a_place_is_in_one_pair_of_sectors_of_two_lines() {
    // The second line goes up to the right on the screen, where y goes down.
    let lines = [[[0.0, 0.0], [100.0, 0.0]], [[300.0, -100.0], [200.0, 0.0]]];
    for (at, degrees) in [
        ([300.0, -20.0], 45.0),
        ([100.0, 20.0], 45.0),
        ([200.0, -80.0], 135.0),
        ([200.0, 80.0], 135.0),
    ] {
        assert!(in_sector(lines, degrees, at), "{at:?} in {degrees}");
        assert!(!in_sector(lines, 180.0 - degrees, at), "{at:?}");
    }
}

#[test]
fn a_text_place_is_free_and_in_the_wanted_sector() {
    let shapes = ScreenSketch {
        lines: vec![
            [[500.0, 400.0], [860.0, 400.0]],
            [[500.0, 300.0], [860.0, 60.0]],
        ],
        ..Default::default()
    };
    let window = [0.0, 0.0, 1280.0, 800.0];
    let lines = [shapes.lines[0], shapes.lines[1]];
    let between = 100.0_f64.atan2(150.0).to_degrees();
    for degrees in [between, 180.0 - between] {
        let place = shapes.place_in_sector(window, &[], degrees).unwrap();
        assert!(in_sector(lines, degrees, place), "{degrees}: {place:?}");
        assert!(place[0] > 0.5 * window[2], "a panel covers {place:?}");
    }
    assert!(shapes.place_in_sector(window, &[], 90.0).is_err());
}
