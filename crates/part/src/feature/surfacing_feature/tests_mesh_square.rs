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
    let mesh_op = |mesh, iterations, factor| SurfacingOperation::MeshSurface {
        kind: SurfacingMeshKind::NurbsToMesh,
        mesh,
        iterations,
        factor,
    };
    let open_op = mesh_op(open_mesh.clone(), 0, 0.0);
    let sheet_opts = Some(MeshFeatureOptions {
        solid: false,
        target_spans: None,
    });
    let sheet_body = open_op
        .build_body_model_with_mesh_options(sheet_opts)
        .expect("open sheet");
    assert!(!sheet_body.solid && sheet_body.faces.len() == expected_tris);
    let err = open_op
        .build_body_model_with_mesh_options(solid_opts)
        .expect_err("open solid=true");
    assert!(
        err.contains("watertight") || err.contains("open boundary"),
        "{err}"
    );
    let gui_body = mesh_op(open_mesh, 4, 0.5)
        .build_body_model()
        .expect("legacy GUI NurbsToMesh");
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
    let mk_c = |pts: &[[f64; 3]]| NurbsCurve3D::from_cvs(3, pts.to_vec(), None).expect("cv");
    let c0 = mk_c(&[
        [0.0, 0.0, 0.0],
        [2.0, 0.0, 1.2],
        [4.0, 0.0, 1.2],
        [6.0, 0.0, 0.0],
    ]);
    let c1 = mk_c(&[
        [0.0, 6.0, 0.0],
        [2.0, 6.0, 0.2],
        [4.0, 6.0, 0.2],
        [6.0, 6.0, 0.0],
    ]);
    let d0 = mk_c(&[
        [0.0, 0.0, 0.0],
        [0.0, 2.0, 0.9],
        [0.0, 4.0, 0.3],
        [0.0, 6.0, 0.0],
    ]);
    let d1 = mk_c(&[
        [6.0, 0.0, 0.0],
        [6.0, 2.0, 0.4],
        [6.0, 4.0, 0.8],
        [6.0, 6.0, 0.0],
    ]);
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

fn curved_dome_patch(x0: f64, x1: f64, y0: f64, y1: f64) -> NurbsSurfacePatch {
    let z_fn = |x: f64, y: f64| {
        10.0 * (1.0 - ((x - 3.0) / 8.0).powi(2)) * (1.0 - ((y - 3.0) / 8.0).powi(2))
    };
    let quad_cv = |a: [f64; 3], m: [f64; 3], b: [f64; 3]| -> [f64; 3] {
        std::array::from_fn(|k| 2.0 * m[k] - 0.5 * (a[k] + b[k]))
    };
    let row_cvs = |y: f64| {
        let xm = 0.5 * (x0 + x1);
        let (p0, pm, p1) = (
            [x0, y, z_fn(x0, y)],
            [xm, y, z_fn(xm, y)],
            [x1, y, z_fn(x1, y)],
        );
        [p0, quad_cv(p0, pm, p1), p1]
    };
    let (r0, rm, r1) = (row_cvs(y0), row_cvs(0.5 * (y0 + y1)), row_cvs(y1));
    let cv_grid: Vec<Vec<[f64; 3]>> = (0..3)
        .map(|iu| vec![r0[iu], quad_cv(r0[iu], rm[iu], r1[iu]), r1[iu]])
        .collect();
    let knots = vec![0.0, 0.0, 0.0, 1.0, 1.0, 1.0];
    NurbsSurfacePatch::new(2, 2, knots.clone(), knots, cv_grid, None).expect("exact dome patch")
}

