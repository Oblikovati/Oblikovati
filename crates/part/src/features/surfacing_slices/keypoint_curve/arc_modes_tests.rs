// SPDX-License-Identifier: GPL-2.0-only
use super::*;
use crate::features::{
    PartFeatureKind as Kind,
    surfacing_slices::keypoint_curve::keypoint_shape,
    test_args_fixture::{Fixture, chosen, fixture, selected, typed},
};

const ARC: RadiusArc = RadiusArc {
    start: [0.0; 3],
    end: [2.0, 0.0, 0.0],
    radius: 1.25,
    normal: [0.0, 0.0, 1.0],
    side: None,
    is_major: false,
};

/// The poles of the last curve of the part.
fn poles(part: &Fixture) -> Vec<[f64; 3]> {
    let shape = keypoint_shape(part.last()).unwrap();
    shape.curve().unwrap().control_points
}

#[test]
fn the_side_and_the_major_sweep_choose_one_of_four_arcs() {
    // The centers are 0.75 cm from the line, because 1.25² = 1² + 0.75².
    let (above, below) = (Some([5.0, 0.1, 3.0]), Some([1.0, -0.1, 0.0]));
    for (side, is_major, height) in [
        (None, false, 0.5),
        (above, false, 0.5),
        (below, false, -0.5),
        (above, true, 2.0),
        (below, true, -2.0),
    ] {
        let middle = RadiusArc {
            side,
            is_major,
            ..ARC
        }
        .middle()
        .unwrap();
        assert!(
            dist(middle, [1.0, height, 0.0]) < 1e-12,
            "{side:?} {middle:?}"
        );
    }
}

#[test]
fn a_radius_below_half_of_the_distance_is_refused() {
    let refused = RadiusArc { radius: 0.9, ..ARC }.middle().unwrap_err();
    assert!(
        refused.contains("0.9") && refused.contains("1 cm"),
        "{refused}"
    );
    let half = RadiusArc { radius: 1.0, ..ARC }.middle().unwrap();
    assert!(dist(half, [1.0, 1.0, 0.0]) < 1e-12, "{half:?}");
}

#[test]
fn points_on_the_axis_have_no_side() {
    let end = [0.0, 0.0, 2.0];
    assert!(
        RadiusArc { end, ..ARC }
            .middle()
            .unwrap_err()
            .contains("plane")
    );
}

#[test]
fn the_panel_makes_an_arc_of_two_points_and_a_radius() {
    let mut part = fixture();
    let values = [
        ("shape", chosen("Arc")),
        ("arc_mode", chosen(ARC_MODES[1].0)),
        ("points", selected(["0,0,0", "2,0,0"])),
        ("radius", typed("12.5 mm")),
        ("side", selected(["1,-4,0"])),
    ];
    part.panel(Kind::KeypointCurve, &values);
    let low = poles(&part).iter().map(|at| at[1]).fold(0.0, f64::min);
    assert!(low < -0.5, "expected an arc below the line, got {low}");
}

#[test]
fn a_tangent_arc_continues_both_ends_of_a_line() {
    for (start, leaves) in [("4,0,0", [1.0, 0.0, 0.0]), ("0,0,0", [-1.0, 0.0, 0.0])] {
        let mut part = fixture();
        let line = json!({ "shape": "line", "points": [[0, 0, 0], [4, 0, 0]] });
        part.add("keypointCurve", line);
        let values = [
            ("shape", chosen("Arc")),
            ("arc_mode", chosen(ARC_MODES[2].0)),
            ("points", selected([start, "2,3,0"])),
        ];
        part.panel(Kind::KeypointCurve, &values);
        let poles = poles(&part);
        let first = normalize(sub(poles[1], poles[0]), CONFUSION_TOL).unwrap();
        assert!(dist(first, leaves) < 1e-9, "{start}: {first:?}");
    }
}

#[test]
fn a_tangent_arc_needs_the_end_of_a_curve() {
    let mut part = fixture();
    let values = [
        ("shape", chosen("Arc")),
        ("arc_mode", chosen(ARC_MODES[2].0)),
        ("points", selected(["1,1,0", "2,3,0"])),
    ];
    part.assert_panel_refused(Kind::KeypointCurve, &values, "expected the end");
}

#[test]
fn a_concentric_arc_has_the_center_of_the_circle_and_the_radius_of_its_start() {
    let about = [[1.0, 0.0, 5.0], [0.0, 0.0, 1.0]];
    // The start and the end are not in the plane of the circle.
    for (is_major, middle) in [(false, [1.0, 2.0, 5.0]), (true, [1.0, -2.0, 5.0])] {
        let points = around(about, [3.0, 0.0, 0.0], [-7.0, 0.0, 9.0], is_major).unwrap();
        for (found, place) in points
            .iter()
            .zip([[3.0, 0.0, 5.0], middle, [-1.0, 0.0, 5.0]])
        {
            assert!(dist(*found, place) < 1e-12, "{found:?} {place:?}");
        }
    }
    let quarter = around(about, [3.0, 0.0, 5.0], [1.0, 9.0, 5.0], false).unwrap();
    assert!(dist(quarter[1], [1.0 + 2.0_f64.sqrt(), 2.0_f64.sqrt(), 5.0]) < 1e-12);
    let refused = around(about, [1.0, 0.0, 7.0], [3.0, 0.0, 5.0], false).unwrap_err();
    assert!(refused.contains("beside the center"), "{refused}");
}

#[test]
fn the_panel_makes_a_concentric_arc_about_a_picked_arc_and_refuses_a_line() {
    let mut part = fixture();
    let arc = json!({ "shape": "arc", "points": [[1, 0, 0], [0, 1, 0], [-1, 0, 0]] });
    part.add("keypointCurve", arc);
    let line = json!({ "shape": "line", "points": [[0, 0, 0], [4, 0, 0]] });
    part.add("keypointCurve", line);
    let bodies = part.eval.evaluate(&mut part.doc).unwrap();
    let count = bodies.evaluation().ordered_bodies().count();
    let values = |body: usize| {
        [
            ("shape", chosen("Arc")),
            ("arc_mode", chosen(ARC_MODES[3].0)),
            ("round", selected([format!("body/{body}/edge/0").as_str()])),
            ("points", selected(["3,0,0", "0,8,0"])),
        ]
    };
    part.assert_panel_refused(
        Kind::KeypointCurve,
        &values(count - 1),
        "an arc or a circle",
    );
    part.panel(Kind::KeypointCurve, &values(count - 2));
    let poles = poles(&part);
    assert!(dist(poles[0], [3.0, 0.0, 0.0]) < 1e-6, "{poles:?}");
    assert!(
        dist(poles[poles.len() - 1], [0.0, 3.0, 0.0]) < 1e-6,
        "{poles:?}"
    );
}
