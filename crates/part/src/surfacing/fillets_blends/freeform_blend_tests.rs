// SPDX-License-Identifier: GPL-2.0-only
use super::*;
use crate::surfacing::fillets_blends::edge_eval::measure_surface_junction_continuity;
use crate::surfacing::tool_contract::ClassAContinuityTolerances;

fn curved_panel(x_offset: f64, z_sign: f64) -> NurbsSurfacePatch {
    // Bicubic Bezier patch with smooth curvature along both U (cross) and V (edge).
    let mut grid = vec![vec![[0.0; 3]; 4]; 4];
    for (iu, row) in grid.iter_mut().enumerate() {
        let s = iu as f64 / 3.0;
        let x = x_offset + 4.0 * s;
        let camber_x = z_sign * 0.6 * (s - 0.5) * (s - 0.5);
        for (iv, pt) in row.iter_mut().enumerate() {
            let t = iv as f64 / 3.0;
            let y = 8.0 * t;
            let camber_y = 0.4 * (t - 0.5) * (t - 0.5);
            *pt = [x, y, camber_x + camber_y];
        }
    }
    let knots = clamped_bezier_knots(3);
    NurbsSurfacePatch::new(3, 3, knots.clone(), knots, grid, None).expect("curved panel")
}

#[test]
fn freeform_blend_satisfies_g0_g1_g2_g3_within_class_a_tolerances() {
    let surf_a = curved_panel(-7.0, 1.0);
    let surf_b = curved_panel(3.0, -1.0);
    let strict_tol = ClassAContinuityTolerances {
        position_mm: 1e-4,
        tangent_deg: 0.05,
        curvature_ratio: 0.01,
        curvature_rate_ratio: 0.02,
    };

    for (order, expected_v_deg) in [
        (ContinuityOrder::G0Position, 1),
        (ContinuityOrder::G1Tangent, 3),
        (ContinuityOrder::G2Curvature, 5),
        (ContinuityOrder::G3CurvatureRate, 7),
    ] {
        let spec = FreeformBlendSpec {
            surface_a: surf_a.clone(),
            edge_a: SurfaceEdgeSide::UMax,
            surface_b: surf_b.clone(),
            edge_b: SurfaceEdgeSide::UMin,
            continuity_a: order,
            continuity_b: order,
            scale_a: 1.0,
            scale_b: 1.0,
            crown: 0.0,
            flip_edge_b: false,
        };
        let blend = spec.build().expect("freeform blend");
        assert_eq!(blend.v_degree, expected_v_deg);

        let ja = measure_surface_junction_continuity(
            &surf_a,
            SurfaceEdgeSide::UMax,
            &blend,
            SurfaceEdgeSide::VMin,
            false,
            12,
        )
        .expect("ja");
        let jb = measure_surface_junction_continuity(
            &blend,
            SurfaceEdgeSide::VMax,
            &surf_b,
            SurfaceEdgeSide::UMin,
            false,
            12,
        )
        .expect("jb");
        assert!(
            ja.satisfies(order, strict_tol),
            "edge_a failed {order:?}: {ja:?}"
        );
        assert!(
            jb.satisfies(order, strict_tol),
            "edge_b failed {order:?}: {jb:?}"
        );
    }
}

#[test]
fn freeform_blend_crown_preserves_g2_continuity_and_shifts_midpoint() {
    let surf_a = curved_panel(-7.0, 1.0);
    let surf_b = curved_panel(3.0, 1.0);
    let base_spec = FreeformBlendSpec {
        surface_a: surf_a.clone(),
        edge_a: SurfaceEdgeSide::UMax,
        surface_b: surf_b.clone(),
        edge_b: SurfaceEdgeSide::UMin,
        continuity_a: ContinuityOrder::G2Curvature,
        continuity_b: ContinuityOrder::G2Curvature,
        scale_a: 1.0,
        scale_b: 1.0,
        crown: 0.0,
        flip_edge_b: false,
    };
    let flat = base_spec.build().expect("flat g2 blend");
    let mut crowned_spec = base_spec;
    crowned_spec.crown = 0.75;
    let crowned = crowned_spec.build().expect("crowned g2 blend");
    assert_eq!(crowned.v_degree, 6);

    let mid_shift = vec3::dist(flat.eval(0.5, 0.5), crowned.eval(0.5, 0.5));
    assert!(
        (mid_shift - 0.75).abs() < 0.02,
        "expected ~0.75 cm crown shift, got {mid_shift}"
    );

    let tol = ClassAContinuityTolerances::default();
    let ja = measure_surface_junction_continuity(
        &surf_a,
        SurfaceEdgeSide::UMax,
        &crowned,
        SurfaceEdgeSide::VMin,
        false,
        10,
    )
    .expect("ja");
    let jb = measure_surface_junction_continuity(
        &crowned,
        SurfaceEdgeSide::VMax,
        &surf_b,
        SurfaceEdgeSide::UMin,
        false,
        10,
    )
    .expect("jb");
    assert!(ja.satisfies(ContinuityOrder::G2Curvature, tol), "{ja:?}");
    assert!(jb.satisfies(ContinuityOrder::G2Curvature, tol), "{jb:?}");
}
