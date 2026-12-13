// SPDX-License-Identifier: GPL-2.0-only
//! Unit tests for `Curve3D`, `DeformSurface`, and `MeshSurface` surfacing operations
//! (#4250, #4258, #4259, #4261).

use super::*;
use crate::feature::part::PartFeatureDefinition;
use crate::surfacing::mesh::TriangleMesh;

fn cubic_plane(x_offset: f64) -> NurbsSurfacePatch {
    let mut grid = vec![vec![[0.0; 3]; 4]; 4];
    for (iu, row) in grid.iter_mut().enumerate() {
        for (iv, pt) in row.iter_mut().enumerate() {
            *pt = [
                x_offset + 3.0 * (iu as f64 / 3.0),
                4.0 * (iv as f64 / 3.0),
                0.0,
            ];
        }
    }
    let knots = vec![0.0, 0.0, 0.0, 0.0, 1.0, 1.0, 1.0, 1.0];
    NurbsSurfacePatch::new(3, 3, knots.clone(), knots, grid, None).expect("cubic plane")
}

fn sample_wavy_grid_mesh(n: usize, z_amp: f64) -> TriangleMesh {
    let mut vertices = Vec::with_capacity(n * n);
    for iy in 0..n {
        for ix in 0..n {
            let z = z_amp * ((ix + iy) as f64).sin();
            vertices.push([ix as f64, iy as f64, z]);
        }
    }
    let mut triangles = Vec::with_capacity(2 * (n - 1) * (n - 1));
    for iy in 0..(n - 1) {
        for ix in 0..(n - 1) {
            let a = iy * n + ix;
            triangles.push([a, a + 1, a + n + 1]);
            triangles.push([a, a + n + 1, a + n]);
        }
    }
    TriangleMesh {
        vertices,
        triangles,
    }
}

fn round_trip_ops(ops: Vec<SurfacingOperation>) {
    for op in ops {
        let label = op.default_feature_prefix();
        let def = SurfacingFeatureDefinition::new(op)
            .unwrap_or_else(|e| panic!("{label}: valid surfacing operation: {e}"));
        let json = serde_json::to_string(&def.recipe()).expect("serialize recipe");
        let decoded: SurfacingFeatureRecipe = serde_json::from_str(&json)
            .unwrap_or_else(|e| panic!("{label}: deserialize recipe: {e}\njson={json}"));
        assert_eq!(decoded, def.recipe());
        let wrapped = PartFeatureDefinition::Surfacing(Box::new(def.clone()));
        let part_recipe = wrapped.recipe();
        assert_eq!(part_recipe.version, 88);
        let restored = PartFeatureDefinition::from_recipe(part_recipe).expect("restore");
        assert_eq!(restored, wrapped);
    }
}

