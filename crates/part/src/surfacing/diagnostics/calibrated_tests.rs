// SPDX-License-Identifier: GPL-2.0-only
//! Calibration tests verifying `oblikovati-model::surfacing::diagnostics` against the
//! measured Alias Surface 2027.1 reference values in `VISUAL-ANALYSIS-MATH.md`.

use super::*;
use std::collections::BTreeSet;

#[test]
fn sphere_ccs_sweep_matches_measured_alias_hues() {
    // VISUAL-ANALYSIS-MATH.md §1.3: sphere with k = -0.04 (radius = 25).
    let k = -0.04_f64;
    let measured = [
        (0.01, 145.0, 6.0),
        (0.05, 134.0, 5.0),
        (0.10, 104.0, 6.0),
        (0.20, 60.0, 6.0),
        (0.50, 29.0, 4.0),
        (2.00, 8.0, 3.0),
        (5.00, 4.0, 2.0),
        (10.0, 2.0, 2.0),
        (50.0, 1.0, 2.0),
    ];
    for (ccs, expected_hue, tol_deg) in measured {
        let hue = curvature_hue_deg(k, ccs);
        assert!(
            (hue - expected_hue).abs() <= tol_deg,
            "CCS {ccs}: expected hue ~{expected_hue}° ± {tol_deg}°, got {hue:.2}°"
        );
    }
    // Zero curvature is exact green (150°); strongly positive saturates at pink (328°, not 360°).
    assert!((curvature_hue_deg(0.0, 1.0) - 150.0).abs() < 1e-9);
    let strong_pos = curvature_hue_deg(1.0, 1.0);
    assert!(
        (strong_pos - 328.0).abs() < 1e-3,
        "positive asymptote must be 328° (pink/magenta), got {strong_pos:.3}°"
    );
}

#[test]
fn torus_gaussian_curvature_matches_measured_steep_s_curve() {
    // VISUAL-ANALYSIS-MATH.md §1.3.1: K=0 green 150°, K<0 red 0°, K>0 pink 328°, |c|~5e-4 near full travel.
    assert!((gaussian_curvature_hue_deg(0.0, 1.0) - 150.0).abs() < 1e-9);
    assert!(gaussian_curvature_hue_deg(-3.4e-3, 1.0) < 1.0);
    assert!(gaussian_curvature_hue_deg(-5.5e-4, 1.0) < 18.0);
    assert!(gaussian_curvature_hue_deg(4.7e-4, 1.0) > 300.0);
    assert!((gaussian_curvature_hue_deg(2.0e-3, 1.0) - 328.0).abs() < 1.0);
}

#[test]
fn curvature_use_bands_quantizes_into_twelve_flat_bands_and_radius_limits() {
    let banded = CurvatureColorConfig {
        use_bands: true,
        ..CurvatureColorConfig::default()
    };
    let mut distinct_hues = BTreeSet::new();
    for i in -200..=200 {
        let k = f64::from(i) * 0.002;
        let q = quantize_curvature_hue_deg(curvature_hue_deg(k, 1.0));
        distinct_hues.insert((q * 100.0).round() as i64);
        let rgba = eval_curvature_color_rgba(k, false, &banded);
        assert!(rgba.iter().all(|c| (0.0..=1.0).contains(c)));
    }
    assert_eq!(distinct_hues.len(), CURVATURE_BAND_COUNT);

    // Min Radius Limit = 5 on torus minor radius 9.5 -> flat green; limit = 15 -> flat pink (328°).
    let k_torus = -1.0 / 9.5;
    let green = hsv_to_rgba(CURVATURE_ZERO_HUE_DEG, 0.92, 0.99);
    let pink = hsv_to_rgba(CURVATURE_MAX_HUE_DEG, 0.92, 0.99);
    let red = hsv_to_rgba(0.0, 0.92, 0.99);

    let pass_min = eval_curvature_color_rgba(
        k_torus,
        false,
        &CurvatureColorConfig {
            min_radius_limit: Some(5.0),
            ..CurvatureColorConfig::default()
        },
    );
    let fail_min = eval_curvature_color_rgba(
        k_torus,
        false,
        &CurvatureColorConfig {
            min_radius_limit: Some(15.0),
            ..CurvatureColorConfig::default()
        },
    );
    let fail_max = eval_curvature_color_rgba(
        k_torus,
        false,
        &CurvatureColorConfig {
            max_radius_limit: Some(5.0),
            ..CurvatureColorConfig::default()
        },
    );
    assert_eq!(pass_min, green);
    assert_eq!(fail_min, pink);
    assert_eq!(fail_max, red);
}

