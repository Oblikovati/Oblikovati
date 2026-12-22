// SPDX-License-Identifier: GPL-2.0-only
//! Pure calibrated RGBA and scalar diagnostic shader evaluators shared by
//! `oblikovati-viewport` and `oblikovati-part` (`VISUAL-ANALYSIS-MATH.md`, #4255 / #4304).

use super::types::{
    ClayAoConfig, DraftAngleConfig, DraftAngleSample, DraftClassification, IsophoteConfig,
    LightTunnelConfig, OrientationConfig, ZEBRA_CYCLES_PER_REPEAT, ZebraDirection,
    ZebraShaderConfig, zebra_band_rgba,
};
use crate::{LENGTH_TOLERANCE_CM, vec3};
use std::f64::consts::TAU;

/// Degenerate normal/vector length guard used by diagnostic shading evaluators.
pub const DIAGNOSTIC_GEOM_EPS: f64 = 1e-12; // tol:parametric
const ZEBRA_REPEAT_FLOOR: f64 = LENGTH_TOLERANCE_CM * 10.0;

/// Compute the screen-space normal stripe coordinate `s in [-1, 1]` for Horz/Vert Zebra.
///
/// Example: `let s = eval_zebra_screen_coord([0.0, 1.0, 0.0], [0.0, 0.0, 1.0], [0.0, 1.0, 0.0], &ZebraShaderConfig::default());`
pub fn eval_zebra_screen_coord(
    normal: [f64; 3],
    view_dir: [f64; 3],
    view_up: [f64; 3],
    config: &ZebraShaderConfig,
) -> Option<f64> {
    let n_hat = vec3::normalize(normal, DIAGNOSTIC_GEOM_EPS)?;
    let v_hat = vec3::normalize(view_dir, DIAGNOSTIC_GEOM_EPS)?;
    let (right_eye, up_eye) = camera_screen_basis(v_hat, view_up);
    let (primary, secondary) = match config.direction {
        ZebraDirection::Horizontal => (up_eye, right_eye),
        ZebraDirection::Vertical => (right_eye, up_eye),
    };
    let (sin_r, cos_r) = config.rotation_rad.sin_cos();
    let axis = vec3::add(vec3::scale(primary, cos_r), vec3::scale(secondary, sin_r));
    Some(vec3::dot(n_hat, axis).clamp(-1.0, 1.0))
}

/// Evaluate screen-space Zebra stripe RGBA colour using `view_up` to orient stripes.
///
/// Example: `let rgba = eval_zebra_screen_rgba([0.0, 0.5, 0.866], [0.0, 0.0, 1.0], [0.0, 1.0, 0.0], &ZebraShaderConfig::default());`
pub fn eval_zebra_screen_rgba(
    normal: [f64; 3],
    view_dir: [f64; 3],
    view_up: [f64; 3],
    config: &ZebraShaderConfig,
) -> Option<[f32; 4]> {
    let s = eval_zebra_screen_coord(normal, view_dir, view_up, config)?;
    Some(zebra_band_rgba(
        is_zebra_dark_band(s, config),
        config.color_scheme,
    ))
}

/// Evaluate Zebra stripe intensity in `[0.0, 1.0]` using a default camera-up basis.
///
/// Example: `let v = eval_zebra_intensity([0.0, 0.0, 1.0], [0.0, 0.0, 1.0], &ZebraShaderConfig::default());`
pub fn eval_zebra_intensity(
    normal: [f64; 3],
    view_dir: [f64; 3],
    config: &ZebraShaderConfig,
) -> Option<f64> {
    let s = eval_zebra_screen_coord(normal, view_dir, default_camera_up(view_dir), config)?;
    Some(if is_zebra_dark_band(s, config) {
        0.0
    } else {
        1.0
    })
}

fn is_zebra_dark_band(s: f64, config: &ZebraShaderConfig) -> bool {
    let repeats = config.repeats.max(ZEBRA_REPEAT_FLOOR);
    let phase = (s * ZEBRA_CYCLES_PER_REPEAT * repeats).rem_euclid(1.0);
    phase < config.thickness.clamp(0.01, 0.99)
}

