// SPDX-License-Identifier: GPL-2.0-only
//! Unit tests for the calibrated diagnostic shader facade. Expected values are derived by hand
//! from the closed forms in `VISUAL-ANALYSIS-MATH.md`, not from the implementation.

use super::DiagnosticShader as Ds;
use super::types::{
    ClayAoConfig, CurvatureColorConfig, DiagnosticShaderMode, DraftAngleConfig,
    DraftClassification, IsophoteConfig, LightTunnelConfig, OrientationConfig, ZebraColorScheme,
    ZebraDirection, ZebraShaderConfig,
};
use std::f64::consts::{FRAC_PI_2, PI};

const VIEW: [f64; 3] = [0.0, 0.0, 1.0];
const UP: [f64; 3] = [0.0, 1.0, 0.0];
const TIGHT: f64 = 1e-9; // tol:test-closed-form

fn assert_close(actual: f64, expected: f64) {
    assert!(
        (actual - expected).abs() <= TIGHT,
        "expected {expected}, got {actual}"
    );
}

fn assert_rgba_close(actual: [f32; 4], expected: [f32; 4]) {
    for (a, e) in actual.iter().zip(expected) {
        assert!(
            (a - e).abs() <= 1e-5,
            "expected {expected:?}, got {actual:?}"
        );
    }
}

fn unit_from_z(z: f64) -> [f64; 3] {
    [(1.0 - z * z).sqrt(), 0.0, z]
}

#[test]
fn zebra_screen_coord_projects_on_the_rotated_screen_axis() {
    let horizontal = ZebraShaderConfig::default();
    let vertical = ZebraShaderConfig {
        direction: ZebraDirection::Vertical,
        ..horizontal
    };
    let rotated = ZebraShaderConfig {
        rotation_rad: FRAC_PI_2,
        ..horizontal
    };
    let coord = |cfg: &ZebraShaderConfig| Ds::eval_zebra_screen_coord(UP, VIEW, UP, cfg).unwrap();
    assert_close(coord(&horizontal), 1.0);
    assert_close(coord(&vertical), 0.0);
    assert_close(coord(&rotated), 0.0);
    assert!(Ds::eval_zebra_screen_coord([0.0; 3], VIEW, UP, &horizontal).is_none());
}

#[test]
fn zebra_intensity_and_colour_follow_the_band_phase() {
    let cfg = ZebraShaderConfig::default();
    // s = 0 is phase 0 (dark); s = 0.75 / 8 is phase 0.75 (light) at 8 cycles per repeat.
    let light_normal = [0.0, 0.75 / Ds::ZEBRA_CYCLES_PER_REPEAT, 0.0];
    let light_normal = [
        light_normal[0],
        light_normal[1],
        (1.0 - light_normal[1].powi(2)).sqrt(),
    ];
    assert_eq!(Ds::eval_zebra_intensity(VIEW, VIEW, &cfg), Some(0.0));
    assert_eq!(
        Ds::eval_zebra_intensity(light_normal, VIEW, &cfg),
        Some(1.0)
    );
    let red = ZebraShaderConfig {
        color_scheme: ZebraColorScheme::RedBlack,
        ..cfg
    };
    let rgba = Ds::eval_zebra_screen_rgba(light_normal, VIEW, UP, &red).unwrap();
    assert_eq!(rgba, Ds::zebra_band_rgba(false, ZebraColorScheme::RedBlack));
    assert_close(
        Ds::ZEBRA_CYCLES_PER_REPEAT,
        Ds::ZEBRA_HALF_STRIPES_PER_REPEAT / 2.0,
    );
}

#[test]
fn light_tunnel_is_dark_between_strips_and_full_on_a_strip_centre() {
    let cfg = LightTunnelConfig::default();
    // Reflection along +Z sits at psi = 0, half a strip spacing from the nearest strip centre.
    assert_close(
        Ds::eval_light_tunnel_intensity(VIEW, VIEW, &cfg).unwrap(),
        0.0,
    );
    let dim = Ds::eval_light_tunnel_rgba(VIEW, VIEW, &cfg).unwrap();
    assert_rgba_close(dim, [0.05, 0.05, 0.05, 1.0]);
    // Tunnel basis for axis +X is u = +Z, w = -Y; aim the reflection at psi = pi / 10.
    let psi = PI / cfg.band_count as f64;
    let refl = [0.0, -psi.sin(), psi.cos()];
    let bisector = [0.0, refl[1], refl[2] + 1.0];
    let full = Ds::eval_light_tunnel_intensity(bisector, VIEW, &cfg).unwrap();
    assert_close(full, 1.0);
    assert!(Ds::eval_light_tunnel_intensity([0.0; 3], VIEW, &cfg).is_none());
}

