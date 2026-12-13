// SPDX-License-Identifier: GPL-2.0-only
//! Unit tests for faceted STL mesh placement (`solid` vs open sheet), `fitSurface`
//! `target_spans`, and continuity-aware `Square` Coons patches (#4251, #4258).

use super::tests_ext::sample_wavy_grid_mesh;
use super::*;
use crate::surfacing::mesh::TriangleMesh;

fn sample_unwelded_tetrahedron_mesh() -> TriangleMesh {
    let (v0, v1, v2, v3) = (
        [0.0, 0.0, 0.0],
        [4.0, 0.0, 0.0],
        [0.0, 4.0, 0.0],
        [0.0, 0.0, 4.0],
    );
    // Outward-facing facets with duplicated vertices per facet (exact ASCII STL layout).
    let facets = [[v0, v2, v1], [v0, v1, v3], [v1, v2, v3], [v2, v0, v3]];
    let mut vertices = Vec::with_capacity(12);
    let mut triangles = Vec::with_capacity(4);
    for tri in facets {
        let base = vertices.len();
        vertices.extend_from_slice(&tri);
        triangles.push([base, base + 1, base + 2]);
    }
    TriangleMesh {
        vertices,
        triangles,
    }
}

#[test]
fn nurbs_to_mesh_builds_real_faceted_solid_and_sheet_and_rejects_open_solid() {
    let tet_op = SurfacingOperation::MeshSurface {
        kind: SurfacingMeshKind::NurbsToMesh,
        mesh: sample_unwelded_tetrahedron_mesh(),
        iterations: 0,
        factor: 0.0,
    };
    let solid_opts = Some(MeshFeatureOptions {
        solid: true,
        target_spans: None,
    });
    let solid_body = tet_op
        .build_body_model_with_mesh_options(solid_opts)
        .expect("closed tetrahedron solid");
    assert!(solid_body.solid);
    assert_eq!(
        solid_body.faces.len(),
        4,
        "tetrahedron must keep 4 planar faces, not a 6-face cube"
    );
    assert_eq!(solid_body.vertices.len(), 4);
    assert_eq!(solid_body.edges.len(), 6);
    assert!(solid_body.faces.iter().all(|f| f.surface.kind == "plane"));
    assert!(tet_op.build_patch().is_err());

    let mut reg = crate::kernel::TransientBrepRegistry::new();
    let built = reg
        .create_from_model_definition(&solid_body)
        .expect("Martensite faceted solid");
    assert!(built.issues.is_none() && built.stats.faces == 4);

    let open_mesh = sample_wavy_grid_mesh(4, 0.25);
    let expected_tris = open_mesh.triangles.len();
    let open_op = SurfacingOperation::MeshSurface {
        kind: SurfacingMeshKind::NurbsToMesh,
        mesh: open_mesh.clone(),
        iterations: 0,
        factor: 0.0,
    };
    let sheet_opts = Some(MeshFeatureOptions {
        solid: false,
        target_spans: None,
    });
    let sheet_body = open_op
        .build_body_model_with_mesh_options(sheet_opts)
        .expect("open sheet faceted mesh");
    assert!(!sheet_body.solid && sheet_body.faces.len() == expected_tris);
    let err = open_op
        .build_body_model_with_mesh_options(solid_opts)
        .expect_err("open sheet must fail solid=true");
    assert!(
        err.contains("watertight") || err.contains("open boundary"),
        "{err}"
    );

    let gui_op = SurfacingOperation::MeshSurface {
        kind: SurfacingMeshKind::NurbsToMesh,
        mesh: open_mesh,
        iterations: 4,
        factor: 0.5,
    };
    let gui_body = gui_op.build_body_model().expect("legacy GUI NurbsToMesh");
    assert!(!gui_body.solid && gui_body.faces.len() == 1);
}

