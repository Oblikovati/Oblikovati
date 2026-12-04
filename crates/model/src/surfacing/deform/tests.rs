// SPDX-License-Identifier: GPL-2.0-only
//! Unit tests for M49 P4 #4259: 3D FFD lattice rig, global space deformers,
//! 3D paint/markup layers, and deterministic parametric surfacing script pipelines.

use super::{
    DeformError, LatticeFfdBox, MarkupLayer, MarkupStroke, SpaceDeformer, SurfacingScriptPipeline,
    SurfacingScriptStep, apply_space_deformer_to_curve, apply_space_deformer_to_point,
    apply_space_deformer_to_surface,
};
use crate::surfacing::curves::NurbsCurve3D;
use crate::surfacing::fillets_blends::SurfaceEdgeSide;
use crate::surfacing::primary_surfaces::{
    NurbsCurve3d, NurbsSurfacePatch, primitive_plane, skin_surface,
};
use crate::surfacing::tool_contract::ContinuityOrder;
use crate::vec3;
use std::f64::consts::{FRAC_1_SQRT_2, FRAC_PI_2, FRAC_PI_4};

fn sample_bicubic_plane_patch() -> NurbsSurfacePatch {
    let knots = vec![0.0, 0.0, 0.0, 0.0, 1.0, 1.0, 1.0, 1.0];
    let mut grid = Vec::new();
    for iu in 0..4 {
        let x = iu as f64 * (10.0 / 3.0);
        let mut row = Vec::new();
        for iv in 0..4 {
            let y = iv as f64 * (10.0 / 3.0);
            row.push([x, y, 0.0]);
        }
        grid.push(row);
    }
    NurbsSurfacePatch::new(3, 3, knots.clone(), knots, grid, None).expect("valid bicubic plane")
}

fn sample_rational_curve() -> NurbsCurve3D {
    NurbsCurve3D::from_cvs(
        2,
        vec![[0.0, 0.0, 0.0], [5.0, 2.0, 0.0], [10.0, 0.0, 0.0]],
        Some(vec![1.0, FRAC_1_SQRT_2, 1.0]),
    )
    .expect("valid rational curve")
}

#[test]
fn ffd_identity_lattice_matches_input_points_within_1e_12() {
    let ffd = LatticeFfdBox::from_bounds([-2.0, 1.0, -5.0], [8.0, 11.0, 5.0], 3, 4, 5)
        .expect("valid lattice");
    let test_points = [
        [-2.0, 1.0, -5.0],
        [8.0, 11.0, 5.0],
        [3.0, 6.0, 0.0],
        [0.5, 3.7, -1.2],
        [7.25, 9.8, 4.1],
    ];
    for p in test_points {
        let q = ffd.eval_point(p);
        let err = vec3::dist(p, q);
        assert!(err < 1e-12, "identity FFD error {err:.3e} for point {p:?}");
        assert_eq!(ffd.deform_point(p), q);
    }
}

#[test]
fn ffd_crown_deformation_lifts_nurbs_patch_center_and_anchors_corners() {
    let patch = sample_bicubic_plane_patch();
    let mut ffd =
        LatticeFfdBox::from_bounds([0.0, 0.0, -1.0], [10.0, 10.0, 1.0], 3, 3, 2).expect("lattice");
    ffd.move_lattice_point(1, 1, 0, [0.0, 0.0, 4.0])
        .expect("move bottom center");
    ffd.move_lattice_point(1, 1, 1, [0.0, 0.0, 4.0])
        .expect("move top center");

    let deformed = ffd.deform_surface(&patch).expect("deform surface");
    assert_eq!(deformed.u_degree, patch.u_degree);
    assert_eq!(deformed.v_degree, patch.v_degree);
    assert_eq!(deformed.u_knots, patch.u_knots);
    assert_eq!(deformed.v_knots, patch.v_knots);
    assert_eq!(deformed.weights, patch.weights);

    // Corners are unaffected because B_{1,2}(0) == B_{1,2}(1) == 0.
    for (u, v) in [(0.0, 0.0), (1.0, 0.0), (0.0, 1.0), (1.0, 1.0)] {
        let orig = patch.eval(u, v);
        let def = deformed.eval(u, v);
        assert!(vec3::dist(orig, def) < 1e-12, "corner ({u},{v}) moved");
    }

    // Center rises smoothly along +Z to exact analytic value 4/9.
    let center = deformed.eval(0.5, 0.5);
    assert!(
        (center[2] - 4.0 / 9.0).abs() < 1e-12,
        "expected analytic crown lift 4/9 at patch center, got z={}",
        center[2]
    );
    assert!((center[0] - 5.0).abs() < 1e-12);
    assert!((center[1] - 5.0).abs() < 1e-12);

    // Also verify FFD on a rational NURBS curve preserves weights/knots/degree.
    let curve = sample_rational_curve();
    let def_curve = ffd.deform_curve(&curve).expect("deform curve");
    assert_eq!(def_curve.degree, curve.degree);
    assert_eq!(def_curve.knots, curve.knots);
    assert_eq!(def_curve.weights, curve.weights);
    assert!(def_curve.eval(0.5)[2] > 0.0);
}