#[test]
fn isophote_weight_is_base_off_band_and_stripe_on_band_centre() {
    let cfg = IsophoteConfig::default();
    // n.l = 1 lands on a band boundary: full base colour.
    assert_close(Ds::eval_isophote_intensity(VIEW, VIEW, &cfg).unwrap(), 1.0);
    assert_eq!(
        Ds::eval_isophote_rgba(VIEW, VIEW, &cfg),
        Some(cfg.base_color)
    );
    // n.l = 0.125 is the centre of band 4 for 8 bands over [-1, 1]: full stripe colour.
    let centre = unit_from_z(0.125);
    assert!(Ds::eval_isophote_intensity(centre, VIEW, &cfg).unwrap() < 1e-6);
    let stripe = Ds::eval_isophote_rgba(centre, VIEW, &cfg).unwrap();
    assert_rgba_close(stripe, cfg.stripe_color);
    let camera_lit = IsophoteConfig {
        light_direction: [1.0, 0.0, 0.0],
        use_camera_view_vector: true,
        ..cfg
    };
    assert!(Ds::eval_isophote_intensity(centre, VIEW, &camera_lit).unwrap() < 1e-6);
}

#[test]
fn draft_angle_classifies_all_five_regions() {
    let base = DraftAngleConfig::default();
    let tilt = |deg: f64| unit_from_z(deg.to_radians().sin());
    let class = |n: [f64; 3], cfg: &DraftAngleConfig| Ds::eval_draft_angle(n, cfg).unwrap();
    let up = class(VIEW, &base);
    assert_close(up.angle_deg, 90.0);
    assert_eq!(up.classification, DraftClassification::Positive);
    assert_eq!(
        class([0.0, 0.0, -1.0], &base).classification,
        DraftClassification::Undercut
    );
    assert_eq!(
        class([1.0, 0.0, 0.0], &base).classification,
        DraftClassification::ZeroBand
    );
    let pos_marginal = DraftAngleConfig {
        positive_tolerance_deg: 2.0,
        ..base
    };
    let got = class(tilt(0.5), &pos_marginal).classification;
    assert_eq!(got, DraftClassification::PositiveMarginal);
    let neg_marginal = DraftAngleConfig {
        negative_tolerance_deg: 2.0,
        ..base
    };
    let got = class(tilt(-0.5), &neg_marginal).classification;
    assert_eq!(got, DraftClassification::NegativeMarginal);
    let rgba = Ds::eval_draft_angle_rgba(VIEW, &base);
    assert_eq!(rgba, Some(DraftClassification::Positive.alias_rgba()));
}

#[test]
fn orientation_and_clay_shading_follow_normal_and_view() {
    let orient = OrientationConfig::default();
    assert_eq!(
        Ds::eval_orientation_rgba(VIEW, VIEW, &orient),
        Some(orient.front_color)
    );
    let back = Ds::eval_orientation_rgba([0.0, 0.0, -1.0], VIEW, &orient);
    assert_eq!(back, Some(orient.back_color));
    let clay = ClayAoConfig::default();
    assert_eq!(
        Ds::eval_clay_ao_rgba(VIEW, VIEW, None, &clay),
        Some(clay.base_color)
    );
    // n.v = 0 gives lit = ambient 0.25; proxy AO 0.5 gives occ = 1 - 0.3 * 0.5 = 0.85.
    let side = Ds::eval_clay_ao_rgba([1.0, 0.0, 0.0], VIEW, None, &clay).unwrap();
    let f = 0.25 * 0.85;
    let c = clay.base_color;
    assert_rgba_close(side, [c[0] * f, c[1] * f, c[2] * f, c[3]]);
    assert!(Ds::eval_clay_ao_rgba([0.0; 3], VIEW, Some(1.0), &clay).is_none());
}

#[test]
fn curvature_hues_match_the_calibrated_transfer_functions() {
    let e1 = 1.0 - (-1.0_f64).exp();
    let t1 = 1.0_f64.tanh();
    assert_close(Ds::curvature_hue_deg(0.0, 1.0), Ds::CURVATURE_ZERO_HUE_DEG);
    assert_close(Ds::curvature_hue_deg(0.011, 1.0), 150.0 + 178.0 * e1);
    assert_close(Ds::curvature_hue_deg(-1.0 / 225.0, 1.0), 150.0 * e1);
    assert_close(
        Ds::gaussian_curvature_hue_deg(3.5e-4, 1.0),
        150.0 + 178.0 * t1,
    );
    assert_close(
        Ds::gaussian_curvature_hue_deg(-3.5e-4, 1.0),
        150.0 * (1.0 - t1),
    );
    let width = Ds::CURVATURE_MAX_HUE_DEG / Ds::CURVATURE_BAND_COUNT as f64;
    assert_close(Ds::quantize_curvature_hue_deg(150.0), 5.5 * width);
    assert_close(Ds::quantize_curvature_hue_deg(400.0), 11.5 * width);
}

