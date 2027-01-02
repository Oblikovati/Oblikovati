// SPDX-License-Identifier: GPL-2.0-only
//! Unit tests for first-class `SurfacingOperation` recipes, validation, and browser labels.

mod tests_ext;
mod tests_mesh_square;
mod tests_s1_s28;

use super::*;
use crate::feature::part::PartFeatureDefinition;
use crate::surfacing::fillets_blends::{
    FilletTrimType, FlangeDirection, FlangeSpec, FreeformBlendSpec, SurfaceEdgeSide,
    SurfaceFilletMode, SurfaceFilletSpec,
};
use crate::surfacing::primary_surfaces::{NurbsSurfacePatch, primitive_plane};
use crate::surfacing::subd::SubdCage;
use crate::surfacing::symmetry::SurfaceBoundaryEdge;
use crate::surfacing::trim_extend::{ExtendMode, TrimKeepRegion, trim_surface_with_uv_loop};
use crate::surfacing::{ContinuityOrder, NurbsCurve3D};
use std::collections::BTreeMap;

fn line_x(y: f64) -> NurbsCurve3D {
    NurbsCurve3D::line([0.0, y, 0.0], [4.0, y, 0.0])
}

fn base_plane() -> NurbsSurfacePatch {
    primitive_plane([0.0; 3], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0], 4.0, 4.0).expect("plane")
}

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
fn recipe_round_trips_for_all_primary_operations() {
    let ops = vec![
        SurfacingOperation::Skin {
            sections: vec![line_x(0.0), line_x(3.0)],
            options: None,
        },
        SurfacingOperation::Rail {
            profile: NurbsCurve3D::line([0.0, 0.0, 0.0], [0.0, 2.0, 0.0]),
            more_profiles: Vec::new(),
            rail_1: NurbsCurve3D::line([0.0, 0.0, 0.0], [5.0, 0.0, 0.0]),
            rail_2: None,
            crown: 0.0,
            continuity: None,
            parallel: false,
            shape: Default::default(),
        },
        SurfacingOperation::Square {
            c0: NurbsCurve3D::line([0.0, 0.0, 0.0], [2.0, 0.0, 0.0]),
            c1: NurbsCurve3D::line([0.0, 2.0, 0.0], [2.0, 2.0, 0.0]),
            d0: NurbsCurve3D::line([0.0, 0.0, 0.0], [0.0, 2.0, 0.0]),
            d1: NurbsCurve3D::line([2.0, 0.0, 0.0], [2.0, 2.0, 0.0]),
            crown: 0.0,
            boundary_continuity: None,
            fill: Default::default(),
        },
        SurfacingOperation::Revolve {
            profile: NurbsCurve3D::line([2.0, 0.0, 0.0], [2.0, 0.0, 3.0]),
            axis_origin: [0.0, 0.0, 0.0],
            axis_dir: [0.0, 0.0, 1.0],
            angle_rad: std::f64::consts::PI,
            axis_feature: None,
            turn: None,
        },
        SurfacingOperation::PrimitivePlane {
            origin: [0.0, 0.0, 0.0],
            u_axis: [1.0, 0.0, 0.0],
            v_axis: [0.0, 1.0, 0.0],
            width: 4.0,
            height: 3.0,
            degree: None,
            spans: None,
        },
        SurfacingOperation::PrimitiveCylinder {
            origin: [0.0, 0.0, 0.0],
            axis: [0.0, 0.0, 1.0],
            radius: 2.0,
            height: 5.0,
            degree: None,
            spans: None,
            sweep: None,
            caps: None,
        },
        SurfacingOperation::PrimitiveSphere {
            center: [0.0, 0.0, 0.0],
            radius: 2.5,
            degree: None,
            spans: None,
            sweep: None,
            no_poles: false,
        },
        SurfacingOperation::PrimitiveCone {
            origin: [0.0, 0.0, 0.0],
            axis: [0.0, 0.0, 1.0],
            bottom_radius: 3.0,
            top_radius: 1.0,
            height: 4.0,
            degree: None,
            spans: None,
            sweep: None,
            caps: None,
        },
        SurfacingOperation::PrimitiveTorus {
            center: [0.0, 0.0, 0.0],
            axis: [0.0, 0.0, 1.0],
            major_radius: 5.0,
            minor_radius: 1.0,
            degree: None,
            spans: None,
            sweep: None,
        },
        SurfacingOperation::PrimitiveCube {
            origin: [0.0, 0.0, 0.0],
            size_x: 2.0,
            size_y: 2.0,
            size_z: 2.0,
            degree: None,
            spans: None,
        },
        SurfacingOperation::SetPlanar {
            boundary: crate::surfacing::keypoint_curves::keypoint_circle(
                [0.0; 3],
                [0.0, 0.0, 1.0],
                2.0,
            )
            .expect("circle"),
            more_loops: Vec::new(),
            planarity_tol: 1e-4,
        },
        SurfacingOperation::SurfaceOffset {
            base_surface: base_plane(),
            base_body: None,
            distance: 1.25,
            recipe: Default::default(),
        },
        SurfacingOperation::FreeformBlend {
            spec: Box::new(FreeformBlendSpec {
                surface_a: primitive_plane(
                    [-4.0, 0.0, 0.0],
                    [1.0, 0.0, 0.0],
                    [0.0, 1.0, 0.0],
                    2.0,
                    4.0,
                )
                .expect("sa"),
                edge_a: SurfaceEdgeSide::UMax,
                surface_b: primitive_plane(
                    [2.0, 0.0, 0.0],
                    [1.0, 0.0, 0.0],
                    [0.0, 1.0, 0.0],
                    2.0,
                    4.0,
                )
                .expect("sb"),
                edge_b: SurfaceEdgeSide::UMin,
                continuity_a: ContinuityOrder::G1Tangent,
                continuity_b: ContinuityOrder::G1Tangent,
                scale_a: 1.0,
                scale_b: 1.0,
                crown: 0.0,
                flip_edge_b: false,
            }),
        },
        SurfacingOperation::Flange {
            spec: Box::new(FlangeSpec {
                base_surface: base_plane(),
                edge: SurfaceEdgeSide::VMax,
                direction: FlangeDirection::PullDirection([0.0, 0.0, 1.0]),
                draft_angle_deg: 5.0,
                length: 2.0,
                crown: 0.0,
                flip: false,
                iso_at: None,
            }),
        },
    ];
    round_trip_ops(ops);
}

