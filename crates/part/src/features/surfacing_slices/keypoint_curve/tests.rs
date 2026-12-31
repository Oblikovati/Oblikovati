// SPDX-License-Identifier: GPL-2.0-only
//! The ellipse of Keypoint Curve in the panel and in the file (#4405).
use super::{is_shown, keypoint_shape, scalars};
use crate::{
    features::{
        PartFeatureKind as Kind,
        spec::prelude::*,
        test_args_fixture::{chosen, fixture, selected, typed},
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