#[test]
fn square_adjacent_surface_constraints_achieve_real_g1_and_g2_continuity() {
    use crate::surfacing::align_rebuild::measure_surface_edge_continuity;
    use crate::surfacing::fillets_blends::{SurfaceEdgeSide, extract_edge_curve};
    use crate::surfacing::symmetry::SurfaceBoundaryEdge;

    let bottom = curved_dome_patch(0.0, 6.0, -6.0, 0.0);
    let top = curved_dome_patch(0.0, 6.0, 6.0, 12.0);
    let left = curved_dome_patch(-6.0, 0.0, 0.0, 6.0);
    let right = curved_dome_patch(6.0, 12.0, 0.0, 6.0);

    let c0 = extract_edge_curve(&bottom, SurfaceEdgeSide::VMax).expect("c0");
    let c1 = extract_edge_curve(&top, SurfaceEdgeSide::VMin).expect("c1");
    let d0 = extract_edge_curve(&left, SurfaceEdgeSide::UMax).expect("d0");
    let d1 = extract_edge_curve(&right, SurfaceEdgeSide::UMin).expect("d1");

    let pairs = [
        (
            SurfaceBoundaryEdge::VMin,
            &bottom,
            SurfaceBoundaryEdge::VMax,
        ),
        (SurfaceBoundaryEdge::VMax, &top, SurfaceBoundaryEdge::VMin),
        (SurfaceBoundaryEdge::UMin, &left, SurfaceBoundaryEdge::UMax),
        (SurfaceBoundaryEdge::UMax, &right, SurfaceBoundaryEdge::UMin),
    ];
    let build = |order: ContinuityOrder| {
        let constraints = pairs
            .iter()
            .map(
                |&(slave_edge, master, master_edge)| SquareBoundaryConstraint {
                    slave_edge,
                    master_surface: master.clone(),
                    master_edge,
                    continuity: order,
                    tangent_scale: 1.0,
                    param_range: None,
                    master_ref: None,
                },
            )
            .collect();
        let op = SurfacingOperation::Square {
            c0: c0.clone(),
            c1: c1.clone(),
            d0: d0.clone(),
            d1: d1.clone(),
            crown: 0.0,
            boundary_continuity: Some(order),
        };
        let opts = SurfacingEvalOptions {
            mesh_options: None,
            boundary_options: Some(SquareBoundaryOptions {
                constraints,
                guide_rails: Vec::new(),
                guide_rail_refs: Vec::new(),
            }),
        };
        op.build_patch_with_options(&opts).expect("square patch")
    };

    let (p_g0, p_g1, p_g2) = (
        build(ContinuityOrder::G0Position),
        build(ContinuityOrder::G1Tangent),
        build(ContinuityOrder::G2Curvature),
    );
    assert!(p_g1.poles_u() >= 4 && p_g1.poles_v() >= 4);
    assert!(p_g2.poles_u() >= 6 && p_g2.poles_v() >= 6);

    for (slave_edge, master, master_edge) in pairs {
        let r0 = measure_surface_edge_continuity(master, master_edge, &p_g0, slave_edge, 17)
            .expect("g0 report");
        let r1 = measure_surface_edge_continuity(master, master_edge, &p_g1, slave_edge, 17)
            .expect("g1 report");
        let r2 = measure_surface_edge_continuity(master, master_edge, &p_g2, slave_edge, 17)
            .expect("g2 report");
        assert!(r0.max_position_gap_mm < 0.01, "G0 gap: {r0:?}");
        assert!(
            r0.max_tangent_angle_deg > 3.0,
            "G0 should break tangency: {r0:?}"
        );
        assert!(
            r1.max_position_gap_mm < 0.01 && r1.max_tangent_angle_deg < 0.5,
            "G1 failed on {slave_edge:?}: {r1:?}"
        );
        assert!(
            r2.max_position_gap_mm < 0.01
                && r2.max_tangent_angle_deg < 0.5
                && r2.max_curvature_rel_err < 0.05,
            "G2 failed on {slave_edge:?}: {r2:?}"
        );
        assert!(
            r2.max_curvature_rel_err < r1.max_curvature_rel_err * 0.5 + 1e-4,
            "G2 should improve curvature vs G1 on {slave_edge:?}: g1={r1:?}, g2={r2:?}"
        );
    }
}

