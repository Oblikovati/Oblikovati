// SPDX-License-Identifier: GPL-2.0-only
//! The ellipse of Keypoint Curve in the panel and in the file (#4405).
use super::{is_shown, keypoint_shape, scalars};
use crate::{
    feature::surfacing_feature::KeypointShape,
    features::{
        PartFeatureKind as Kind,
        spec::prelude::*,
        test_args_fixture::{Fixture, chosen, fixture, selected, typed},
    },
    vec3,
};
use serde_json::json;

#[test]
fn the_panel_makes_and_shows_an_ellipse() {
    let mut part = fixture();
    let line = json!({ "shape": "line", "points": [[-2, 0, 0], [2, 0, 0]] });
    part.add("keypointCurve", line);
    let values = [
        ("shape", chosen("Ellipse")),
        ("definition", chosen("Axis Endpoints")),
        ("points", selected(["-2,0,0", "2,0,0"])),
        ("ratio", typed("0.5")),
        ("sweep", typed("180 deg")),
    ];
    part.panel(Kind::KeypointCurve, &values);
    let curve = keypoint_shape(part.last()).unwrap().curve().unwrap();
    for (at, place) in [
        (0.0, [-2.0, 0.0, 0.0]),
        (0.5, [0.0, -1.0, 0.0]),
        (1.0, [2.0, 0.0, 0.0]),
    ] {
        assert!(
            vec3::dist(curve.eval(at), place) < 1e-9,
            "{at}: {:?}",
            curve.eval(at)
        );
    }
    for field in ["shape", "definition", "points"] {
        let expected = values.iter().find(|it| it.0 == field).unwrap().1.clone();
        assert_eq!(part.shown(field), expected, "{field}");
    }
    let sweep = scalars(part.last(), part.doc.parameters());
    assert_eq!((sweep[0].label.as_str(), sweep[0].value), ("Sweep", 180.0));
}

#[test]
fn an_ellipse_from_its_center_starts_at_the_second_point() {
    let mut part = fixture();
    part.add(
        "keypointCurve",
        json!({ "shape": "ellipse", "points": [[1, 0, 0], [1, 5, 0]] }),
    );
    let curve = keypoint_shape(part.last()).unwrap().curve().unwrap();
    assert!(vec3::dist(curve.eval(0.0), [1.0, 5.0, 0.0]) < 1e-9);
    assert!(
        vec3::dist(curve.eval(0.25), [-1.5, 0.0, 0.0]) < 1e-9,
        "{:?}",
        curve.eval(0.25)
    );
    assert!(vec3::dist(curve.eval(1.0), curve.eval(0.0)) < 1e-9);
}

#[test]
fn an_ellipse_without_a_plane_or_with_a_wrong_ratio_is_refused() {
    let mut part = fixture();
    let points = json!([[0, 0, 0], [0, 0, 5]]);
    let refused = part.try_add(
        "keypointCurve",
        json!({ "shape": "ellipse", "points": points }),
    );
    assert!(refused.unwrap_err().contains("normal"));
    let args = json!({ "shape": "ellipse", "points": [[0, 0, 0], [5, 0, 0]], "ratio": 1.5 });
    assert!(
        part.try_add("keypointCurve", args)
            .unwrap_err()
            .contains("1.5")
    );
}

#[test]
fn the_panel_shows_the_fields_of_the_shape() {
    let shown = |shape: &str| {
        let values = panel_map([("shape", chosen(shape))]);
        let fields = ["points", "axis", "radius", "ratio", "sweep", "definition"];
        fields
            .into_iter()
            .filter(|field| is_shown(field, &values))
            .collect::<Vec<_>>()
    };
    assert_eq!(shown("Line"), ["points"]);
    assert_eq!(shown("Circle"), ["points", "axis", "radius"]);
    assert_eq!(
        shown("Ellipse"),
        ["points", "axis", "ratio", "sweep", "definition"]
    );
}

/// The two ends of each line, and the undo steps of the part.
fn lines(part: &Fixture) -> Vec<[[f64; 3]; 2]> {
    let features = part.doc.features();
    let shapes = features
        .features()
        .iter()
        .map(|it| keypoint_shape(it.definition()));
    let ends = shapes.filter_map(|shape| match shape? {
        KeypointShape::Line { start, end, .. } => Some([start, end]),
        _ => None,
    });
    ends.collect()
}

#[test]
fn a_closed_polyline_makes_one_line_for_each_side() {
    let mut part = fixture();
    let values = [
        ("mode", chosen("Polyline")),
        ("points", selected(["0,0,0", "4,0,0", "4,3,0"])),
        ("closed", PanelValue::Toggle(true)),
        ("degree", typed("3")),
    ];
    part.panel(Kind::KeypointCurve, &values);
    let (a, b, c) = ([0.0; 3], [4.0, 0.0, 0.0], [4.0, 3.0, 0.0]);
    assert_eq!(lines(&part), [[a, b], [b, c], [c, a]]);
    let curve = keypoint_shape(part.last()).unwrap().curve().unwrap();
    assert_eq!(curve.degree, 3);
}

#[test]
fn a_parallel_line_follows_its_reference() {
    let mut part = fixture();
    part.add(
        "keypointCurve",
        json!({ "shape": "line", "points": [[0, 0, 0], [4, 0, 0]] }),
    );
    let reference = part.doc.features().features().last().unwrap().id().0;
    let reference = format!("feature:{reference}");
    let values = [
        ("mode", chosen("Parallel Line")),
        ("reference", selected([&reference])),
        ("distance", typed("2 cm")),
    ];
    part.panel(Kind::KeypointCurve, &values);
    assert_eq!(part.shown("operation"), chosen("Offset"));
    let zero = [&values[..2], &[("distance", typed("0 cm"))]].concat();
    part.assert_panel_refused(Kind::KeypointCurve, &zero, "not 0");
}

#[test]
fn a_line_at_an_angle_turns_from_its_reference() {
    let mut part = fixture();
    part.add(
        "keypointCurve",
        json!({ "shape": "line", "points": [[0, 0, 0], [0, 4, 0]] }),
    );
    let reference = part.doc.features().features().last().unwrap().id().0;
    let reference = format!("feature:{reference}");
    let values = [
        ("mode", chosen("Line at Angle")),
        ("reference", selected([&reference])),
        ("points", selected(["1,1,0"])),
        ("angle", typed("90 deg")),
        ("length", typed("5 cm")),
    ];
    part.panel(Kind::KeypointCurve, &values);
    let made = lines(&part)[1];
    assert!(vec3::dist(made[1], [-4.0, 1.0, 0.0]) < 1e-9, "{made:?}");
}

#[test]
fn a_line_arc_makes_a_feature_for_each_part() {
    let mut part = fixture();
    let values = [
        ("shape", chosen("Line-arc")),
        ("points", selected(["0,0,0", "4,0,0", "6,2,0"])),
    ];
    part.panel(Kind::KeypointCurve, &values);
    assert_eq!(part.body_count(), 2);
    assert!(matches!(
        keypoint_shape(part.last()),
        Some(KeypointShape::Arc { end, .. }) if vec3::dist(end, [6.0, 2.0, 0.0]) < 1e-9
    ));
}

#[test]
fn a_degree_above_three_is_refused() {
    let mut part = fixture();
    let args = json!({ "shape": "line", "points": [[0, 0, 0], [4, 0, 0]], "degree": 4 });
    let refused = part.try_add("keypointCurve", args).unwrap_err();
    assert!(refused.contains("1, 2 or 3"), "{refused}");
}