#[test]
fn recipe_round_trips_and_labels_for_curve_deform_and_mesh_operations() {
    let sample_curve = NurbsCurve3D::from_cvs(
        3,
        vec![
            [0.0, 0.0, 0.0],
            [1.0, 0.0, 1.0],
            [2.0, 0.0, 1.0],
            [3.0, 0.0, 0.0],
        ],
        None,
    )
    .expect("curve");

    use SurfacingCurveKind as Ck;
    let curve_cases = [
        (Ck::CvCurve, "CvCurve", "CV Curve"),
        (Ck::EditPointCurve, "EditPointCurve", "Edit-Point Curve"),
        (Ck::BlendCurve, "BlendCurve", "Blend Curve"),
        (Ck::KeypointCurve, "KeypointCurve", "Keypoint Curve"),
        (Ck::CurveFillet, "CurveFillet", "Curve Fillet"),
        (Ck::ReverseCurve, "ReverseCurve", "Reverse Curve"),
        (Ck::RebuildCurve, "RebuildCurve", "Rebuild Curve"),
        (Ck::FairCurve, "FairCurve", "Fair Curve"),
        (Ck::PlanarizeCurve, "PlanarizeCurve", "Planarize Curve"),
        (Ck::OffsetCurve, "OffsetCurve", "Offset Curve"),
    ];

    let mut ops = Vec::new();
    for (kind, prefix, label) in curve_cases {
        let op = SurfacingOperation::Curve3D {
            kind,
            curve: sample_curve.clone(),
        };
        assert_eq!(op.default_feature_prefix(), prefix);
        assert_eq!(op.browser_kind_name(), label);
        let body = op.build_body_model().expect("curve body");
        assert!(body.faces.is_empty(), "{label}: Curve3D must have 0 faces");
        assert_eq!(body.edges.len(), 1, "{label}: Curve3D must have 1 edge");
        ops.push(op);
    }

    use SurfacingDeformKind as Dk;
    let deform_cases = [
        (Dk::LatticeFfd, "LatticeFfd", "Lattice FFD", 0.5),
        (Dk::Bend, "BendDeform", "Bend Deform", 20.0),
        (Dk::Twist, "TwistDeform", "Twist Deform", 15.0),
        (Dk::Taper, "TaperDeform", "Taper Deform", 0.15),
        (Dk::Stretch, "StretchDeform", "Stretch Deform", 1.5),
    ];
    for (kind, prefix, label, magnitude) in deform_cases {
        let op = SurfacingOperation::DeformSurface {
            kind,
            base_surface: cubic_plane(0.0),
            magnitude,
            axis: 0,
            axis_origin: None,
            range_min: 0.0,
            range_max: 1.0,
            lattice_counts: None,
        };
        assert_eq!(op.default_feature_prefix(), prefix);
        assert_eq!(op.browser_kind_name(), label);
        ops.push(op);
    }

    let grid_mesh = sample_wavy_grid_mesh(4, 0.1);

    use SurfacingMeshKind as Mk;
    let mesh_cases = [
        (Mk::MeshSmooth, "MeshSmooth", "Mesh Smooth", 2, 0.5),
        (Mk::MeshReduce, "MeshReduce", "Mesh Reduce", 8, 0.0),
        (Mk::MeshHoleFill, "MeshHoleFill", "Mesh Hole Fill", 0, 0.0),
        (Mk::MeshOffset, "MeshOffset", "Mesh Offset", 0, 0.25),
        (
            Mk::FitNurbsFromMesh,
            "FitNurbsFromMesh",
            "Fit NURBS from Mesh",
            3,
            3.0,
        ),
    ];
    for (kind, prefix, label, iterations, factor) in mesh_cases {
        let op = SurfacingOperation::MeshSurface {
            kind,
            mesh: grid_mesh.clone(),
            iterations,
            factor,
        };
        assert_eq!(op.default_feature_prefix(), prefix);
        assert_eq!(op.browser_kind_name(), label);
        ops.push(op);
    }

    round_trip_ops(ops);
}

#[test]
fn car05_fillet_auto_normal_orientation_handles_pos_and_neg_y_mirrored_corners() {
    use crate::surfacing::{
        ContinuityOrder,
        fillets_blends::{FilletTrimType, SurfaceFilletMode, SurfaceFilletSpec},
        primary_surfaces::skin_surface,
    };

    let build_corner = |y_sign: f64| {
        let top = skin_surface(&[
            NurbsCurve3D::line([0.0, 0.0, 4.0], [10.0, 0.0, 4.0]),
            NurbsCurve3D::line([0.0, y_sign * 4.0, 4.0], [10.0, y_sign * 4.0, 4.0]),
        ])
        .expect("top skin");
        let side = skin_surface(&[
            NurbsCurve3D::line([0.0, y_sign * 4.0, 0.0], [10.0, y_sign * 4.0, 0.0]),
            NurbsCurve3D::line([0.0, y_sign * 4.0, 4.0], [10.0, y_sign * 4.0, 4.0]),
        ])
        .expect("side skin");
        (top, side)
    };

    for y_sign in [1.0_f64, -1.0_f64] {
        let (top, side) = build_corner(y_sign);
        let mut spec = SurfaceFilletSpec {
            surface_a: top,
            surface_b: side,
            mode: SurfaceFilletMode::Circular,
            radius: 0.75,
            radius_law: None,
            form_factor: 1.0,
            continuity: ContinuityOrder::G1Tangent,
            trim_type: FilletTrimType::None,
            flip_normal_a: false,
            flip_normal_b: false,
            u_samples: 7,
        };
        spec.resolve_normal_orientation(None, None)
            .unwrap_or_else(|e| panic!("auto normal resolution failed for y_sign={y_sign}: {e}"));
        let op = SurfacingOperation::SurfaceFillet {
            spec: Box::new(spec),
        };
        let patch = op.build_patch().expect("fillet patch");
        assert!(patch.cv_grid.len() >= 2);
    }

    // Explicit flags must still be honored and not overridden.
    let (top_neg, side_neg) = build_corner(-1.0);
    let mut explicit_spec = SurfaceFilletSpec {
        surface_a: top_neg,
        surface_b: side_neg,
        mode: SurfaceFilletMode::Circular,
        radius: 0.75,
        radius_law: None,
        form_factor: 1.0,
        continuity: ContinuityOrder::G1Tangent,
        trim_type: FilletTrimType::None,
        flip_normal_a: false,
        flip_normal_b: false,
        u_samples: 7,
    };
    // Find which orientation fails when forced explicitly and verify Gap 24 diagnostic.
    let mut saw_explicit_failure = false;
    for (fa, fb) in [(false, false), (true, true), (true, false), (false, true)] {
        explicit_spec
            .resolve_normal_orientation(Some(fa), Some(fb))
            .expect("explicit flags accepted");
        assert_eq!(explicit_spec.flip_normal_a, fa);
        assert_eq!(explicit_spec.flip_normal_b, fb);
        if let Err(err) = explicit_spec.build() {
            saw_explicit_failure = true;
            assert!(
                err.contains("No fillet: sets do not meet within radius"),
                "unexpected error: {err}"
            );
            assert!(
                err.contains("flipNormalA=")
                    && err.contains("flipNormalB=")
                    && err.contains("succeeds)"),
                "expected actionable working flip hint in error, got: {err}"
            );
        }
    }
    assert!(
        saw_explicit_failure,
        "at least one explicit flip combination should be rejected as non-meeting"
    );

    // Partial explicit flip that fails must also report the working combination.
    let mut partial_failed = false;
    for fa in [false, true] {
        let mut s = explicit_spec.clone();
        if let Err(err) = s.resolve_normal_orientation(Some(fa), None) {
            partial_failed = true;
            assert!(
                err.contains("No fillet: sets do not meet within radius")
                    && err.contains("flipNormalA=")
                    && err.contains("flipNormalB=")
                    && err.contains("succeeds)"),
                "expected actionable working flip hint for partial explicit flip, got: {err}"
            );
        }
    }
    assert!(
        partial_failed,
        "at least one partial explicit flipNormalA should fail and report working flips"
    );
}

