// SPDX-License-Identifier: GPL-2.0-only
//! Tests of the options of the rail surface in its panel and in a part (#4405).
use crate::{
    features::{
        PartFeatureKind as Kind,
        test_args_fixture::{Fixture, OFF, ON, chosen, fixture, selected, typed},
    },
    vec3,
};
use oblikovati_command_core::PanelValue;
use serde_json::json;

/// A curve of 4 cm along X, and two rails along Y that come from 4 cm to 2 cm.
fn curves() -> (Fixture, [String; 3]) {
    let mut part = fixture();
    let arch = [[0.0; 3], [1.0, 0.0, 1.0], [3.0, 0.0, 1.0], [4.0, 0.0, 0.0]];
    let first = [0.0, 3.0, 6.0, 9.0].map(|y| [0.0, y, 0.0]);
    let second = [0.0, 3.0, 6.0, 9.0].map(|y| [4.0 - 2.0 * y / 9.0, y, 0.0]);
    for points in [arch, first, second] {
        part.add("cvCurve", json!({ "points": points, "degree": 3 }));
    }
    let edges = part.edges();
    let newest = edges[edges.len() - 3..].iter().map(|edge| edge.0.clone());
    let keys = newest.collect::<Vec<_>>().try_into().unwrap();
    (part, keys)
}

/// True when the newest surface has an edge with its middle at `place`.
fn has_side(part: &mut Fixture, place: [f64; 3]) -> bool {
    let edges = part.edges();
    let sides = &edges[edges.len() - 4..];
    sides.iter().any(|side| vec3::dist(side.1, place) < 2e-3)
}

fn assert_shown(part: &Fixture, values: &[(&str, PanelValue)]) {
    for (field, value) in values {
        assert_eq!(part.shown(field), *value, "{field}");
    }
}

#[test]
fn the_panel_keeps_each_option_of_one_rail() {
    let (mut part, [curve, rail, _]) = curves();
    let values = [
        ("profile", selected([&curve])),
        ("rail1", selected([&rail])),
        ("sweepMode", chosen("Parallel")),
        ("sweepPivot", chosen("On curve")),
        ("fixedCurve", chosen("Gen.")),
        ("curvePivot", typed("0.7")),
        ("railPivot", typed("0.5")),
        ("rotation", typed("30 deg")),
        ("scale", typed("2")),
        ("rebuildRails", OFF),
    ];
    part.panel(Kind::RailSurface, &values);
    assert_shown(&part, &values);
}

#[test]
fn the_panel_keeps_the_view_and_the_used_parts() {
    let (mut part, [curve, rail, _]) = curves();
    let values = [
        ("profile", selected([&curve])),
        ("rail1", selected([&rail])),
        ("sweepMode", chosen("View")),
        ("viewVector", chosen("Z")),
        ("curveSegments", ON),
        ("generationStart", typed("0")),
        ("generationEnd", typed("1")),
        ("rail1Start", typed("0")),
        ("rail1End", typed("0.5")),
    ];
    part.panel(Kind::RailSurface, &values);
    assert_shown(&part, &values);
    assert!(has_side(&mut part, [0.0, 2.25, 0.0]), "{:?}", part.edges());
}

#[test]
fn each_transform_control_of_two_rails_is_kept() {
    for (control, reaches) in [
        ("Scale", true),
        ("Non-proportional scale", true),
        ("Rotate no trim", false),
        ("Rotate and trim", true),
    ] {
        let (mut part, [curve, first, second]) = curves();
        let values = [
            ("profile", selected([&curve])),
            ("rail1", selected([&first])),
            ("rail2", selected([&second])),
            ("transformControl", chosen(control)),
        ];
        part.panel(Kind::RailSurface, &values);
        assert_shown(&part, &values);
        let is_on_rail = has_side(&mut part, [3.0, 4.5, 0.0]);
        assert_eq!(is_on_rail, reaches, "{control}: {:?}", part.edges());
    }
}

#[test]
fn a_used_part_needs_the_switch() {
    let (mut part, [curve, rail, _]) = curves();
    let args = json!({
        "profile": { "referenceKey": curve }, "rail1": { "referenceKey": rail },
        "rail1End": 0.5,
    });
    let refused = part.try_add("rail", args).unwrap_err();
    assert!(refused.contains("curveSegments = true"), "{refused}");
}
