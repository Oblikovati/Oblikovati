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

    let curve_cases = [
        (SurfacingCurveKind::CvCurve, "CvCurve", "CV Curve"),
        (
            SurfacingCurveKind::EditPointCurve,
            "EditPointCurve",
            "Edit-Point Curve",
        ),
        (SurfacingCurveKind::BlendCurve, "BlendCurve", "Blend Curve"),
        (
            SurfacingCurveKind::KeypointCurve,
            "KeypointCurve",
            "Keypoint Curve",
        ),
        (
            SurfacingCurveKind::CurveFillet,
            "CurveFillet",
            "Curve Fillet",
        ),
        (
            SurfacingCurveKind::ReverseCurve,
            "ReverseCurve",
            "Reverse Curve",
        ),
        (
            SurfacingCurveKind::RebuildCurve,
            "RebuildCurve",
            "Rebuild Curve",
        ),
        (SurfacingCurveKind::FairCurve, "FairCurve", "Fair Curve"),
        (
            SurfacingCurveKind::PlanarizeCurve,
            "PlanarizeCurve",
            "Planarize Curve",
        ),
        (
            SurfacingCurveKind::OffsetCurve,
            "OffsetCurve",
            "Offset Curve",
        ),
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

    let deform_cases = [
        (
            SurfacingDeformKind::LatticeFfd,
            "LatticeFfd",
            "Lattice FFD",
            0.5,
        ),
        (SurfacingDeformKind::Bend, "BendDeform", "Bend Deform", 20.0),
        (
            SurfacingDeformKind::Twist,
            "TwistDeform",
            "Twist Deform",
            15.0,
        ),
        (
            SurfacingDeformKind::Taper,
            "TaperDeform",
            "Taper Deform",
            0.15,
        ),
        (
            SurfacingDeformKind::Stretch,
            "StretchDeform",
            "Stretch Deform",
            1.5,
        ),
    ];
    for (kind, prefix, label, magnitude) in deform_cases {
        let op = SurfacingOperation::DeformSurface {
            kind,
            base_surface: cubic_plane(0.0),
            magnitude,
            axis: 0,
            range_min: 0.0,
            range_max: 1.0,
            lattice_counts: None,
        };
        assert_eq!(op.default_feature_prefix(), prefix);
        assert_eq!(op.browser_kind_name(), label);
        ops.push(op);
    }

    let mut vertices = Vec::new();
    for iy in 0..4 {
        for ix in 0..4 {
            vertices.push([ix as f64, iy as f64, 0.1 * ((ix + iy) as f64).sin()]);
        }
    }
    let mut triangles = Vec::new();
    for iy in 0..3 {
        for ix in 0..3 {
            let a = iy * 4 + ix;
            triangles.push([a, a + 1, a + 5]);
            triangles.push([a, a + 5, a + 4]);
        }
    }
    let grid_mesh = TriangleMesh {
        vertices,
        triangles,
    };

    let mesh_cases = [
        (
            SurfacingMeshKind::MeshSmooth,
            "MeshSmooth",
            "Mesh Smooth",
            2,
            0.5,
        ),
        (
            SurfacingMeshKind::MeshReduce,
            "MeshReduce",
            "Mesh Reduce",
            8,
            0.0,
        ),
        (
            SurfacingMeshKind::MeshHoleFill,
            "MeshHoleFill",
            "Mesh Hole Fill",
            0,
            0.0,
        ),
        (
            SurfacingMeshKind::MeshOffset,
            "MeshOffset",
            "Mesh Offset",
            0,
            0.25,
        ),
        (
            SurfacingMeshKind::FitNurbsFromMesh,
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