#[test]
fn square_guide_rails_deflect_interior_while_preserving_boundaries_and_g1() {
    use crate::surfacing::align_rebuild::measure_surface_edge_continuity;
    use crate::surfacing::primary_surfaces::primitive_plane;
    use crate::surfacing::symmetry::SurfaceBoundaryEdge;

    let left = primitive_plane([-6.0, 0.0, 0.0], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0], 6.0, 6.0)
        .expect("left wing");
    let right = primitive_plane([6.0, 0.0, 0.0], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0], 6.0, 6.0)
        .expect("right wing");
    let c0 = NurbsCurve3D::line([0.0, 0.0, 0.0], [6.0, 0.0, 0.0]);
    let c1 = NurbsCurve3D::line([0.0, 6.0, 0.0], [6.0, 6.0, 0.0]);
    let d0 = NurbsCurve3D::line([0.0, 0.0, 0.0], [0.0, 6.0, 0.0]);
    let d1 = NurbsCurve3D::line([6.0, 0.0, 0.0], [6.0, 6.0, 0.0]);
    let rail = NurbsCurve3D::from_cvs(
        3,
        vec![
            [3.0, 0.0, 0.0],
            [3.0, 2.0, 2.5],
            [3.0, 4.0, 2.5],
            [3.0, 6.0, 0.0],
        ],
        None,
    )
    .expect("guide rail");
    let target_mid_z = rail.eval(0.5)[2];

    let op = SurfacingOperation::Square {
        c0: c0.clone(),
        c1: c1.clone(),
        d0: d0.clone(),
        d1: d1.clone(),
        crown: 0.0,
        boundary_continuity: Some(ContinuityOrder::G1Tangent),
    };
    let mk_c = |se, m: &NurbsSurfacePatch, me| SquareBoundaryConstraint {
        slave_edge: se,
        master_surface: m.clone(),
        master_edge: me,
        continuity: ContinuityOrder::G1Tangent,
        tangent_scale: 1.0,
        param_range: None,
        master_ref: None,
    };
    let opts = SurfacingEvalOptions {
        mesh_options: None,
        boundary_options: Some(SquareBoundaryOptions {
            constraints: vec![
                mk_c(SurfaceBoundaryEdge::UMin, &left, SurfaceBoundaryEdge::UMax),
                mk_c(SurfaceBoundaryEdge::UMax, &right, SurfaceBoundaryEdge::UMin),
            ],
            guide_rails: vec![rail],
            guide_rail_refs: Vec::new(),
        }),
    };
    let patch = op.build_patch_with_options(&opts).expect("guided patch");
    let center_z = patch.eval(0.5, 0.5)[2];
    assert!(
        (center_z - target_mid_z).abs() < 0.15 && center_z > 1.5,
        "guide rail must lift patch center onto rail: center_z={center_z}, rail={target_mid_z}"
    );
    for s in [0.0, 0.25, 0.5, 0.75, 1.0] {
        assert!(crate::vec3::dist(patch.eval(s, 0.0), c0.eval(s)) < 1e-5);
        assert!(crate::vec3::dist(patch.eval(s, 1.0), c1.eval(s)) < 1e-5);
        assert!(crate::vec3::dist(patch.eval(0.0, s), d0.eval(s)) < 1e-5);
        assert!(crate::vec3::dist(patch.eval(1.0, s), d1.eval(s)) < 1e-5);
    }
    let rl = measure_surface_edge_continuity(
        &left,
        SurfaceBoundaryEdge::UMax,
        &patch,
        SurfaceBoundaryEdge::UMin,
        17,
    )
    .expect("left g1");
    let rr = measure_surface_edge_continuity(
        &right,
        SurfaceBoundaryEdge::UMin,
        &patch,
        SurfaceBoundaryEdge::UMax,
        17,
    )
    .expect("right g1");
    assert!(
        rl.max_position_gap_mm < 0.01 && rl.max_tangent_angle_deg < 0.5,
        "left G1: {rl:?}"
    );
    assert!(
        rr.max_position_gap_mm < 0.01 && rr.max_tangent_angle_deg < 0.5,
        "right G1: {rr:?}"
    );
}

fn join_two_quadratics(a: &NurbsCurve3D, b: &NurbsCurve3D) -> NurbsCurve3D {
    let mut cvs = a.control_points.clone();
    cvs.extend_from_slice(&b.control_points[1..]);
    let knots = vec![0.0, 0.0, 0.0, 0.5, 0.5, 1.0, 1.0, 1.0];
    NurbsCurve3D::from_explicit(2, cvs, None, knots).expect("joined quadratic")
}

