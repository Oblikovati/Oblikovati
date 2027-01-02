// SPDX-License-Identifier: GPL-2.0-only
//! Targeted unit tests for M49 Product Fix 2 (S1–S3, S7–S8, S15/S20/S21/S28, S24).

use super::*;
use crate::surfacing::fillets_blends::{FilletTrimType, SurfaceFilletMode, SurfaceFilletSpec};
use crate::surfacing::primary_surfaces::{
    NurbsSurfacePatch, SkinCrownMode, SkinOptions, primitive_plane, skin::SkinTopology,
};
use crate::surfacing::symmetry::SurfaceBoundaryEdge;
use crate::surfacing::trim_extend::{ExtendMode, TrimKeepRegion};
use crate::surfacing::{ContinuityOrder, NurbsCurve3D};

fn base_plane() -> NurbsSurfacePatch {
    primitive_plane([0.0; 3], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0], 4.0, 4.0).expect("plane")
}

fn cubic_plane() -> NurbsSurfacePatch {
    let mut grid = vec![vec![[0.0; 3]; 4]; 4];
    for (iu, row) in grid.iter_mut().enumerate() {
        for (iv, pt) in row.iter_mut().enumerate() {
            *pt = [4.0 * (iu as f64 / 3.0), 4.0 * (iv as f64 / 3.0), 0.0];
        }
    }
    let knots = vec![0.0, 0.0, 0.0, 0.0, 1.0, 1.0, 1.0, 1.0];
    NurbsSurfacePatch::new(3, 3, knots.clone(), knots, grid, None).expect("cubic")
}

#[test]
fn s1_s2_s3_primitives_cube_caps_sweep_and_degree_spans() {
    let cube = SurfacingOperation::PrimitiveCube {
        origin: [0.0; 3],
        size_x: 2.0,
        size_y: 3.0,
        size_z: 4.0,
        degree: Some(3),
        spans: Some(2),
    };
    let cube_body = cube.build_body_model().expect("cube body");
    assert_eq!(cube_body.faces.len(), 6);

    let cyl = SurfacingOperation::PrimitiveCylinder {
        origin: [0.0; 3],
        axis: [0.0, 0.0, 1.0],
        radius: 1.0,
        height: 2.0,
        degree: None,
        spans: None,
        sweep: Some(180.0),
        caps: Some(2),
    };
    let cyl_body = cyl.build_body_model().expect("capped cylinder");
    assert_eq!(cyl_body.faces.len(), 3, "lateral + 2 planar caps");

    let cone = SurfacingOperation::PrimitiveCone {
        origin: [0.0; 3],
        axis: [0.0, 0.0, 1.0],
        bottom_radius: 1.0,
        top_radius: 0.0,
        height: 2.0,
        degree: None,
        spans: None,
        sweep: None,
        caps: Some(2),
    };
    let cone_body = cone.build_body_model().expect("capped pointed cone");
    assert_eq!(cone_body.faces.len(), 2, "lateral + 1 bottom cap");

    let sphere = SurfacingOperation::PrimitiveSphere {
        center: [0.0; 3],
        radius: 1.0,
        degree: Some(1),
        spans: Some(8),
        sweep: Some(360.0),
        no_poles: false,
    };
    let sp = sphere.build_patch().expect("rebuilt sphere");
    assert_eq!(sp.u_degree, 1);
    assert_eq!(sp.v_degree, 1);
}

#[test]
fn s7_s8_skin_options_and_coincident_section_rejection() {
    let s0 = NurbsCurve3D::line([0.0, 0.0, 0.0], [4.0, 0.0, 0.0]);
    let s1 = NurbsCurve3D::line([0.0, 4.0, 0.0], [4.0, 4.0, 0.0]);

    let crowned = SurfacingOperation::Skin {
        sections: vec![s0.clone(), s1],
        options: Some(SkinOptions {
            crown: SkinCrownMode::Proportional(0.2),
            topology: SkinTopology::Open,
            rebuild_spans: Some(4),
            min_span_length: 0.1,
            ..Default::default()
        }),
    };
    let patch = crowned.build_patch().expect("crowned skin");
    let mid = patch.eval(0.5, 0.5);
    assert!(
        mid[2].abs() > 0.1,
        "crown should lift midpoint off z=0: {mid:?}"
    );

    // S8: coincident / identical sections must be rejected cleanly.
    let coincident = SurfacingOperation::Skin {
        sections: vec![s0.clone(), s0],
        options: None,
    };
    let err = SurfacingFeatureDefinition::new(coincident).unwrap_err();
    assert!(
        err.contains("coincident"),
        "expected coincident error, got: {err}"
    );
}