#[test]
fn ffd_rejects_invalid_bounds_orders_and_indices() {
    assert!(matches!(
        LatticeFfdBox::from_bounds([0.0; 3], [0.0, 1.0, 1.0], 2, 2, 2),
        Err(DeformError::InvalidInput(_))
    ));
    assert!(matches!(
        LatticeFfdBox::from_bounds([0.0; 3], [1.0; 3], 1, 2, 2),
        Err(DeformError::InvalidInput(_))
    ));
    let mut ffd = LatticeFfdBox::from_bounds([0.0; 3], [1.0; 3], 2, 2, 2).expect("lattice");
    assert!(matches!(
        ffd.move_lattice_point(2, 0, 0, [0.0; 3]),
        Err(DeformError::IndexOutOfBounds { .. })
    ));
}

#[test]
fn space_deformers_bend_twist_taper_stretch_preserve_nurbs_structure() {
    let curve = sample_rational_curve();
    let patch = sample_bicubic_plane_patch();

    // 1. Bend: neutral axis along +X bends isometrically toward +Z.
    // With curvature k = pi/20 (rad/unit), at x = 10: theta = pi/2, R = 20/pi -> (R, 0, R).
    let k = FRAC_PI_2 / 10.0;
    let r = 1.0 / k;
    let bend = SpaceDeformer::Bend {
        axis: [1.0, 0.0, 0.0],
        bend_dir: [0.0, 0.0, 1.0],
        origin: [0.0, 0.0, 0.0],
        angle_rad: k,
    };
    let bent_tip = apply_space_deformer_to_point([10.0, 0.0, 0.0], &bend).expect("bend pt");
    assert!(vec3::dist(bent_tip, [r, 0.0, r]) < 1e-12);
    let bent_curve = apply_space_deformer_to_curve(&curve, &bend).expect("bend curve");
    assert_eq!(bent_curve.knots, curve.knots);
    assert_eq!(bent_curve.weights, curve.weights);
    assert_eq!(bent_curve.degree, curve.degree);
    let bent_patch = apply_space_deformer_to_surface(&patch, &bend).expect("bend surface");
    assert_eq!(bent_patch.u_knots, patch.u_knots);
    assert_eq!(bent_patch.v_knots, patch.v_knots);
    assert!(bent_patch.eval(1.0, 0.5)[2] > 1.0);

    // 2. Twist: rotating around +X by pi/20 per unit turns [10, 2, 0] to [10, 0, 2].
    let twist = SpaceDeformer::Twist {
        axis: [1.0, 0.0, 0.0],
        origin: [0.0, 0.0, 0.0],
        rate_rad_per_unit: FRAC_PI_2 / 10.0,
    };
    let twisted_pt = apply_space_deformer_to_point([10.0, 2.0, 0.0], &twist).expect("twist pt");
    assert!(vec3::dist(twisted_pt, [10.0, 0.0, 2.0]) < 1e-12);
    let twisted_patch = apply_space_deformer_to_surface(&patch, &twist).expect("twist surface");
    assert_eq!(twisted_patch.u_degree, patch.u_degree);
    assert!((twisted_patch.eval(1.0, 1.0)[2] - 10.0).abs() < 1e-12);

    // 3. Taper: factor_per_unit = -0.05 along +X scales y at x=10 by 0.5.
    let taper = SpaceDeformer::Taper {
        axis: [1.0, 0.0, 0.0],
        origin: [0.0, 0.0, 0.0],
        factor_per_unit: -0.05,
    };
    let tapered_pt = apply_space_deformer_to_point([10.0, 10.0, 0.0], &taper).expect("taper pt");
    assert!(vec3::dist(tapered_pt, [10.0, 5.0, 0.0]) < 1e-12);
    let tapered_curve = apply_space_deformer_to_curve(&curve, &taper).expect("taper curve");
    assert_eq!(tapered_curve.weights, curve.weights);

    // 4. Stretch: scale = 2.0 along +X doubles X coordinate while preserving Y and Z.
    let stretch = SpaceDeformer::Stretch {
        axis: [1.0, 0.0, 0.0],
        origin: [0.0, 0.0, 0.0],
        scale: 2.0,
    };
    let stretched_patch =
        apply_space_deformer_to_surface(&patch, &stretch).expect("stretch surface");
    let far_corner = stretched_patch.eval(1.0, 1.0);
    assert!(vec3::dist(far_corner, [20.0, 10.0, 0.0]) < 1e-12);

    // 5. Identity Bend (angle_rad == 0) is exact identity.
    let zero_bend = SpaceDeformer::Bend {
        axis: [1.0, 0.0, 0.0],
        bend_dir: [0.0, 0.0, 1.0],
        origin: [0.0, 0.0, 0.0],
        angle_rad: 0.0,
    };
    assert_eq!(
        apply_space_deformer_to_point([3.0, 4.0, 5.0], &zero_bend).expect("zero bend"),
        [3.0, 4.0, 5.0]
    );
}

