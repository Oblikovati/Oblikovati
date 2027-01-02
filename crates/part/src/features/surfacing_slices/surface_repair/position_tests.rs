// SPDX-License-Identifier: GPL-2.0-only
//! Mesh Positioning through its panel and its request (#4405).
use super::super::mesh_tools::tests::{add_mesh, mesh_of, newest_mesh};
use crate::{
    features::{
        PartFeatureKind as Kind,
        test_args_fixture::{Fixture, chosen, fixture, selected},
    },
    surfacing::mesh::{TriangleMesh, test_sheets::sheet},
};
use oblikovati_command_core::PanelValue;
use serde_json::{Value, json};

/// The place on the scan of a point of the target: a quarter turn, 20 cm along X and 1 cm along Z.
fn on_scan([x, y, z]: [f64; 3]) -> [f64; 3] {
    [20.0 - y, x, z + 1.0]
}

/// The selections of a flat target, and of a scan of it at another place.
fn target_and_scan(part: &mut Fixture) -> [String; 2] {
    let target = sheet(4, |_, _| 0.0);
    let mut scan = target.clone();
    scan.vertices.iter_mut().for_each(|at| *at = on_scan(*at));
    [target, scan].map(|mesh| add_mesh(part, &mesh))
}

const PLACES: [[f64; 3]; 3] = [[2.0, 2.0, 0.0], [8.0, 2.0, 0.0], [2.0, 8.0, 0.0]];

fn points(places: &[[f64; 3]]) -> PanelValue {
    PanelValue::Selection(places.iter().map(|at| super::point_text(*at)).collect())
}

fn values(
    [target, scan]: &[String; 2],
    from: &[[f64; 3]],
    to: &[[f64; 3]],
) -> Vec<(&'static str, PanelValue)> {
    vec![
        ("operation", chosen("Position")),
        ("surfaces", selected([scan])),
        ("target", selected([target])),
        ("source_surface_points", points(from)),
        ("target_surface_points", points(to)),
    ]
}

fn heights(mesh: &TriangleMesh) -> Vec<f64> {
    mesh.vertices.iter().map(|at| at[2].abs()).collect()
}

#[test]
fn three_pairs_bring_the_scan_to_its_target_which_stays() {
    let mut part = fixture();
    let meshes = target_and_scan(&mut part);
    let before = part.body_count();
    let panel = values(&meshes, &PLACES.map(on_scan), &PLACES);
    part.try_panel(Kind::EditMesh, &panel).unwrap();
    let made = newest_mesh(&mut part);
    assert!(heights(&made).iter().all(|height| *height < 1e-9));
    let corner = made.vertices.iter().map(|at| at[0].hypot(at[1]));
    assert!(
        corner.fold(f64::MAX, f64::min) < 1e-9,
        "the corner at the origin"
    );
    assert_eq!(part.body_count(), before, "the target and the moved scan");
    let target: u64 = meshes[0]["body:".len()..].parse().unwrap();
    assert_eq!(mesh_of(&mut part, target).triangles.len(), 32);
    part.assert_panel_shows_all_inputs();
}

/// The scan follows its target when the target changes.
#[test]
fn an_edit_of_the_target_moves_the_scan_again() {
    let mut part = fixture();
    let target = part.add_surface(0.0, 0.0);
    let scan = add_mesh(&mut part, &sheet(4, |_, _| 0.05));
    let [scan, face] = [&scan, &target].map(|key| format!("#{}", &key["body:".len()..]));
    let args = json!({ "operation": "position", "surface": scan, "target": face });
    part.add("editMesh", args);
    let highest = |part: &mut Fixture| heights(&newest_mesh(part)).into_iter().fold(0.0, f64::max);
    assert!(highest(&mut part) < 1e-7);
    let row = |y: f64| [0.0, 2.0, 4.0, 6.0].map(|x| [x, y, 0.02]);
    let rows = [0.0, 2.0, 4.0, 6.0].map(row);
    let args = json!({ "uCurves": rows });
    let id: u64 = target["body:".len()..].parse().unwrap();
    part.request("features.edit", &json!({ "id": id, "args": args }))
        .unwrap();
    assert!((highest(&mut part) - 0.02).abs() < 1e-7);
}

#[test]
fn pairs_that_give_no_position_are_refused() {
    let mut part = fixture();
    let meshes = target_and_scan(&mut part);
    let line = [[2.0, 2.0, 0.0], [4.0, 4.0, 0.0], [8.0, 8.0, 0.0]];
    for (from, to, cause) in [
        (&line.map(on_scan)[..], &line[..], "collinear"),
        (&PLACES.map(on_scan), &PLACES[..2], "3 points"),
        (&PLACES.map(on_scan)[..2], &PLACES[..2], "3 or more, got 2"),
        (&[], &[], "Meshes do not overlap"),
    ] {
        part.assert_panel_refused(Kind::EditMesh, &values(&meshes, from, to), cause);
    }
}

#[test]
fn a_request_has_the_limits_of_the_contract() {
    let mut part = fixture();
    let [target, scan] =
        target_and_scan(&mut part).map(|key| format!("#{}", &key["body:".len()..]));
    let pairs = PLACES.map(|at| json!({ "from": on_scan(at), "to": at }));
    let base =
        json!({ "operation": "position", "surface": scan, "target": target, "pointPairs": pairs });
    part.assert_refused("editMesh", &base, "target", Value::Null);
    part.assert_refused("editMesh", &base, "target", json!(scan));
    part.assert_refused("editMesh", &base, "maxIterations", json!(1001));
    part.assert_refused("editMesh", &base, "tolerance", json!("0 mm"));
    part.assert_refused(
        "editMesh",
        &base,
        "pointPairs",
        json!([{ "from": [0, 0], "to": [0, 0, 0] }]),
    );
    part.assert_refused("editMesh", &base, "passes", json!(2));
    assert_ne!(part.add("editMesh", base)["id"], Value::Null);
}

#[test]
fn the_lines_have_the_distances_in_millimetres() {
    let inputs = super::MeshToolInputs {
        position: Some(super::MeshPosition {
            target: sheet(4, |_, _| 0.0),
            pairs: Vec::new(),
            steps: 1,
            tolerance: 1e-7,
        }),
        ..Default::default()
    };
    let lines = super::result_lines(&sheet(4, |_, _| 0.025), &inputs);
    let expected = [
        "Deviation Average: 0.2500 mm",
        "Standard Deviation: 0.0000 mm",
        "Deviation Maximum: 0.2500 mm",
    ];
    assert_eq!(lines, expected);
}