#[test]
fn recipe_round_trips_for_step7b_remaining_surfacing_operations() {
    let sa = primitive_plane([0.0; 3], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0], 6.0, 6.0).expect("sa");
    let sb = primitive_plane([0.0; 3], [0.0, 0.0, 1.0], [0.0, 1.0, 0.0], 6.0, 6.0).expect("sb");
    let trimmed = trim_surface_with_uv_loop(
        &base_plane(),
        &[[0.2, 0.2], [0.8, 0.2], [0.8, 0.8], [0.2, 0.8]],
        TrimKeepRegion::KeepInside,
    )
    .expect("trimmed");
    let mut noisy = cubic_plane(0.0);
    noisy.cv_grid[1][1][2] = 0.6;
    let box_cage = SubdCage::box_cage(4.0, 4.0, 4.0).expect("box cage");

    let ops = vec![
        SurfacingOperation::SurfaceFillet {
            spec: Box::new(SurfaceFilletSpec {
                contact: None,
                surface_a: sa,
                surface_b: sb,
                mode: SurfaceFilletMode::Circular,
                radius: 1.0,
                radius_law: None,
                size: Default::default(),
                curvature_side: Default::default(),
                crown: Default::default(),
                spans: Default::default(),
                form_factor: 1.0,
                continuity: ContinuityOrder::G1Tangent,
                trim_type: FilletTrimType::Automatic,
                flip_normal_a: false,
                flip_normal_b: true,
                u_samples: 9,
            }),
        },
        SurfacingOperation::TrimSurface {
            base_surface: base_plane(),
            base_body: None,
            tool: SurfaceTrimTool::UvLoop {
                uv_loop: vec![[0.2, 0.2], [0.8, 0.2], [0.8, 0.8], [0.2, 0.8]],
            },
            keep: TrimKeepRegion::KeepInside,
            regions: Default::default(),
        },
        SurfacingOperation::TrimSurface {
            base_surface: base_plane(),
            base_body: None,
            tool: SurfaceTrimTool::Plane {
                origin: [1.7, 0.0, 0.0],
                normal: [1.0, 0.0, 0.0],
            },
            keep: TrimKeepRegion::KeepInside,
            regions: Default::default(),
        },
        SurfacingOperation::UntrimSurface {
            body: Box::new(trimmed),
            face_index: 0,
            last_only: false,
        },
        SurfacingOperation::ExtendSurface {
            base_surface: base_plane(),
            edge: SurfaceBoundaryEdge::UMax,
            distance: Some(2.0),
            percent: None,
            mode: ExtendMode::Linear,
            merge: false,
        },
        SurfacingOperation::ExtendSurface {
            base_surface: base_plane(),
            edge: SurfaceBoundaryEdge::VMax,
            distance: None,
            percent: Some(50.0),
            mode: ExtendMode::Extrapolate,
            merge: false,
        },
        SurfacingOperation::AlignSurface {
            master_surface: cubic_plane(0.0),
            master_edge: SurfaceBoundaryEdge::UMax,
            slave_surface: cubic_plane(3.2),
            slave_edge: SurfaceBoundaryEdge::UMin,
            continuity: ContinuityOrder::G2Curvature,
            gap: None,
            options: None,
        },
        SurfacingOperation::RebuildSurface {
            base_surface: base_plane(),
            u_degree: 3,
            v_degree: 3,
            u_spans: 2,
            v_spans: 2,
            non_rational: false,
            max_deviation: None,
        },
        SurfacingOperation::FairSurface {
            base_surface: noisy,
            smoothing_factor: 0.5,
            iterations: 6,
            lock_boundary: true,
            smooth_u: true,
            smooth_v: true,
            edge_influence: 1.0,
        },
        SurfacingOperation::SubdSurface {
            vertices: box_cage.vertices,
            faces: box_cage.faces,
            subdiv_levels: 2,
            edge_creases: vec![SubdEdgeCrease {
                v0: 0,
                v1: 1,
                sharpness: 0.5,
            }],
            vertex_creases: BTreeMap::new(),
        },
    ];
    round_trip_ops(ops);
}