#[test]
fn markup_layer_crud_visibility_and_json_round_trip() {
    let mut layer = MarkupLayer::new("A-Surface Redlines");
    assert!(layer.visible);
    assert!(layer.strokes.is_empty());

    let s1 = MarkupStroke {
        id: "stroke-1".into(),
        color_rgba: [1.0, 0.2, 0.1, 1.0],
        width_px: 3.5,
        points_3d: vec![[0.0, 0.0, 0.0], [1.0, 2.0, 0.5], [3.0, 2.5, 1.0]],
        label: Some("Check G2 highlight".into()),
    };
    let s2 = MarkupStroke {
        id: "stroke-2".into(),
        color_rgba: [0.1, 0.6, 1.0, 0.8],
        width_px: 2.0,
        points_3d: vec![[5.0, 0.0, 0.0], [5.0, 4.0, 0.0]],
        label: None,
    };

    layer.add_stroke(s1.clone()).expect("add s1");
    layer.add_stroke(s2.clone()).expect("add s2");
    assert_eq!(layer.strokes.len(), 2);
    assert_eq!(layer.stroke("stroke-1"), Some(&s1));

    // Reject duplicate stroke ID.
    assert!(matches!(
        layer.add_stroke(s1.clone()),
        Err(DeformError::DuplicateId(_))
    ));

    // Toggle visibility and round-trip through JSON.
    assert!(!layer.toggle_visibility());
    assert!(!layer.visible);
    let json = layer.to_json().expect("serialize markup layer");
    let restored = MarkupLayer::from_json(&json).expect("deserialize markup layer");
    assert_eq!(restored, layer);

    // Remove and clear.
    let removed = layer.remove_stroke("stroke-1");
    assert_eq!(removed, Some(s1));
    assert_eq!(layer.strokes.len(), 1);
    layer.clear();
    assert!(layer.strokes.is_empty());
}