/// Evaluate Light Tunnel reflection strip intensity in `[0.0, 1.0]`.
///
/// Example: `let v = eval_light_tunnel_intensity([0.0, 0.0, 1.0], [0.0, 0.0, 1.0], &LightTunnelConfig::default());`
pub fn eval_light_tunnel_intensity(
    normal: [f64; 3],
    view_dir: [f64; 3],
    config: &LightTunnelConfig,
) -> Option<f64> {
    let refl = reflected_view_ray(normal, view_dir)?;
    let axis = vec3::normalize(config.tunnel_axis, DIAGNOSTIC_GEOM_EPS)?;
    let (u_hat, w_hat) = tunnel_plane_basis(axis);
    let psi = vec3::dot(refl, w_hat)
        .atan2(vec3::dot(refl, u_hat))
        .rem_euclid(TAU);
    let delta = TAU / (config.band_count.max(1) as f64);
    let dist = ((psi / delta).rem_euclid(1.0) - 0.5).abs();
    let strip = smooth_band_weight(dist, config.band_width, config.band_fringe);
    Some((strip * config.intensity).clamp(0.0, 1.0))
}

fn reflected_view_ray(normal: [f64; 3], view_dir: [f64; 3]) -> Option<[f64; 3]> {
    let n_hat = vec3::normalize(normal, DIAGNOSTIC_GEOM_EPS)?;
    let v_hat = vec3::normalize(view_dir, DIAGNOSTIC_GEOM_EPS)?;
    vec3::normalize(
        vec3::sub(vec3::scale(n_hat, 2.0 * vec3::dot(n_hat, v_hat)), v_hat),
        DIAGNOSTIC_GEOM_EPS,
    )
}

/// Evaluate Light Tunnel RGBA colour for a surface `normal` and `view_dir`.
///
/// Example: `let rgba = eval_light_tunnel_rgba([0.0, 0.0, 1.0], [0.0, 0.0, 1.0], &LightTunnelConfig::default());`
pub fn eval_light_tunnel_rgba(
    normal: [f64; 3],
    view_dir: [f64; 3],
    config: &LightTunnelConfig,
) -> Option<[f32; 4]> {
    let strip = eval_light_tunnel_intensity(normal, view_dir, config)? as f32;
    let scale_f = (0.05_f32 + 0.95_f32 * strip).clamp(0.0, 1.0);
    Some([
        config.color[0] * scale_f,
        config.color[1] * scale_f,
        config.color[2] * scale_f,
        config.color[3],
    ])
}

fn smooth_band_weight(dist: f64, band_width: f64, band_fringe: f64) -> f64 {
    let half_w = 0.5 * band_width.clamp(0.0, 1.0);
    let fringe = band_fringe.clamp(0.0, 0.5);
    if dist <= half_w {
        return 1.0;
    }
    if fringe > DIAGNOSTIC_GEOM_EPS && dist < half_w + fringe {
        let t = (dist - half_w) / fringe;
        return 1.0 - t * t * (3.0 - 2.0 * t);
    }
    0.0
}

/// Evaluate Isophote band weight in `[0.0, 1.0]` (`1.0` = base colour, `0.0` = stripe centre).
///
/// Example: `let v = eval_isophote_intensity([0.0, 0.0, 1.0], [0.0, 0.0, 1.0], &IsophoteConfig::default());`
pub fn eval_isophote_intensity(
    normal: [f64; 3],
    view_dir: [f64; 3],
    config: &IsophoteConfig,
) -> Option<f64> {
    let n_hat = vec3::normalize(normal, DIAGNOSTIC_GEOM_EPS)?;
    let raw_l = if config.use_camera_view_vector {
        view_dir
    } else {
        config.light_direction
    };
    let l_hat = vec3::normalize(raw_l, DIAGNOSTIC_GEOM_EPS)?;
    let t = vec3::dot(n_hat, l_hat).clamp(-1.0, 1.0);
    Some(isophote_base_weight(t, config))
}

