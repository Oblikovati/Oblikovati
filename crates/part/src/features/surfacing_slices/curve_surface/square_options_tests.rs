// SPDX-License-Identifier: GPL-2.0-only
//! Tests of the options of the square surface in its panel and in a part (#4405).
use crate::{
    features::{
        PartFeatureKind as Kind,
        test_args_fixture::{Fixture, OFF, ON, chosen, fixture, selected, typed},
    },
    vec3,
};
use oblikovati_command_core::PanelValue;
use serde_json::{Value, json};

/// A level patch at Y < 0, and three curves that close a region of 9 cm by 6 cm with its edge.
fn region() -> (Fixture, [String; 4]) {
    let mut part = fixture();
    let row = |y: f64| json!([[0, y, 0], [3, y, 0], [6, y, 0], [9, y, 0]]);
    let rows = [-3.0, -2.0, -1.0, 0.0].map(row);
    part.add("networkSurface", json!({ "uCurves": rows }));
    let side = |x: f64| json!([[x, 0, 0], [x, 2, 0], [x, 4, 0], [x, 6, 0]]);
    let back = json!([[0, 6, 0], [3, 6, 2], [6, 6, 2], [9, 6, 0]]);
    for points in [back, side(0.0), side(9.0)] {
        part.add("cvCurve", json!({ "points": points, "degree": 3 }));
    }
    let keys = [
        [4.5, 0.0, 0.0],
        [4.5, 6.0, 1.5],
        [0.0, 3.0, 0.0],
        [9.0, 3.0, 0.0],
    ]
    .map(|place| key_near(&mut part, place));
    (part, keys)
}

fn key_near(part: &mut Fixture, place: [f64; 3]) -> String {
    let edges = part.edges();
    let gap = |edge: &&(String, [f64; 3])| vec3::dist(edge.1, place);
    let found = edges.iter().min_by(|a, b| gap(a).total_cmp(&gap(b)));
    found.unwrap().0.clone()
}

fn curve_args(keys: &[String; 4], others: Value) -> Value {
    let mut args = others;
    for (side, key) in ["c0", "c1", "d0", "d1"].into_iter().zip(keys) {
        args[side] = json!({ "referenceKey": key });
    }
    args
}

fn with_boundaries<'a>(
    keys: &[String; 4],
    others: &[(&'a str, PanelValue)],
) -> Vec<(&'a str, PanelValue)> {
    let sides = ["c0", "c1", "d0", "d1"].into_iter().zip(keys);
    let picks = sides.map(|(side, key)| (side, selected([key])));
    picks.chain(others.iter().cloned()).collect()
}

#[test]
fn the_panel_keeps_each_option() {
    let (mut part, keys) = region();
    let options = [
        ("c0Continuity", chosen("G1 Tangent")),
        ("c0TangentAngle", typed("10 deg")),
        ("c0Rebuild", ON),
        ("c1Continuity", chosen("G0 Position")),
        ("d0Continuity", chosen("Free Boundary")),
        ("blendType", chosen("Cubic")),
        ("blend13", typed("0.3")),
        ("blend24", typed("0.7")),
        ("influence13", typed("0.2")),
        ("influence24", typed("0.5")),
        ("insertAtMidpoint", OFF),
    ];
    let values = with_boundaries(&keys, &options);
    part.panel(Kind::SquareSurface, &values);
    for (field, value) in values {
        assert_eq!(part.shown(field), value, "{field}");
    }
}

#[test]
fn a_boundary_without_a_neighbour_cannot_be_tangent() {
    let (mut part, keys) = region();
    let args = curve_args(&keys, json!({ "c1Continuity": "g1" }));
    let refused = part.try_add("square", args).unwrap_err();
    assert!(refused.contains("an untrimmed surface"), "{refused}");
}

#[test]
fn an_angle_needs_a_tangent_boundary() {
    let (mut part, keys) = region();
    let args = curve_args(&keys, json!({ "c0TangentAngle": "10 deg" }));
    let refused = part.try_add("square", args).unwrap_err();
    assert!(refused.contains("c0Continuity = g1"), "{refused}");
}

#[test]
fn an_implied_continuity_needs_a_boundary_on_the_symmetry_plane() {
    let (mut part, keys) = region();
    let args = curve_args(&keys, json!({ "c1Continuity": "impliedTangent" }));
    let made = part.try_add("square", args).unwrap();
    let health = made["health"].as_str().unwrap();
    assert!(
        health.contains("60.000 mm from the symmetry plane"),
        "{health}"
    );
}