#[test]
fn recipe_rejects_unknown_fields_and_invalid_version() {
    let bad_json = r#"{"version":1,"operation":{"op":"primitiveSphere","params":{"center":[0,0,0],"radius":2.0}},"extra":true}"#;
    assert!(serde_json::from_str::<SurfacingFeatureRecipe>(bad_json).is_err());

    let bad_op_json = r#"{"version":1,"operation":{"op":"primitiveSphere","params":{"center":[0,0,0],"radius":2.0,"bogus":1}}}"#;
    assert!(serde_json::from_str::<SurfacingFeatureRecipe>(bad_op_json).is_err());

    let bad_trim_tool = r#"{"version":1,"operation":{"op":"trimSurface","params":{"baseSurface":null,"tool":{"kind":"plane","params":{"origin":[0,0,0],"normal":[1,0,0],"extra":1}},"keep":"keepInside"}}}"#;
    assert!(serde_json::from_str::<SurfacingFeatureRecipe>(bad_trim_tool).is_err());

    let bad_version = SurfacingFeatureRecipe {
        tool: String::new(),
        keeps_source: false,
        named_faces: false,
        detach: None,
        attach: None,
        version: 2,
        operation: SurfacingOperation::PrimitiveSphere {
            center: [0.0; 3],
            radius: 1.0,
            degree: None,
            spans: None,
            sweep: None,
            no_poles: false,
        },
        input_refs: SurfacingInputRefs::default(),
        curve_edit_recipe: None,
        mesh_options: None,
        boundary_options: None,
    };
    assert!(
        SurfacingFeatureDefinition::from_recipe(&bad_version)
            .unwrap_err()
            .contains("expected 1")
    );
}

#[test]
fn invalid_geometry_is_rejected_at_construction() {
    let err = SurfacingFeatureDefinition::new(SurfacingOperation::PrimitiveSphere {
        center: [0.0; 3],
        radius: -1.0,
        degree: None,
        spans: None,
        sweep: None,
        no_poles: false,
    })
    .unwrap_err();
    assert!(err.contains("surfacing feature validation"));

    let err_extend = SurfacingFeatureDefinition::new(SurfacingOperation::ExtendSurface {
        base_surface: base_plane(),
        edge: SurfaceBoundaryEdge::UMax,
        distance: Some(1.0),
        percent: Some(25.0),
        mode: ExtendMode::Linear,
        merge: false,
    })
    .unwrap_err();
    assert!(err_extend.contains("not both"));
}