#[test]
fn s15_s20_fillet_g0_g3_and_normal_hint_error() {
    let sa = primitive_plane([0.0; 3], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0], 6.0, 6.0).expect("sa");
    let sb = primitive_plane([0.0; 3], [0.0, 0.0, 1.0], [0.0, 1.0, 0.0], 6.0, 6.0).expect("sb");

    for (mode, expected_v_deg) in [
        (SurfaceFilletMode::G0Chamfer, 1usize),
        (SurfaceFilletMode::G3Curvature, 7usize),
    ] {
        let op = SurfacingOperation::SurfaceFillet {
            spec: Box::new(SurfaceFilletSpec {
                contact: None,
                surface_a: sa.clone(),
                surface_b: sb.clone(),
                mode,
                radius: 1.0,
                radius_law: None,
                size: Default::default(),
                curvature_side: Default::default(),
                crown: Default::default(),
                spans: Default::default(),
                form_factor: 1.0,
                continuity: ContinuityOrder::G1Tangent,
                trim_type: FilletTrimType::None,
                flip_normal_a: false,
                flip_normal_b: true,
                u_samples: 7,
            }),
        };
        let patch = op.build_patch().expect("fillet patch");
        assert_eq!(patch.v_degree, expected_v_deg, "mode {mode:?}");
    }

    // S20: non-meeting surfaces mention flipping surface normals while keeping substring.
    let bad = SurfacingOperation::SurfaceFillet {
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
            trim_type: FilletTrimType::None,
            flip_normal_a: false,
            flip_normal_b: false,
            u_samples: 7,
        }),
    };
    let err = bad.build_patch().unwrap_err().to_string();
    assert!(
        err.contains("No fillet: sets do not meet within radius"),
        "{err}"
    );
    assert!(err.to_ascii_lowercase().contains("normal"), "{err}");
}

#[test]
fn s21_extend_along_edge_and_merge_toggle_and_s28_fair_uv_options() {
    let base = cubic_plane();
    let along = SurfacingOperation::ExtendSurface {
        base_surface: base.clone(),
        edge: SurfaceBoundaryEdge::UMax,
        distance: Some(1.5),
        percent: None,
        mode: ExtendMode::AlongEdge,
        merge: false,
    };
    let p_along = along.build_patch().expect("alongEdge extend");
    assert!(p_along.eval(p_along.u_domain().1, 0.5)[0] > 5.4);

    let merged = SurfacingOperation::ExtendSurface {
        base_surface: base.clone(),
        edge: SurfaceBoundaryEdge::UMax,
        distance: Some(1.5),
        percent: None,
        mode: ExtendMode::Extrapolate,
        merge: true,
    };
    let p_merged = merged.build_patch().expect("merge toggle extend");
    assert_eq!(
        p_merged.poles_u(),
        base.poles_u(),
        "a merged extrapolation preserves the pole count"
    );
    assert_linear_merge_has_a_multi_knot(&base);

    let mut noisy = base;
    noisy.cv_grid[1][1][2] = 0.8;
    let fair_u = SurfacingOperation::FairSurface {
        base_surface: noisy.clone(),
        smoothing_factor: 0.5,
        iterations: 5,
        lock_boundary: true,
        smooth_u: true,
        smooth_v: false,
        edge_influence: 0.5,
    }
    .build_patch()
    .expect("fair smoothU only");
    let fair_none = SurfacingOperation::FairSurface {
        base_surface: noisy.clone(),
        smoothing_factor: 0.5,
        iterations: 5,
        lock_boundary: true,
        smooth_u: false,
        smooth_v: false,
        edge_influence: 1.0,
    }
    .build_patch()
    .expect("fair neither U nor V");
    assert!(fair_u.cv_grid[1][1][2] < noisy.cv_grid[1][1][2]);
    assert!(
        (fair_none.cv_grid[1][1][2] - noisy.cv_grid[1][1][2]).abs()
            < crate::tolerances::SINGULARITY_TOL
    );
}

#[test]
fn s24_trim_divide_produces_two_shells_and_two_faces() {
    let op = SurfacingOperation::TrimSurface {
        base_surface: base_plane(),
        base_body: None,
        tool: SurfaceTrimTool::UvLoop {
            uv_loop: vec![[0.2, 0.2], [0.8, 0.2], [0.8, 0.8], [0.2, 0.8]],
        },
        keep: TrimKeepRegion::Divide,
        regions: Default::default(),
    };
    let body = op.build_body_model().expect("divide body");
    assert_eq!(body.faces.len(), 2);
    assert_eq!(body.lumps[0].shells.len(), 2);
}

/// The merge must not replace the linear shape with an extrapolation (#4405).
fn assert_linear_merge_has_a_multi_knot(base: &NurbsSurfacePatch) {
    let linear = SurfacingOperation::ExtendSurface {
        base_surface: base.clone(),
        edge: SurfaceBoundaryEdge::UMax,
        distance: Some(1.5),
        percent: None,
        mode: ExtendMode::Linear,
        merge: true,
    };
    let made = linear.build_patch().expect("linear merge");
    let old_edge = base.u_domain().1;
    let repeats = made.u_knots.iter().filter(|knot| **knot == old_edge);
    assert_eq!(repeats.count(), base.u_degree);
    assert_eq!(made.poles_u(), base.poles_u() + base.u_degree);
}