#[test]
fn screen_space_zebra_horz_vert_color_schemes_and_thickness() {
    let view = [0.0, 0.0, 1.0];
    let up = [0.0, 1.0, 0.0];
    let horz = ZebraShaderConfig::default();
    let vert = ZebraShaderConfig {
        direction: ZebraDirection::Vertical,
        color_scheme: ZebraColorScheme::RedBlack,
        ..horz
    };

    // Normal tilted along +Y: Horz sees s = 0.0625 (1 half-stripe = 1/16), Vert sees s = 0.
    let n_y = [0.0, 0.0625, (1.0_f64 - 0.0625 * 0.0625).sqrt()];
    let s_horz = eval_zebra_screen_coord(n_y, view, up, &horz).expect("horz");
    let s_vert = eval_zebra_screen_coord(n_y, view, up, &vert).expect("vert");
    assert!((s_horz - 0.0625).abs() < 1e-9);
    assert!(s_vert.abs() < 1e-9);

    // At s = 0.03 (phase = 0.24 < 0.5) -> black; at s = 0.09 (phase = 0.72 >= 0.5) -> white/red.
    let n_dark = [0.0, 0.03, (1.0_f64 - 0.03 * 0.03).sqrt()];
    let n_light = [0.0, 0.09, (1.0_f64 - 0.09 * 0.09).sqrt()];
    assert_eq!(
        eval_zebra_screen_rgba(n_dark, view, up, &horz).unwrap(),
        zebra_band_rgba(true, ZebraColorScheme::BlackWhite)
    );
    assert_eq!(
        eval_zebra_screen_rgba(n_light, view, up, &horz).unwrap(),
        zebra_band_rgba(false, ZebraColorScheme::BlackWhite)
    );

    let n_light_x = [0.09, 0.0, (1.0_f64 - 0.09 * 0.09).sqrt()];
    assert_eq!(
        eval_zebra_screen_rgba(n_light_x, view, up, &vert).unwrap(),
        zebra_band_rgba(false, ZebraColorScheme::RedBlack)
    );

    // Thin duty cycle (thickness = 0.1) turns s = 0.03 (phase = 0.24) into light band.
    let thin = ZebraShaderConfig {
        thickness: 0.1,
        ..horz
    };
    assert_eq!(
        eval_zebra_screen_rgba(n_dark, view, up, &thin).unwrap(),
        zebra_band_rgba(false, ZebraColorScheme::BlackWhite)
    );
}

#[test]
fn isophotes_are_evenly_spaced_in_n_dot_l_and_respect_camera_view_vector() {
    // VISUAL-ANALYSIS-MATH.md §2.1: Count 8 levels at ±0.125, ±0.375, ±0.625, ±0.875.
    let cfg = IsophoteConfig {
        light_direction: [0.0, 0.0, 1.0],
        use_camera_view_vector: false,
        count: 8,
        thickness: 0.3,
        sharpness: 0.0,
        ..IsophoteConfig::default()
    };
    let view = [1.0, 0.0, 0.0];
    for &level in &[-0.875, -0.625, -0.375, -0.125, 0.125, 0.375, 0.625, 0.875] {
        let normal = [(1.0_f64 - level * level).sqrt(), 0.0, level];
        let val = eval_isophote_intensity(normal, view, &cfg).expect("level");
        assert!(
            val < 1e-6,
            "expected dark stripe at n·l = {level}, got {val}"
        );
    }
    // Midpoints between stripes (0.0, 0.25, 0.5, 0.75, 1.0) are base colour (1.0).
    for &mid in &[0.0_f64, 0.25, 0.5, 0.75, 1.0] {
        let normal = [(1.0_f64 - mid * mid).sqrt(), 0.0, mid];
        let val = eval_isophote_intensity(normal, view, &cfg).expect("mid");
        assert!(
            (val - 1.0).abs() < 1e-6,
            "expected base at n·l = {mid}, got {val}"
        );
    }

    // With use_camera_view_vector = true, light follows view_dir ([1, 0, 0]).
    let cam_cfg = IsophoteConfig {
        use_camera_view_vector: true,
        ..cfg
    };
    let n_cam_stripe = [0.875, 0.0, (1.0_f64 - 0.875 * 0.875).sqrt()];
    assert!(eval_isophote_intensity(n_cam_stripe, view, &cam_cfg).unwrap() < 1e-6);
}

