// SPDX-License-Identifier: GPL-2.0-only
//! Unit tests for Skin multi-section >= 3 interpolation and full Crown controls
//! (`crown_flip`, `crown_shape`, `crown_position`; UI-COMPARE §3, #4251).

use super::{SkinCrownMode, SkinOptions, skin_surface, skin_surface_with_options};
use crate::surfacing::curves::NurbsCurve3D;
use crate::vec3;

fn cubic_section_at_y(y: f64, z_peak: f64) -> NurbsCurve3D {
    NurbsCurve3D::from_cvs(
        3,
        vec![
            [0.0, y, 0.0],
            [3.0, y, z_peak],
            [7.0, y, z_peak],
            [10.0, y, 0.0],
        ],
        None,
    )
    .expect("cubic section")
}

#[test]
fn three_section_cubic_skin_at_y_0_100_200_mm_interpolates_all_sections() {
    let s0 = cubic_section_at_y(0.0, 0.0);
    let s1 = cubic_section_at_y(10.0, 2.0);
    let s2 = cubic_section_at_y(20.0, 0.5);
    let patch = skin_surface(&[s0.clone(), s1.clone(), s2.clone()]).expect("3-section skin");
    assert_eq!(patch.u_degree, 3);
    assert_eq!(patch.v_degree, 2);

    // Exact average chord V parameter of the middle section.
    let avg_chord = |a: &NurbsCurve3D, b: &NurbsCurve3D| -> f64 {
        a.control_points
            .iter()
            .zip(b.control_points.iter())
            .map(|(&pa, &pb)| vec3::dist(pa, pb))
            .sum::<f64>()
            / (a.control_points.len() as f64)
    };
    let d0 = avg_chord(&s0, &s1);
    let d1 = avg_chord(&s1, &s2);
    let v_mid = d0 / (d0 + d1);

    // Every section must lie on the skinned surface to machine precision.
    for &u in &[0.0, 0.25, 0.5, 0.75, 1.0] {
        assert!(vec3::dist(patch.eval(u, 0.0), s0.eval(u)) < 1e-9);
        assert!(vec3::dist(patch.eval(u, v_mid), s1.eval(u)) < 1e-9);
        assert!(vec3::dist(patch.eval(u, 1.0), s2.eval(u)) < 1e-9);
    }
}

#[test]
fn skin_crown_flip_shape_and_position_control_surface_geometry_with_serde_defaults() {
    let s0 = NurbsCurve3D::line([0.0, 0.0, 0.0], [10.0, 0.0, 0.0]);
    let s1 = NurbsCurve3D::line([0.0, 10.0, 0.0], [10.0, 10.0, 0.0]);

    let base_opts = SkinOptions {
        crown: SkinCrownMode::Absolute(2.0),
        ..Default::default()
    };
    let flipped_opts = SkinOptions {
        crown: SkinCrownMode::Absolute(2.0),
        crown_flip: true,
        ..Default::default()
    };
    let shifted_opts = SkinOptions {
        crown: SkinCrownMode::Absolute(2.0),
        crown_position: 0.25,
        ..Default::default()
    };
    let shaped_opts = SkinOptions {
        crown: SkinCrownMode::Absolute(2.0),
        crown_shape: 0.8,
        ..Default::default()
    };

    let base = skin_surface_with_options(&[s0.clone(), s1.clone()], &base_opts).expect("base");
    let flipped =
        skin_surface_with_options(&[s0.clone(), s1.clone()], &flipped_opts).expect("flipped");
    let shifted =
        skin_surface_with_options(&[s0.clone(), s1.clone()], &shifted_opts).expect("shifted");
    let shaped = skin_surface_with_options(&[s0, s1], &shaped_opts).expect("shaped");

    let z_base = base.eval(0.5, 0.5)[2];
    let z_flip = flipped.eval(0.5, 0.5)[2];
    assert!((z_base.abs() - 2.0).abs() < 1e-9);
    assert!(
        (z_base + z_flip).abs() < 1e-9,
        "Crown Flip must negate bulge"
    );

    // Shifted crown reaches exact height at v=0.25 and has its apex closer to section 0 (y < 5).
    let pt_shifted = shifted.eval(0.5, 0.25);
    assert!((pt_shifted[2].abs() - 2.0).abs() < 1e-9);
    assert!(pt_shifted[1] < 4.0, "crown apex should shift toward v=0.25");

    // Shaped crown preserves exact height at v=0.5 while changing shoulder height at v=0.25.
    assert!((shaped.eval(0.5, 0.5)[2].abs() - 2.0).abs() < 1e-9);
    assert!(
        (shaped.eval(0.5, 0.25)[2] - base.eval(0.5, 0.25)[2]).abs() > 0.05,
        "Crown Shape must measurably alter cross-section fullness"
    );

    // Legacy JSON without crownFlip / crownShape / crownPosition deserializes with defaults.
    let legacy: SkinOptions = serde_json::from_str(
        r#"{
            "crown": {"absolute": 1.0},
            "topology": "open",
            "flowControl": "default",
            "rebuildSpans": null,
            "minSpanLength": 0.01,
            "structure": "singleSurface",
            "startContinuity": "g0Position",
            "endContinuity": "g0Position"
        }"#,
    )
    .expect("deserialize legacy SkinOptions");
    assert!(!legacy.crown_flip);
    assert!((legacy.crown_shape - 0.0).abs() < 1e-12);
    assert!((legacy.crown_position - 0.5).abs() < 1e-12);
}
