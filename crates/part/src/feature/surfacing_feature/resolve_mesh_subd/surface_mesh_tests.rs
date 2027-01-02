// SPDX-License-Identifier: GPL-2.0-only

use super::*;
use crate::surfacing::trim_extend::{TrimKeepRegion, trim_surface_with_uv_loop};

/// A square of 10 cm whose middle row of CVs is `height` cm high.
fn sheet(height: f64) -> NurbsSurfacePatch {
    let row = |x: f64, z: f64| [0.0, 5.0, 10.0].map(|y| [x, y, z]).to_vec();
    let rows = vec![row(0.0, 0.0), row(5.0, height), row(10.0, 0.0)];
    let knots = vec![0.0, 0.0, 0.0, 1.0, 1.0, 1.0];
    NurbsSurfacePatch::new(2, 2, knots.clone(), knots, rows, None).expect("patch")
}

fn area(mesh: &TriangleMesh) -> f64 {
    use crate::surfacing::primary_surfaces::{vec_cross, vec_norm, vec_sub};
    let parts = mesh.triangles.iter().map(|triangle| {
        let [a, b, c] = triangle.map(|index| mesh.vertices[index]);
        vec_norm(vec_cross(vec_sub(b, a), vec_sub(c, a))) / 2.0
    });
    parts.sum()
}

#[test]
fn a_mesh_of_a_trimmed_sheet_stops_at_the_trim() {
    let square = [[0.0, 0.0], [0.5, 0.0], [0.5, 0.5], [0.0, 0.5]];
    let body = trim_surface_with_uv_loop(&sheet(0.0), &square, TrimKeepRegion::KeepInside);
    let mesh = mesh_of_sheet(&body.expect("trimmed sheet")).expect("mesh");
    assert!((area(&mesh) - 25.0).abs() < 1e-6, "{}", area(&mesh));
    let is_inside = |p: &[f64; 3]| p[0] < 5.0 + 1e-6 && p[1] < 5.0 + 1e-6;
    assert!(mesh.vertices.iter().all(is_inside), "{:?}", mesh.vertices);
}

#[test]
fn a_curved_sheet_keeps_the_display_tolerance() {
    let height = |x: f64| 2.0 * 4.0 * (x / 10.0) * (1.0 - x / 10.0) / 2.0;
    let sheets = [
        mesh_of_patch(&sheet(2.0)),
        mesh_of_sheet(&sheet(2.0).to_brep_body_model()).expect("mesh"),
    ];
    let triangles = sheets.iter().flat_map(|mesh| {
        let corners = |index: &usize| mesh.vertices[*index];
        mesh.triangles
            .iter()
            .map(move |all| all.each_ref().map(corners))
    });
    for corners in triangles {
        let middle: [f64; 3] =
            std::array::from_fn(|axis| corners.iter().map(|p| p[axis]).sum::<f64>() / 3.0);
        let gap = (height(middle[0]) - middle[2]).abs();
        assert!(
            gap <= 1.5 * DEFAULT_DISPLAY_CHORDAL_TOL_CM,
            "{gap} at {middle:?}"
        );
    }
}

#[test]
fn a_curve_in_one_direction_adds_lines_in_that_direction() {
    let [across_u, across_v] = lines_for_chord(&sheet(4.0), 0.01);
    assert!(across_u > LINES[0], "{across_u}");
    assert_eq!(across_v, LINES[0]);
}

#[test]
fn a_flat_sheet_has_points_for_a_fit_and_keeps_its_size() {
    let mesh = mesh_of_sheet(&sheet(0.0).to_brep_body_model()).expect("mesh");
    assert!((area(&mesh) - 100.0).abs() < 1e-6, "{}", area(&mesh));
    let count = mesh.vertices.len();
    assert!(
        (FEWEST_POINTS..4 * FEWEST_POINTS).contains(&count),
        "{count}"
    );
}