fn isophote_base_weight(t: f64, config: &IsophoteConfig) -> f64 {
    let spacing = 2.0 / (config.count.max(1) as f64);
    let dist = (((t + 1.0) / spacing).rem_euclid(1.0) - 0.5).abs();
    let half_w = 0.5 * config.thickness.clamp(0.0, 1.0);
    let stripe_w = if half_w <= DIAGNOSTIC_GEOM_EPS || dist >= half_w {
        0.0
    } else {
        (1.0 - config.sharpness.clamp(0.0, 1.0) * (dist / half_w)).clamp(0.0, 1.0)
    };
    (1.0 - stripe_w).clamp(0.0, 1.0)
}

/// Evaluate Isophote RGBA colour blending `base_color` and `stripe_color`.
///
/// Example: `let rgba = eval_isophote_rgba([0.0, 0.0, 1.0], [0.0, 0.0, 1.0], &IsophoteConfig::default());`
pub fn eval_isophote_rgba(
    normal: [f64; 3],
    view_dir: [f64; 3],
    config: &IsophoteConfig,
) -> Option<[f32; 4]> {
    let base_w = eval_isophote_intensity(normal, view_dir, config)? as f32;
    let stripe_w = 1.0 - base_w;
    Some(std::array::from_fn(|i| {
        (config.base_color[i] * base_w + config.stripe_color[i] * stripe_w).clamp(0.0, 1.0)
    }))
}

/// Evaluate molding/die draft angle (in degrees) and 5-region classification for `normal`.
///
/// Example: `let sample = eval_draft_angle([0.0, 0.0, 1.0], &DraftAngleConfig::default());`
pub fn eval_draft_angle(normal: [f64; 3], config: &DraftAngleConfig) -> Option<DraftAngleSample> {
    let n_hat = vec3::normalize(normal, DIAGNOSTIC_GEOM_EPS)?;
    let pull_hat = vec3::normalize(config.pull_direction, DIAGNOSTIC_GEOM_EPS)?;
    let angle_deg = vec3::dot(n_hat, pull_hat)
        .clamp(-1.0, 1.0)
        .asin()
        .to_degrees();
    Some(DraftAngleSample {
        angle_deg,
        classification: classify_draft_angle(angle_deg, config),
    })
}

/// Evaluate the Alias draft-angle RGBA colour for a surface `normal`.
///
/// Example: `let rgba = eval_draft_angle_rgba([0.0, 0.0, 1.0], &DraftAngleConfig::default());`
pub fn eval_draft_angle_rgba(normal: [f64; 3], config: &DraftAngleConfig) -> Option<[f32; 4]> {
    eval_draft_angle(normal, config).map(|s| s.classification.alias_rgba())
}

fn classify_draft_angle(angle_deg: f64, config: &DraftAngleConfig) -> DraftClassification {
    let pos_tol = config.positive_tolerance_deg.max(0.0);
    let neg_tol = config.negative_tolerance_deg.max(0.0);
    if angle_deg >= config.positive_threshold_deg {
        DraftClassification::Positive
    } else if pos_tol > 0.0 && angle_deg >= config.positive_threshold_deg - pos_tol {
        DraftClassification::PositiveMarginal
    } else if angle_deg <= config.negative_threshold_deg {
        DraftClassification::Undercut
    } else if neg_tol > 0.0 && angle_deg <= config.negative_threshold_deg + neg_tol {
        DraftClassification::NegativeMarginal
    } else {
        DraftClassification::ZeroBand
    }
}

/// Evaluate front/back surface orientation RGBA colour (`n · v >= 0` -> front, `< 0` -> back).
///
/// Example: `let rgba = eval_orientation_rgba([0.0, 0.0, 1.0], [0.0, 0.0, 1.0], &OrientationConfig::default());`
pub fn eval_orientation_rgba(
    normal: [f64; 3],
    view_dir: [f64; 3],
    config: &OrientationConfig,
) -> Option<[f32; 4]> {
    let n_hat = vec3::normalize(normal, DIAGNOSTIC_GEOM_EPS)?;
    let v_hat = vec3::normalize(view_dir, DIAGNOSTIC_GEOM_EPS)?;
    Some(if vec3::dot(n_hat, v_hat) >= 0.0 {
        config.front_color
    } else {
        config.back_color
    })
}