#[test]
fn curvature_colour_honours_radius_limits_and_bands() {
    let hsv = |hue: f64| Ds::hsv_to_rgba(hue, 0.92, 0.99);
    let min_limited = CurvatureColorConfig {
        min_radius_limit: Some(10.0),
        ..CurvatureColorConfig::default()
    };
    let tight = Ds::eval_curvature_color_rgba(1.0, false, &min_limited);
    assert_eq!(tight, hsv(Ds::CURVATURE_MAX_HUE_DEG));
    let max_limited = CurvatureColorConfig {
        max_radius_limit: Some(10.0),
        ..CurvatureColorConfig::default()
    };
    assert_eq!(
        Ds::eval_curvature_color_rgba(0.01, false, &max_limited),
        hsv(0.0)
    );
    let banded = CurvatureColorConfig {
        use_bands: true,
        ..CurvatureColorConfig::default()
    };
    let expected = hsv(Ds::quantize_curvature_hue_deg(150.0));
    assert_eq!(Ds::eval_curvature_color_rgba(0.0, true, &banded), expected);
}

#[test]
fn a_curvature_range_has_the_first_and_the_last_colour_at_its_ends() {
    let ranged = CurvatureColorConfig {
        value_range: Some([-2.0, 6.0]),
        ..CurvatureColorConfig::default()
    };
    for is_gaussian in [true, false] {
        let colour = |k| Ds::eval_curvature_color_rgba(k, is_gaussian, &ranged);
        assert_eq!(colour(-2.0), [0.0, 0.0, 1.0, 1.0]);
        assert_eq!(colour(2.0), [0.0, 1.0, 0.0, 1.0]);
        assert_eq!(colour(6.0), [1.0, 0.0, 0.0, 1.0]);
        assert_eq!(colour(60.0), colour(6.0), "a value outside the range");
    }
}

/// The colours that the picture had before the range, and a stored configuration without it.
#[test]
fn a_curvature_colour_without_a_range_is_the_same_as_before() {
    let text = r#"{"colorScale":1.0,"useBands":false,"minRadiusLimit":null,"maxRadiusLimit":null}"#;
    let stored: CurvatureColorConfig = serde_json::from_str(text).unwrap();
    assert_eq!(stored, CurvatureColorConfig::default());
    assert_eq!(serde_json::to_string(&stored).unwrap(), text);
    let hsv = |hue: f64| Ds::hsv_to_rgba(hue, 0.92, 0.99);
    for k in [-1e-3, 0.0, 3.5e-4] {
        let (gaussian, other) = (
            Ds::gaussian_curvature_hue_deg(k, 1.0),
            Ds::curvature_hue_deg(k, 1.0),
        );
        assert_eq!(
            Ds::eval_curvature_color_rgba(k, true, &stored),
            hsv(gaussian)
        );
        assert_eq!(Ds::eval_curvature_color_rgba(k, false, &stored), hsv(other));
    }
}

#[test]
fn hsv_and_false_colour_hit_every_sector() {
    let primaries = [
        (0.0, [1.0, 0.0, 0.0, 1.0]),
        (60.0, [1.0, 1.0, 0.0, 1.0]),
        (120.0, [0.0, 1.0, 0.0, 1.0]),
        (180.0, [0.0, 1.0, 1.0, 1.0]),
        (240.0, [0.0, 0.0, 1.0, 1.0]),
        (300.0, [1.0, 0.0, 1.0, 1.0]),
    ];
    for (hue, rgba) in primaries {
        assert_rgba_close(Ds::hsv_to_rgba(hue, 1.0, 1.0), rgba);
    }
    let ramp = [
        (-1.0, [0.0, 0.0, 1.0, 1.0]),
        (-0.5, [0.0, 1.0, 1.0, 1.0]),
        (0.5, [1.0, 1.0, 0.0, 1.0]),
        (1.0, [1.0, 0.0, 0.0, 1.0]),
    ];
    for (value, rgba) in ramp {
        assert_rgba_close(Ds::curvature_false_color_rgba(value, -1.0, 1.0), rgba);
    }
    let degenerate = Ds::curvature_false_color_rgba(3.0, 1.0, 1.0);
    assert_rgba_close(degenerate, [0.0, 1.0, 0.0, 1.0]);
}

#[test]
fn shader_mode_names_parse_case_insensitively_and_reject_unknowns() {
    let parse = DiagnosticShaderMode::from_name;
    assert_eq!(parse(" ZEBRA "), Some(DiagnosticShaderMode::Zebra));
    assert_eq!(parse("princmax"), Some(DiagnosticShaderMode::MaxCurvature));
    assert_eq!(parse("clay"), Some(DiagnosticShaderMode::ClayAo));
    assert_eq!(parse("plasma"), None);
}