#[test]
fn surfacing_script_pipeline_json_round_trip_and_deterministic_eval() {
    let mut pipeline = SurfacingScriptPipeline::new("m49-hood-study");

    // Step 1 & 2: Two planar patches separated along +X to blend between.
    pipeline.push_step(SurfacingScriptStep::PrimitivePlane {
        output: "left_wing".into(),
        origin: [0.0, 0.0, 0.0],
        u_vec: [1.0, 0.0, 0.0],
        v_vec: [0.0, 1.0, 0.0],
        width: 4.0,
        height: 6.0,
    });
    pipeline.push_step(SurfacingScriptStep::PrimitivePlane {
        output: "right_wing".into(),
        origin: [8.0, 0.0, 0.0],
        u_vec: [1.0, 0.0, 0.0],
        v_vec: [0.0, 1.0, 0.0],
        width: 4.0,
        height: 6.0,
    });

    // Step 3: Blend connecting left_wing (UMax) to right_wing (UMin).
    pipeline.push_step(SurfacingScriptStep::Blend {
        output: "center_blend".into(),
        surface_a: "left_wing".into(),
        edge_a: SurfaceEdgeSide::UMax,
        surface_b: "right_wing".into(),
        edge_b: SurfaceEdgeSide::UMin,
        continuity_a: ContinuityOrder::G2Curvature,
        continuity_b: ContinuityOrder::G2Curvature,
        scale_a: 1.0,
        scale_b: 1.0,
        crown: 0.75,
        flip_edge_b: false,
    });

    // Step 4: Skin surface from two straight section curves.
    let sec0 = NurbsCurve3d::line([0.0, 0.0, 0.0], [10.0, 0.0, 0.0]);
    let sec1 = NurbsCurve3d::line([0.0, 5.0, 1.0], [10.0, 5.0, 1.0]);
    pipeline.push_step(SurfacingScriptStep::Skin {
        output: "roof_skin".into(),
        sections: vec![sec0.clone(), sec1.clone()],
    });

    // Step 5: SpaceDeform (Twist) on roof_skin.
    pipeline.push_step(SurfacingScriptStep::SpaceDeform {
        output: "twisted_roof".into(),
        input: "roof_skin".into(),
        deformer: SpaceDeformer::Twist {
            axis: [1.0, 0.0, 0.0],
            origin: [0.0, 0.0, 0.0],
            rate_rad_per_unit: FRAC_PI_4 / 10.0,
        },
    });

    // Step 6: LatticeDeform on center_blend (lift mid-X top lattice points along +Z).
    let mut lattice = LatticeFfdBox::from_bounds([4.0, 0.0, -1.0], [8.0, 6.0, 2.0], 3, 2, 2)
        .expect("script lattice");
    lattice
        .move_lattice_point(1, 0, 1, [0.0, 0.0, 1.5])
        .expect("lift lattice y=0");
    lattice
        .move_lattice_point(1, 1, 1, [0.0, 0.0, 1.5])
        .expect("lift lattice y=6");
    pipeline.push_step(SurfacingScriptStep::LatticeDeform {
        output: "crowned_blend".into(),
        input: "center_blend".into(),
        lattice,
    });

    // JSON round-trip.
    let json = pipeline.to_json().expect("serialize pipeline");
    let restored = SurfacingScriptPipeline::from_json(&json).expect("deserialize pipeline");
    assert_eq!(restored, pipeline);

    // Deterministic evaluation across original and round-tripped pipelines.
    let out1 = pipeline.evaluate().expect("eval original");
    let out2 = restored.evaluate().expect("eval restored");
    assert_eq!(out1, out2);
    assert_eq!(out1.len(), 6);

    // Sanity-check key geometry invariants.
    let direct_plane =
        primitive_plane([0.0; 3], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0], 4.0, 6.0).expect("plane");
    assert_eq!(out1["left_wing"], direct_plane);
    let direct_skin = skin_surface(&[sec0, sec1]).expect("skin");
    assert_eq!(out1["roof_skin"], direct_skin);
    assert!(out1["crowned_blend"].eval(0.5, 0.5)[2] > out1["center_blend"].eval(0.5, 0.5)[2]);

    // Missing input error is reported cleanly.
    let mut bad = SurfacingScriptPipeline::new("missing-ref");
    bad.push_step(SurfacingScriptStep::SpaceDeform {
        output: "out".into(),
        input: "nonexistent".into(),
        deformer: SpaceDeformer::Stretch {
            axis: [1.0, 0.0, 0.0],
            origin: [0.0; 3],
            scale: 1.5,
        },
    });
    assert!(matches!(bad.evaluate(), Err(DeformError::MissingInput(_))));
}