fn normal_angle_deg(a: [f64; 3], b: [f64; 3]) -> f64 {
    crate::vec3::dot(a, b)
        .abs()
        .clamp(0.0, 1.0)
        .acos()
        .to_degrees()
}

#[test]
fn square_six_sided_subrange_constraints_preserve_exact_g0_and_g1() {
    use crate::surfacing::fillets_blends::{SurfaceEdgeSide, extract_edge_curve};
    use crate::surfacing::symmetry::SurfaceBoundaryEdge as SBE;

    let (b0, b1) = (
        curved_dome_patch(0.0, 3.0, -6.0, 0.0),
        curved_dome_patch(3.0, 6.0, -6.0, 0.0),
    );
    let (t0, t1) = (
        curved_dome_patch(0.0, 3.0, 6.0, 12.0),
        curved_dome_patch(3.0, 6.0, 6.0, 12.0),
    );
    let (l, r) = (
        curved_dome_patch(-6.0, 0.0, 0.0, 6.0),
        curved_dome_patch(6.0, 12.0, 0.0, 6.0),
    );
    let c0 = join_two_quadratics(
        &extract_edge_curve(&b0, SurfaceEdgeSide::VMax).unwrap(),
        &extract_edge_curve(&b1, SurfaceEdgeSide::VMax).unwrap(),
    );
    let c1 = join_two_quadratics(
        &extract_edge_curve(&t0, SurfaceEdgeSide::VMin).unwrap(),
        &extract_edge_curve(&t1, SurfaceEdgeSide::VMin).unwrap(),
    );
    let (d0, d1) = (
        extract_edge_curve(&l, SurfaceEdgeSide::UMax).unwrap(),
        extract_edge_curve(&r, SurfaceEdgeSide::UMin).unwrap(),
    );
    let mk = |se, ms: &NurbsSurfacePatch, me, pr| SquareBoundaryConstraint {
        slave_edge: se,
        master_surface: ms.clone(),
        master_edge: me,
        continuity: ContinuityOrder::G1Tangent,
        tangent_scale: 1.0,
        param_range: pr,
        master_ref: None,
    };
    let constraints = vec![
        mk(SBE::VMin, &b0, SBE::VMax, Some([0.0, 0.5])),
        mk(SBE::VMin, &b1, SBE::VMax, Some([0.5, 1.0])),
        mk(SBE::VMax, &t0, SBE::VMin, Some([0.0, 0.5])),
        mk(SBE::VMax, &t1, SBE::VMin, Some([0.5, 1.0])),
        mk(SBE::UMin, &l, SBE::UMax, None),
        mk(SBE::UMax, &r, SBE::UMin, None),
    ];
    let op = SurfacingOperation::Square {
        c0: c0.clone(),
        c1: c1.clone(),
        d0,
        d1,
        crown: 0.0,
        boundary_continuity: Some(ContinuityOrder::G1Tangent),
    };
    let opts = SurfacingEvalOptions {
        mesh_options: None,
        boundary_options: Some(SquareBoundaryOptions {
            constraints,
            guide_rails: vec![],
            guide_rail_refs: vec![],
        }),
    };
    let patch = op
        .build_patch_with_options(&opts)
        .expect("6-sided G1 square");
    for s in [0.0, 0.25, 0.5, 0.75, 1.0] {
        assert!(crate::vec3::dist(patch.eval(s, 0.0), c0.eval(s)) < 1e-5);
        assert!(crate::vec3::dist(patch.eval(s, 1.0), c1.eval(s)) < 1e-5);
    }
    let checks = [
        (&b0, (0.5, 1.0), (0.25, 0.0)),
        (&b1, (0.5, 1.0), (0.75, 0.0)),
        (&t0, (0.5, 0.0), (0.25, 1.0)),
        (&t1, (0.5, 0.0), (0.75, 1.0)),
        (&l, (1.0, 0.5), (0.0, 0.5)),
        (&r, (0.0, 0.5), (1.0, 0.5)),
    ];
    for (master, (mu, mv), (su, sv)) in checks {
        let ang = normal_angle_deg(
            master.normal(mu, mv).unwrap(),
            patch.normal(su, sv).unwrap(),
        );
        assert!(ang < 1.0, "G1 angle {ang} deg at ({su}, {sv})");
    }
}
