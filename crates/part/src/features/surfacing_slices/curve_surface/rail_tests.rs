// SPDX-License-Identifier: GPL-2.0-only
//! Tests of the rail surface in a part: the curves, the continuity, and the panel (#4405).
use crate::{
    features::{
        PartFeatureKind as Kind,
        test_args_fixture::{Fixture, chosen, fixture, selected},
    },
    vec3,
};
use oblikovati_api::wire::METHOD_ANALYSIS_CONTINUITY;
use serde_json::json;

fn add_curve(part: &mut Fixture, points: [[f64; 3]; 4]) {
    part.add("cvCurve", json!({ "points": points, "degree": 3 }));
}

/// An arched patch whose edge at y = 0 is the first rail, a curve that leaves this edge, a second
/// curve, and a second rail at y = -4. Gives the keys of the edge, the curves, and the rail.
fn arched() -> (Fixture, [String; 4]) {
    let mut part = fixture();
    let row = |y: f64| {
        let z = -0.1 * y * y;
        json!([[0, y, z], [3, y, z + 0.4], [6, y, z + 0.4], [9, y, z]])
    };
    let rows = [0.0, 1.0, 2.0, 3.0].map(row);
    part.add("networkSurface", json!({ "uCurves": rows }));
    let across = |x: f64| {
        [
            [x, 0.0, 0.0],
            [x, -1.0, 0.5],
            [x, -3.0, 0.5],
            [x, -4.0, 0.0],
        ]
    };
    add_curve(&mut part, across(0.0));
    add_curve(&mut part, across(9.0));
    let far = [0.0, 3.0, 6.0, 9.0].map(|x| [x, -4.0, 0.0]);
    add_curve(&mut part, far);
    let edges = part.edges();
    let near = |place: [f64; 3]| {
        let gap = |edge: &&(String, [f64; 3])| vec3::dist(edge.1, place);
        let found = edges.iter().min_by(|a, b| gap(a).total_cmp(&gap(b)));
        found.unwrap().0.clone()
    };
    let keys = [
        near([4.5, 0.0, 0.3]),
        near([0.0, -2.0, 0.375]),
        near([9.0, -2.0, 0.375]),
        near([4.5, -4.0, 0.0]),
    ];
    (part, keys)
}

/// The places of the edges of the rail surface, which is the newest body with 4 edges.
fn sides(part: &mut Fixture) -> Vec<(String, [f64; 3])> {
    let edges = part.edges();
    edges[edges.len() - 4..].to_vec()
}

fn side_at(part: &mut Fixture, place: [f64; 3]) -> String {
    let sides = sides(part);
    let found = sides.iter().find(|side| vec3::dist(side.1, place) < 2e-3);
    found
        .unwrap_or_else(|| panic!("{place:?} is not in {sides:?}"))
        .0
        .clone()
}

#[test]
fn the_panel_blends_two_curves_and_continues_the_curvature_of_a_patch() {
    let (mut part, [edge, start, end, far]) = arched();
    let values = [
        ("profile", selected([&start, &end])),
        ("rail1", selected([&edge])),
        ("rail1Continuity", chosen("G2 Curvature")),
        ("rail2", selected([&far])),
    ];
    part.panel(Kind::RailSurface, &values);
    side_at(&mut part, [4.5, -4.0, 0.0]);
    let side = side_at(&mut part, [4.5, 0.0, 0.3]);
    let pair = json!({ "a": { "bodyIndex": 4, "edgeKey": side }, "b": { "bodyIndex": 0 } });
    let found = part.request(METHOD_ANALYSIS_CONTINUITY, &pair).unwrap();
    let is_curved = ["G2", "G3"].iter().any(|order| found["achieved"] == *order);
    assert!(is_curved, "{found}");
    for (field, value) in values {
        assert_eq!(part.shown(field), value, "{field}");
    }
    assert_eq!(part.shown("rail2Continuity"), chosen("G0 Position"));
}

#[test]
fn a_free_curve_cannot_have_a_continuity() {
    let (mut part, [_, start, _, far]) = arched();
    let args = json!({
        "profile": { "referenceKey": start }, "rail1": { "referenceKey": far },
        "rail1Continuity": "g1",
    });
    let refused = part.try_add("rail", args).unwrap_err();
    assert!(refused.contains("surface"), "{refused}");
}

#[test]
fn curves_out_of_order_are_named() {
    let (mut part, [edge, start, end, _]) = arched();
    add_curve(
        &mut part,
        [
            [4.5, 0.0, 0.3],
            [4.5, -1.0, 1.0],
            [4.5, -3.0, 1.0],
            [4.5, -4.0, 0.0],
        ],
    );
    let keys = part.edges();
    let (middle, _) = keys.last().unwrap();
    let key = |text: &str| json!({ "referenceKey": text });
    let args = json!({
        "profile": key(&start), "moreProfiles": [key(&end), key(middle)], "rail1": key(&edge),
    });
    let refused = part.try_add("rail", args).unwrap_err();
    assert!(
        refused.contains("curve 3 must come after curve 2"),
        "{refused}"
    );
}