/// Evaluate warm matte Clay w/ AO RGBA colour (`VISUAL-ANALYSIS-MATH.md` §5.1).
///
/// Example: `let rgba = eval_clay_ao_rgba([0.0, 0.0, 1.0], [0.0, 0.0, 1.0], None, &ClayAoConfig::default());`
pub fn eval_clay_ao_rgba(
    normal: [f64; 3],
    view_dir: [f64; 3],
    ao_factor: Option<f64>,
    config: &ClayAoConfig,
) -> Option<[f32; 4]> {
    let n_hat = vec3::normalize(normal, DIAGNOSTIC_GEOM_EPS)?;
    let v_hat = vec3::normalize(view_dir, DIAGNOSTIC_GEOM_EPS)?;
    let factor = clay_ao_shade_factor(n_hat, v_hat, ao_factor, config);
    Some([
        (config.base_color[0] * factor).clamp(0.0, 1.0),
        (config.base_color[1] * factor).clamp(0.0, 1.0),
        (config.base_color[2] * factor).clamp(0.0, 1.0),
        config.base_color[3],
    ])
}

fn clay_ao_shade_factor(
    n_hat: [f64; 3],
    v_hat: [f64; 3],
    ao_factor: Option<f64>,
    config: &ClayAoConfig,
) -> f32 {
    let ndotv = vec3::dot(n_hat, v_hat).abs().clamp(0.0, 1.0);
    let ambient = config.ambient.clamp(0.0, 1.0);
    let lit = ambient + (1.0 - ambient) * ndotv;
    let ao = ao_factor
        .unwrap_or_else(|| 0.5 + 0.5 * n_hat[2].clamp(-1.0, 1.0))
        .clamp(0.0, 1.0);
    let occ = (1.0 - config.concentration.clamp(0.0, 1.0) * (1.0 - ao))
        .clamp(0.0, 1.0)
        .powf(config.contrast.max(0.01));
    (lit * occ).clamp(0.0, 1.0) as f32
}

fn camera_screen_basis(v_hat: [f64; 3], view_up: [f64; 3]) -> ([f64; 3], [f64; 3]) {
    let up_hint =
        vec3::normalize(view_up, DIAGNOSTIC_GEOM_EPS).unwrap_or_else(|| default_camera_up(v_hat));
    let right =
        vec3::normalize(vec3::cross(up_hint, v_hat), DIAGNOSTIC_GEOM_EPS).unwrap_or_else(|| {
            let fb = if v_hat[0].abs() < 0.9 {
                [1.0, 0.0, 0.0]
            } else {
                [0.0, 1.0, 0.0]
            };
            vec3::normalize(vec3::cross(fb, v_hat), DIAGNOSTIC_GEOM_EPS).unwrap_or([1.0, 0.0, 0.0])
        });
    let up_eye =
        vec3::normalize(vec3::cross(v_hat, right), DIAGNOSTIC_GEOM_EPS).unwrap_or([0.0, 1.0, 0.0]);
    (right, up_eye)
}

fn default_camera_up(view_dir: [f64; 3]) -> [f64; 3] {
    let v_hat = vec3::normalize(view_dir, DIAGNOSTIC_GEOM_EPS).unwrap_or([0.0, 0.0, 1.0]);
    if v_hat[1].abs() < 0.95 {
        [0.0, 1.0, 0.0]
    } else {
        [0.0, 0.0, 1.0]
    }
}

fn tunnel_plane_basis(axis: [f64; 3]) -> ([f64; 3], [f64; 3]) {
    let hint = if axis[2].abs() < 0.9 {
        [0.0, 0.0, 1.0]
    } else {
        [0.0, 1.0, 0.0]
    };
    let w_hat =
        vec3::normalize(vec3::cross(axis, hint), DIAGNOSTIC_GEOM_EPS).unwrap_or([0.0, 1.0, 0.0]);
    let u_hat =
        vec3::normalize(vec3::cross(w_hat, axis), DIAGNOSTIC_GEOM_EPS).unwrap_or([0.0, 0.0, 1.0]);
    (u_hat, w_hat)
}
