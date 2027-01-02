// SPDX-License-Identifier: GPL-2.0-only
//! Mesh Bridge through its panel and its request (#4405).
use super::super::mesh_tools::tests::{add_mesh, mesh_of, newest_mesh};
use crate::{
    features::{
        PartFeatureKind as Kind,
        test_args_fixture::{Fixture, OFF, ON, chosen, fixture, selected, typed},
    },
    surfacing::mesh::{TriangleMesh, border_loops, joined_meshes, test_sheets::sheet},
};
use oblikovati_command_core::PanelValue;
use serde_json::{Value, json};

/// A sheet with a side of 10 cm and 5 cells, and one with 8 cells that starts at Y = 12 cm.
fn two_sheets() -> [TriangleMesh; 2] {
    let mut high = sheet(8, |_, _| 0.0);
    high.vertices.iter_mut().for_each(|at| at[1] += 12.0);
    [sheet(5, |_, _| 0.0), high]
}

/// Edit Mesh with the operation Bridge for the edges with these middle points.
fn values(
    part: &mut Fixture,
    sides: [[f64; 3]; 2],
    to_corners: PanelValue,
) -> Vec<(&'static str, PanelValue)> {
    let [first, second] = sides.map(|at| selected([part.edge(at).as_str()]));
    vec![
        ("operation", chosen("Bridge")),
        ("firstRun", first),
        ("secondRun", second),
        ("toCorners", to_corners),
    ]
}

const ALONG_GAP: [[f64; 3]; 2] = [[5.0, 10.0, 0.0], [5.625, 12.0, 0.0]];

#[test]
fn one_side_of_each_border_bridges_two_meshes_up_to_their_corners() {
    let mut part = fixture();
    let before = part.body_count();
    two_sheets()
        .iter()
        .for_each(|mesh| drop(add_mesh(&mut part, mesh)));
    let panel = values(&mut part, ALONG_GAP, ON);
    part.try_panel(Kind::EditMesh, &panel).unwrap();
    let made = newest_mesh(&mut part);
    assert_eq!(made.triangles.len(), 50 + 128 + 13);
    assert_eq!(border_loops(&made).unwrap().len(), 1);
    assert!((made.surface_area() - 220.0).abs() < 1e-9);
    assert_eq!(
        part.body_count(),
        before + 1,
        "one mesh in the place of two"
    );
    part.assert_panel_shows_all_inputs();
}

#[test]
fn a_bridge_from_side_to_side_divides_a_gap_and_an_edit_changes_its_rows() {
    let mut part = fixture();
    add_mesh(&mut part, &joined_meshes(&two_sheets()));
    let mut panel = values(&mut part, ALONG_GAP, OFF);
    panel.push(("spans", typed("3")));
    part.try_panel(Kind::EditMesh, &panel).unwrap();
    let made = newest_mesh(&mut part);
    assert_eq!(made.triangles.len(), 50 + 128 + 6);
    part.assert_panel_shows_all_inputs();
}

#[test]
fn the_ok_button_waits_for_the_two_sides() {
    let ready = |runs: &[&'static str]| {
        let picks = runs.iter().map(|run| (*run, selected(["edge"])));
        super::is_ready(&picks.map(|(run, pick)| (run.to_owned(), pick)).collect())
    };
    assert_eq!(
        [
            ready(&[]),
            ready(&["firstRun"]),
            ready(&["firstRun", "secondRun"])
        ],
        [false, false, true]
    );
}

/// A side that is not at a border, and two sides with a common vertex.
#[test]
fn sides_that_cannot_have_a_bridge_are_refused() {
    let mut part = fixture();
    add_mesh(&mut part, &sheet(5, |_, _| 0.0));
    for (sides, cause) in [
        ([[5.0, 10.0, 0.0], [5.0, 4.0, 0.0]], "at one side only"),
        ([[5.0, 10.0, 0.0], [3.0, 10.0, 0.0]], "Runs share a vertex"),
    ] {
        let panel = values(&mut part, sides, OFF);
        part.assert_panel_refused(Kind::EditMesh, &panel, cause);
    }
}

#[test]
fn a_request_has_the_numbers_of_the_vertices() {
    let mut part = fixture();
    let meshes = two_sheets();
    let keys = meshes.each_ref().map(|mesh| add_mesh(&mut part, mesh));
    let ids = keys.each_ref().map(|key| &key["body:".len()..]);
    let surfaces = ids.map(|id| format!("#{id}"));
    // An STL file has three vertices for each triangle, and the second mesh comes after the first.
    let [low, high] = [[4.0, 10.0], [5.0, 12.0]].map(|[x, y]| [x, y, 0.0]);
    let source = joined_meshes(&ids.map(|id| mesh_of(&mut part, id.parse().unwrap())));
    let number = |at: [f64; 3]| source.vertices.iter().position(|it| *it == at).unwrap();
    let base = json!({
        "operation": "bridge", "surfaces": surfaces,
        "firstRun": [number(low), number([6.0, 10.0, 0.0])],
        "secondRun": [number(high), number([6.25, 12.0, 0.0])],
    });
    part.assert_refused("editMesh", &base, "spans", json!(21));
    part.assert_refused("editMesh", &base, "firstRun", Value::Null);
    part.assert_refused("editMesh", &base, "iterations", json!(2));
    let cause = {
        let mut args = base.clone();
        args["secondRun"] = json!([number(high), 900]);
        part.try_add("editMesh", args).unwrap_err()
    };
    assert!(cause.contains("mesh vertex 900"), "{cause}");
    let made = part.add("editMesh", base);
    assert_ne!(made["id"], Value::Null);
}
