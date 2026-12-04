// SPDX-License-Identifier: GPL-2.0-only
//! Unit tests for extended SubD operations (`ops_ext.rs`, #4257).

use super::{
    SubdCage, subd_bevel_edge, subd_check_model, subd_delete_face, subd_extract_faces,
    subd_fill_hole, subd_revolve, subd_sphere_cage, subd_thicken, subd_torus_cage,
};

#[test]
fn subd_bevel_edge_on_box_produces_watertight_bevel_quad() {
    let box_cage = SubdCage::box_cage(4.0, 4.0, 4.0).unwrap();
    let beveled = subd_bevel_edge(&box_cage, 4, 5, 0.5).unwrap();
    assert_eq!(beveled.faces.len(), 7);
    let report = subd_check_model(&beveled);
    assert!(
        report.is_watertight,
        "beveled box not watertight: {report:?}"
    );
    assert!(report.non_manifold_edges.is_empty());
    assert!(report.open_boundary_edges.is_empty());
    assert!(report.degenerate_faces.is_empty());
}

#[test]
fn subd_bevel_edge_on_boundary_grid_edge_adds_quad() {
    let grid = SubdCage::plane_grid(2, 2, 4.0, 4.0).unwrap();
    let beveled = subd_bevel_edge(&grid, 0, 3, 0.3).unwrap();
    assert_eq!(beveled.faces.len(), grid.faces.len() + 1);
    let report = subd_check_model(&beveled);
    assert!(report.non_manifold_edges.is_empty());
    assert!(report.degenerate_faces.is_empty());
}

#[test]
fn subd_fill_hole_closes_open_box_watertight() {
    let box_cage = SubdCage::box_cage(2.0, 2.0, 2.0).unwrap();
    let open = subd_delete_face(&box_cage, 1).unwrap();
    let open_report = subd_check_model(&open);
    assert!(!open_report.is_watertight);
    assert_eq!(open_report.open_boundary_edges.len(), 4);

    let closed = subd_fill_hole(&open).unwrap();
    assert_eq!(closed.faces.len(), 6);
    let closed_report = subd_check_model(&closed);
    assert!(
        closed_report.is_watertight,
        "filled cage not watertight: {closed_report:?}"
    );
}

#[test]
fn subd_extract_faces_detaches_and_compacts() {
    let box_cage = SubdCage::box_cage(2.0, 2.0, 2.0).unwrap();
    let top_only = subd_extract_faces(&box_cage, &[1]).unwrap();
    assert_eq!(top_only.faces.len(), 1);
    assert_eq!(top_only.vertices.len(), 4);
    for v in &top_only.vertices {
        assert!((v[2] - 1.0).abs() < 1e-12);
    }
    assert!(subd_extract_faces(&box_cage, &[]).is_err());
    assert!(subd_extract_faces(&box_cage, &[99]).is_err());
}

#[test]
fn subd_thicken_turns_open_plane_grid_into_watertight_shell() {
    let grid = SubdCage::plane_grid(2, 2, 4.0, 4.0).unwrap();
    let open_report = subd_check_model(&grid);
    assert!(!open_report.is_watertight);

    let thickened = subd_thicken(&grid, 0.5).unwrap();
    // 4 bottom + 4 top + 8 perimeter rim quads = 16 faces.
    assert_eq!(thickened.faces.len(), 16);
    let report = subd_check_model(&thickened);
    assert!(
        report.is_watertight,
        "thickened grid not watertight: {report:?}"
    );
    assert!(report.non_manifold_edges.is_empty());
    assert!(report.open_boundary_edges.is_empty());
}

#[test]
fn subd_revolve_closed_profile_with_poles_is_watertight() {
    let profile = [
        [0.0, 0.0, -2.0],
        [2.0, 0.0, -1.0],
        [2.0, 0.0, 1.0],
        [0.0, 0.0, 2.0],
    ];
    let rev = subd_revolve(&profile, [0.0; 3], [0.0, 0.0, 1.0], 8).unwrap();
    let report = subd_check_model(&rev);
    assert!(
        report.is_watertight,
        "revolved cage not watertight: {report:?}"
    );
    assert_eq!(rev.faces.len(), 24);
}

#[test]
fn subd_sphere_and_torus_cages_are_watertight_all_quad() {
    let sphere = subd_sphere_cage(3.0, 4).unwrap();
    assert_eq!(sphere.faces.len(), 6 * 16);
    assert!(sphere.faces.iter().all(|f| f.len() == 4));
    for v in &sphere.vertices {
        let r = (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt();
        assert!((r - 3.0).abs() < 1e-9);
    }
    let s_rep = subd_check_model(&sphere);
    assert!(s_rep.is_watertight);
    assert_eq!(s_rep.extraordinary_vertices.len(), 8);

    let torus = subd_torus_cage(5.0, 1.5, 12, 8).unwrap();
    assert_eq!(torus.faces.len(), 96);
    assert!(torus.faces.iter().all(|f| f.len() == 4));
    let t_rep = subd_check_model(&torus);
    assert!(t_rep.is_watertight);
    assert!(t_rep.extraordinary_vertices.is_empty());
}