#[test]
fn draft_angle_defaults_orientation_light_tunnel_and_clay_ao() {
    // Draft Angle defaults: +1° / -1° with Alias colours.
    let draft = DraftAngleConfig::default();
    assert!((draft.positive_threshold_deg - 1.0).abs() < 1e-9);
    assert!((draft.negative_threshold_deg + 1.0).abs() < 1e-9);
    let pos_rgba = eval_draft_angle_rgba([0.0, 0.0, 1.0], &draft).unwrap();
    let zero_rgba = eval_draft_angle_rgba([1.0, 0.0, 0.0], &draft).unwrap();
    let neg_rgba = eval_draft_angle_rgba([0.0, 0.0, -1.0], &draft).unwrap();
    assert_eq!(pos_rgba, DraftClassification::Positive.alias_rgba());
    assert_eq!(zero_rgba, DraftClassification::ZeroBand.alias_rgba());
    assert_eq!(neg_rgba, DraftClassification::Undercut.alias_rgba());

    // Orientation: front blue vs back red.
    let orient = OrientationConfig::default();
    assert_eq!(
        eval_orientation_rgba([0.0, 0.0, 1.0], [0.0, 0.0, 1.0], &orient).unwrap(),
        orient.front_color
    );
    assert_eq!(
        eval_orientation_rgba([0.0, 0.0, -1.0], [0.0, 0.0, 1.0], &orient).unwrap(),
        orient.back_color
    );

    // Light Tunnel produces bright strips and dark troughs across a normal sweep.
    let tunnel = LightTunnelConfig::default();
    let mut saw_bright = false;
    let mut saw_dark = false;
    for i in 0..72 {
        let theta = (f64::from(i) / 72.0) * std::f64::consts::FRAC_PI_2;
        let normal = [0.0, theta.sin(), theta.cos()];
        let val = eval_light_tunnel_intensity(normal, [0.0, 0.0, 1.0], &tunnel).unwrap();
        saw_bright |= val > 0.8;
        saw_dark |= val < 0.2;
    }
    assert!(
        saw_bright && saw_dark,
        "Light Tunnel must alternate bright strips and dark gaps"
    );

    // ClayAO: warm copper-brown, brighter facing viewer than at silhouette, darker when occluded.
    let clay = ClayAoConfig::default();
    let front = eval_clay_ao_rgba([0.0, 0.0, 1.0], [0.0, 0.0, 1.0], Some(1.0), &clay).unwrap();
    let rim = eval_clay_ao_rgba([1.0, 0.0, 0.0], [0.0, 0.0, 1.0], Some(1.0), &clay).unwrap();
    let occluded = eval_clay_ao_rgba([0.0, 0.0, 1.0], [0.0, 0.0, 1.0], Some(0.0), &clay).unwrap();
    assert!(
        front[0] > front[1] && front[1] > front[2],
        "warm copper-brown clay"
    );
    assert!(
        front[0] > rim[0],
        "headlight Lambert falls off toward silhouette"
    );
    assert!(
        front[0] > occluded[0],
        "ambient occlusion darkens recessed areas"
    );
}