#[test]
fn car06_curve3d_cv_edit_point_section_and_skin_consumption() {
    use crate::surfacing::{
        primary_surfaces::skin_surface, trim_extend::surface_plane_section_curve,
    };

    // 1. CV curve
    let cv_curve = NurbsCurve3D::from_cvs(
        3,
        vec![
            [0.0, 0.0, 0.0],
            [2.0, 0.0, 1.5],
            [4.0, 0.0, 1.5],
            [6.0, 0.0, 0.0],
        ],
        None,
    )
    .expect("cv curve");
    let cv_op = SurfacingOperation::Curve3D {
        kind: SurfacingCurveKind::CvCurve,
        curve: cv_curve.clone(),
    };
    assert_eq!(cv_op.build_body_model().expect("cv body").edges.len(), 1);

    // 2. Edit-Point interpolated curve passing through designer hardpoints
    let hardpoints = [
        [0.0, 3.0, 0.2],
        [2.0, 3.0, 1.8],
        [4.0, 3.0, 1.4],
        [6.0, 3.0, 0.5],
    ];
    let ep_curve = NurbsCurve3D::interpolate_edit_points(3, &hardpoints).expect("edit point");
    let (t0, t1) = ep_curve.domain();
    for hp in &hardpoints {
        let min_d = (0..=80)
            .map(|i| {
                let t = t0 + (t1 - t0) * (i as f64 / 80.0);
                crate::vec3::dist(ep_curve.eval(t), *hp)
            })
            .fold(f64::INFINITY, f64::min);
        assert!(min_d < 0.05, "hardpoint {hp:?} not interpolated: {min_d}");
    }
    let ep_op = SurfacingOperation::Curve3D {
        kind: SurfacingCurveKind::EditPointCurve,
        curve: ep_curve.clone(),
    };
    assert_eq!(ep_op.build_body_model().expect("ep body").edges.len(), 1);

    // 3. Section curve intersecting a skinned surface with plane Y = 1.5
    let base_skin = skin_surface(&[cv_curve.clone(), ep_curve.clone()]).expect("base skin");
    let sec_curve =
        surface_plane_section_curve(&base_skin, [0.0, 1.5, 0.0], [0.0, 1.0, 0.0], 3, 21)
            .expect("section curve");
    let (s0, s1) = sec_curve.domain();
    for i in 0..=10 {
        let t = s0 + (s1 - s0) * (i as f64 / 10.0);
        let p = sec_curve.eval(t);
        assert!(
            (p[1] - 1.5).abs() < 1e-3,
            "section curve point {p:?} drifted off plane Y=1.5"
        );
    }
    let sec_op = SurfacingOperation::Curve3D {
        kind: SurfacingCurveKind::SectionCurve,
        curve: sec_curve.clone(),
    };
    assert_eq!(sec_op.default_feature_prefix(), "SectionCurve");
    assert_eq!(sec_op.browser_kind_name(), "Section Curve");
    assert_eq!(sec_op.build_body_model().expect("sec body").edges.len(), 1);

    // 4. Consume CV + Section + EditPoint curves in a Skin feature
    let skin_op = SurfacingOperation::Skin {
        sections: vec![cv_curve, sec_curve, ep_curve],
        options: None,
    };
    let skin_body = skin_op.build_body_model().expect("skin from curves");
    assert_eq!(skin_body.faces.len(), 1);
    round_trip_ops(vec![cv_op, ep_op, sec_op, skin_op]);
}