#[test]
fn fit_nurbs_honors_target_spans_and_declines_undersized_spans() {
    let dense = sample_wavy_grid_mesh(7, 0.25);
    let op = SurfacingOperation::MeshSurface {
        kind: SurfacingMeshKind::FitNurbsFromMesh,
        mesh: dense,
        iterations: 3,
        factor: 3.0,
    };
    let body_4x4 = op
        .build_body_model_with_mesh_options(Some(MeshFeatureOptions {
            solid: false,
            target_spans: Some([4, 4]),
        }))
        .expect("4x4 fit");
    let body_6x5 = op
        .build_body_model_with_mesh_options(Some(MeshFeatureOptions {
            solid: false,
            target_spans: Some([6, 5]),
        }))
        .expect("6x5 fit");
    let p4 = NurbsSurfacePatch::from_brep_body_first_surface(&body_4x4).expect("p4");
    let p65 = NurbsSurfacePatch::from_brep_body_first_surface(&body_6x5).expect("p65");
    assert_eq!((p4.poles_u(), p4.poles_v()), (4, 4));
    assert_eq!((p65.poles_u(), p65.poles_v()), (6, 5));

    let bad = op.build_body_model_with_mesh_options(Some(MeshFeatureOptions {
        solid: false,
        target_spans: Some([3, 4]),
    }));
    assert!(bad.is_err(), "nu < u_deg + 1 must decline");
}

#[test]
fn square_boundary_continuity_changes_interior_while_interpolating_boundaries() {
    let c0 = NurbsCurve3D::from_cvs(
        3,
        vec![
            [0.0, 0.0, 0.0],
            [2.0, 0.0, 1.2],
            [4.0, 0.0, 1.2],
            [6.0, 0.0, 0.0],
        ],
        None,
    )
    .expect("c0");
    let c1 = NurbsCurve3D::from_cvs(
        3,
        vec![
            [0.0, 6.0, 0.0],
            [2.0, 6.0, 0.2],
            [4.0, 6.0, 0.2],
            [6.0, 6.0, 0.0],
        ],
        None,
    )
    .expect("c1");
    let d0 = NurbsCurve3D::from_cvs(
        3,
        vec![
            [0.0, 0.0, 0.0],
            [0.0, 2.0, 0.9],
            [0.0, 4.0, 0.3],
            [0.0, 6.0, 0.0],
        ],
        None,
    )
    .expect("d0");
    let d1 = NurbsCurve3D::from_cvs(
        3,
        vec![
            [6.0, 0.0, 0.0],
            [6.0, 2.0, 0.4],
            [6.0, 4.0, 0.8],
            [6.0, 6.0, 0.0],
        ],
        None,
    )
    .expect("d1");
    let build = |bc| {
        SurfacingOperation::Square {
            c0: c0.clone(),
            c1: c1.clone(),
            d0: d0.clone(),
            d1: d1.clone(),
            crown: 0.0,
            boundary_continuity: bc,
        }
        .build_patch()
        .expect("square patch")
    };
    let (p_none, p_g0, p_g1, p_g2) = (
        build(None),
        build(Some(ContinuityOrder::G0Position)),
        build(Some(ContinuityOrder::G1Tangent)),
        build(Some(ContinuityOrder::G2Curvature)),
    );
    assert_eq!(p_none, p_g0);
    assert_ne!(p_g0.cv_grid, p_g1.cv_grid);
    assert!(p_g2.poles_u() >= 5 && p_g2.poles_v() >= 5);
    assert!(crate::vec3::dist(p_g0.eval(0.25, 0.25), p_g1.eval(0.25, 0.25)) > 1e-3);
    assert!(crate::vec3::dist(p_g1.eval(0.5, 0.5), p_g2.eval(0.5, 0.5)) > 1e-3);
    for patch in [&p_g0, &p_g1, &p_g2] {
        for s in [0.0, 0.25, 0.5, 0.75, 1.0] {
            assert!(crate::vec3::dist(patch.eval(s, 0.0), c0.eval(s)) < 1e-6);
            assert!(crate::vec3::dist(patch.eval(s, 1.0), c1.eval(s)) < 1e-6);
            assert!(crate::vec3::dist(patch.eval(0.0, s), d0.eval(s)) < 1e-6);
            assert!(crate::vec3::dist(patch.eval(1.0, s), d1.eval(s)) < 1e-6);
        }
    }
}
