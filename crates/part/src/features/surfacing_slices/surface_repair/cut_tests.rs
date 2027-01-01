// SPDX-License-Identifier: GPL-2.0-only
//! Mesh Cut through its panel.
use super::super::mesh_tools::tests::mesh_of;
use crate::features::{
    PartFeatureKind as Kind,
    test_args_fixture::{Fixture, OFF, ON, chosen, fixture, selected},
};
use oblikovati_command_core::PanelValue;
use serde_json::{Value, json};
use std::fmt::Write;

/// A flat mesh with a side of 10 cm from two triangles, and a square curve from 3 to 7 cm.
fn mesh_with_curve() -> (Fixture, [String; 2]) {
    let mut part = fixture();
    let mut text = String::from("solid mesh\n");
    for corners in [[[0, 0], [10, 0], [10, 10]], [[0, 0], [10, 10], [0, 10]]] {
        text.push_str("facet normal 0 0 1\nouter loop\n");
        for [x, y] in corners {
            writeln!(text, "vertex {x} {y} 0").unwrap();
        }
        text.push_str("endloop\nendfacet\n");
    }
    let args = json!({ "path": text + "endsolid mesh\n", "solid": false });
    let mesh = format!("body:{}", part.add("mesh", args)["id"]);
    let curve = part.add("cvCurve", square(3.0));
    (part, [mesh, format!("feature:{}", curve["id"])])
}

/// A square with a side of 4 cm that starts at `x` cm.
fn square(x: f64) -> Value {
    let corners = [[x, 3.0], [x + 4.0, 3.0], [x + 4.0, 7.0], [x, 7.0], [x, 3.0]];
    json!({ "points": corners.map(|[x, y]| [x, y, 0.0]), "degree": 1 })
}

/// Area and lowest X in cm of the two regions, which the last two features have.
fn regions(part: &mut Fixture) -> [[f64; 2]; 2] {
    let features = part.doc.features().features();
    let ids = [2, 1].map(|from_end| features[features.len() - from_end].id().0);
    ids.map(|id| {
        let mesh = mesh_of(part, id);
        let places = mesh.vertices.iter().map(|at| at[0]);
        [mesh.surface_area(), places.fold(f64::MAX, f64::min)]
    })
}

fn assert_regions(part: &mut Fixture, expected: [[f64; 2]; 2]) {
    let found = regions(part);
    let gaps = found.concat().into_iter().zip(expected.concat());
    assert!(
        gaps.into_iter().all(|(a, b)| (a - b).abs() < 1e-9),
        "{found:?}"
    );
}

/// A cut without a history does not show its curve, thus its panel is not checked here.
fn cut(part: &mut Fixture, [mesh, curve]: [&str; 2], more: &[(&str, PanelValue)]) {
    let fixed = [
        ("operation", chosen("Cut")),
        ("surfaces", selected([mesh])),
        ("curve", selected([curve])),
    ];
    part.try_panel(Kind::EditMesh, &[&fixed[..], more].concat())
        .unwrap();
}

fn move_curve(part: &mut Fixture, curve: &str, x: f64) {
    let id: u64 = curve["feature:".len()..].parse().unwrap();
    let edit = json!({ "id": id, "args": square(x) });
    part.request("features.edit", &edit).unwrap();
}

#[test]
fn a_cut_gives_the_two_regions_in_the_place_of_the_mesh() {
    let (mut part, [mesh, curve]) = mesh_with_curve();
    let before = part.body_count();
    cut(&mut part, [&mesh, &curve], &[]);
    assert_regions(&mut part, [[16.0, 3.0], [84.0, 0.0]]);
    assert_eq!(part.body_count(), before + 1, "regions and the curve");
    part.assert_panel_shows_all_inputs();
}

#[test]
fn a_cut_follows_its_curve_only_with_a_history() {
    for (history, expected) in [(ON, 5.0), (OFF, 3.0)] {
        let (mut part, [mesh, curve]) = mesh_with_curve();
        cut(&mut part, [&mesh, &curve], &[("keepHistory", history)]);
        move_curve(&mut part, &curve, 5.0);
        assert_regions(&mut part, [[16.0, expected], [84.0, 0.0]]);
    }
}

#[test]
fn a_cut_refuses_a_curve_that_is_not_on_the_mesh() {
    let (mut part, [mesh, _]) = mesh_with_curve();
    let corners = [
        [3.0, 3.0, 1.0],
        [7.0, 3.0, 1.0],
        [5.0, 7.0, 1.0],
        [3.0, 3.0, 1.0],
    ];
    let high = part.add("cvCurve", json!({ "points": corners, "degree": 1 }));
    let values = [
        ("operation", chosen("Cut")),
        ("surfaces", selected([&mesh])),
        ("curve", selected([&format!("feature:{}", high["id"])])),
    ];
    part.assert_panel_refused(Kind::EditMesh, &values, "a curve on the mesh");
}