#[test]
fn deform_axis_origin_measurably_changes_all_deform_modes() {
    let base = cubic_plane(0.0);
    let cases = [
        (SurfacingDeformKind::LatticeFfd, 0.8),
        (SurfacingDeformKind::Bend, 25.0),
        (SurfacingDeformKind::Twist, 25.0),
        (SurfacingDeformKind::Taper, 0.4),
        (SurfacingDeformKind::Stretch, 1.4),
    ];
    for (kind, magnitude) in cases {
        let op_a = SurfacingOperation::DeformSurface {
            kind,
            base_surface: base.clone(),
            magnitude,
            axis: 0,
            axis_origin: Some([0.0, 0.0, 0.0]),
            range_min: 0.0,
            range_max: 1.0,
            lattice_counts: Some([3, 3, 2]),
        };
        let op_b = SurfacingOperation::DeformSurface {
            kind,
            base_surface: base.clone(),
            magnitude,
            axis: 0,
            axis_origin: Some([4.0, 3.0, 1.0]),
            range_min: 0.0,
            range_max: 1.0,
            lattice_counts: Some([3, 3, 2]),
        };
        let pa = op_a.build_patch().expect("deform origin A");
        let pb = op_b.build_patch().expect("deform origin B");
        let max_delta = pa
            .cv_grid
            .iter()
            .flatten()
            .zip(pb.cv_grid.iter().flatten())
            .map(|(a, b)| {
                ((a[0] - b[0]).powi(2) + (a[1] - b[1]).powi(2) + (a[2] - b[2]).powi(2)).sqrt()
            })
            .fold(0.0_f64, f64::max);
        assert!(
            max_delta > 1e-2,
            "{kind:?}: axisOrigin shift must measurably move CVs (max_delta={max_delta})"
        );
    }
}

#[test]
fn nurbs_to_mesh_solid_vs_sheet_produces_distinct_bodies() {
    let mesh = sample_wavy_grid_mesh(4, 0.25);
    let sheet_op = SurfacingOperation::MeshSurface {
        kind: SurfacingMeshKind::NurbsToMesh,
        mesh: mesh.clone(),
        iterations: 0,
        factor: 0.0,
    };
    let solid_op = SurfacingOperation::MeshSurface {
        kind: SurfacingMeshKind::NurbsToMesh,
        mesh,
        iterations: 1,
        factor: 0.0,
    };
    let sheet_body = sheet_op.build_body_model().expect("sheet mesh body");
    let solid_body = solid_op.build_body_model().expect("solid mesh body");
    assert!(!sheet_body.solid && sheet_body.faces.len() == 1);
    assert!(solid_body.solid && solid_body.faces.len() == 6);
    assert!(solid_op.build_patch().is_err());

    let flat_solid = SurfacingOperation::MeshSurface {
        kind: SurfacingMeshKind::NurbsToMesh,
        mesh: sample_wavy_grid_mesh(4, 0.0),
        iterations: 1,
        factor: 0.0,
    };
    assert!(flat_solid.build_body_model().is_err());
}

#[test]
fn fit_nurbs_from_mesh_preserves_degrees_4_and_5_and_rejects_out_of_range() {
    let dense = sample_wavy_grid_mesh(6, 0.2);
    for deg in [4u32, 5u32] {
        let op = SurfacingOperation::MeshSurface {
            kind: SurfacingMeshKind::FitNurbsFromMesh,
            mesh: dense.clone(),
            iterations: deg,
            factor: f64::from(deg),
        };
        let patch = op.build_patch().expect("degree 4..=5 fit");
        assert_eq!(patch.u_degree, deg as usize);
        assert_eq!(patch.v_degree, deg as usize);
    }
    for (iters, factor) in [(6, 3.0), (3, 6.0), (3, -1.0)] {
        let bad = SurfacingOperation::MeshSurface {
            kind: SurfacingMeshKind::FitNurbsFromMesh,
            mesh: dense.clone(),
            iterations: iters,
            factor,
        };
        assert!(
            bad.build_patch().is_err(),
            "expected error for ({iters}, {factor})"
        );
    }
    let too_coarse = SurfacingOperation::MeshSurface {
        kind: SurfacingMeshKind::FitNurbsFromMesh,
        mesh: sample_wavy_grid_mesh(4, 0.2),
        iterations: 4,
        factor: 4.0,
    };
    assert!(too_coarse.build_patch().is_err());
}
