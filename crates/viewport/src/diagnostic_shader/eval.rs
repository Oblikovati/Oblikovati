// SPDX-License-Identifier: GPL-2.0-only
//! Pure local RGBA diagnostic shader math for `ViewportDiagnosticShader` (zero `oblikovati-model`
//! imports; #4255 / #4304).

use super::types::{
    ClayAoConfig, CurvatureColorConfig, DraftAngleConfig, DraftClassification, IsophoteConfig,
    LightTunnelConfig, OrientationConfig, ZebraDirection, ZebraShaderConfig,
};
use std::f64::consts::TAU;

pub(super) const GEOM_EPS: f64 = 1e-12;
const SINGULARITY_TOL: f64 = 1e-12;
const MACHINE_GUARD_TOL: f64 = 1e-15;
const CURVATURE_ZERO_HUE_DEG: f64 = 150.0;
const CURVATURE_MAX_HUE_DEG: f64 = 328.0;
const CURVATURE_POS_SPAN_DEG: f64 = CURVATURE_MAX_HUE_DEG - CURVATURE_ZERO_HUE_DEG;
const CURVATURE_NEG_RHO0: f64 = 225.0;
const CURVATURE_POS_TAU: f64 = 0.011;
const GAUSSIAN_TRANSFER_SCALE: f64 = 3.5e-4;
const CURVATURE_BAND_COUNT: f64 = 12.0;
const CURVATURE_SATURATION: f64 = 0.92;
const CURVATURE_VALUE: f64 = 0.99;

pub(super) fn dot(a: [f64; 3], b: [f64; 3]) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

pub(super) fn sub(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}

pub(super) fn add(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2]]
}

pub(super) fn scale(v: [f64; 3], s: f64) -> [f64; 3] {
    [v[0] * s, v[1] * s, v[2] * s]
}

pub(super) fn cross(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}

pub(super) fn normalize(v: [f64; 3], eps: f64) -> Option<[f64; 3]> {
    let len = dot(v, v).sqrt();
    if !len.is_finite() || len <= eps {
        return None;
    }
    Some([v[0] / len, v[1] / len, v[2] / len])
}

pub(super) fn eval_zebra_screen_coord(
    normal: [f64; 3],
    view_dir: [f64; 3],
    view_up: [f64; 3],
    config: &ZebraShaderConfig,
) -> Option<f64> {
    let n_hat = normalize(normal, GEOM_EPS)?;
    let v_hat = normalize(view_dir, GEOM_EPS)?;
    let (right_eye, up_eye) = camera_screen_basis(v_hat, view_up);
    let (primary, secondary) = match config.direction {
        ZebraDirection::Horizontal => (up_eye, right_eye),
        ZebraDirection::Vertical => (right_eye, up_eye),
    };
    let (sin_r, cos_r) = config.rotation_rad.sin_cos();
    let axis = add(scale(primary, cos_r), scale(secondary, sin_r));
    Some(dot(n_hat, axis).clamp(-1.0, 1.0))
}

pub(super) fn eval_light_tunnel_rgba(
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

fn eval_light_tunnel_intensity(
    normal: [f64; 3],
    view_dir: [f64; 3],
    config: &LightTunnelConfig,
) -> Option<f64> {
    let n_hat = normalize(normal, GEOM_EPS)?;
    let v_hat = normalize(view_dir, GEOM_EPS)?;
    let axis = normalize(config.tunnel_axis, GEOM_EPS)?;
    let refl = normalize(sub(scale(n_hat, 2.0 * dot(n_hat, v_hat)), v_hat), GEOM_EPS)?;
    let (u_hat, w_hat) = tunnel_plane_basis(axis);
    let psi = dot(refl, w_hat).atan2(dot(refl, u_hat)).rem_euclid(TAU);
    let delta = TAU / (config.band_count.max(1) as f64);
    let dist = ((psi / delta).rem_euclid(1.0) - 0.5).abs();
    let strip = smooth_band_weight(dist, config.band_width, config.band_fringe);
    Some((strip * config.intensity).clamp(0.0, 1.0))
}

fn smooth_band_weight(dist: f64, band_width: f64, band_fringe: f64) -> f64 {
    let half_w = 0.5 * band_width.clamp(0.0, 1.0);
    let fringe = band_fringe.clamp(0.0, 0.5);
    if dist <= half_w {
        return 1.0;
    }
    if fringe > GEOM_EPS && dist < half_w + fringe {
        let t = (dist - half_w) / fringe;
        return 1.0 - t * t * (3.0 - 2.0 * t);
    }
    0.0
}

pub(super) fn eval_isophote_rgba(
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

fn eval_isophote_intensity(
    normal: [f64; 3],
    view_dir: [f64; 3],
    config: &IsophoteConfig,
) -> Option<f64> {
    let n_hat = normalize(normal, GEOM_EPS)?;
    let raw_l = if config.use_camera_view_vector {
        view_dir
    } else {
        config.light_direction
    };
    let l_hat = normalize(raw_l, GEOM_EPS)?;
    let t = dot(n_hat, l_hat).clamp(-1.0, 1.0);
    let spacing = 2.0 / (config.count.max(1) as f64);
    let dist = (((t + 1.0) / spacing).rem_euclid(1.0) - 0.5).abs();
    let half_w = 0.5 * config.thickness.clamp(0.0, 1.0);
    let stripe_w = if half_w <= GEOM_EPS || dist >= half_w {
        0.0
    } else {
        (1.0 - config.sharpness.clamp(0.0, 1.0) * (dist / half_w)).clamp(0.0, 1.0)
    };
    Some((1.0 - stripe_w).clamp(0.0, 1.0))
}

pub(super) fn eval_draft_angle_rgba(
    normal: [f64; 3],
    config: &DraftAngleConfig,
) -> Option<[f32; 4]> {
    let n_hat = normalize(normal, GEOM_EPS)?;
    let pull_hat = normalize(config.pull_direction, GEOM_EPS)?;
    let angle_deg = dot(n_hat, pull_hat).clamp(-1.0, 1.0).asin().to_degrees();
    Some(classify_draft_angle(angle_deg, config).alias_rgba())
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

pub(super) fn eval_orientation_rgba(
    normal: [f64; 3],
    view_dir: [f64; 3],
    config: &OrientationConfig,
) -> Option<[f32; 4]> {
    let n_hat = normalize(normal, GEOM_EPS)?;
    let v_hat = normalize(view_dir, GEOM_EPS)?;
    Some(if dot(n_hat, v_hat) >= 0.0 {
        config.front_color
    } else {
        config.back_color
    })
}

pub(super) fn eval_clay_ao_rgba(
    normal: [f64; 3],
    view_dir: [f64; 3],
    config: &ClayAoConfig,
) -> Option<[f32; 4]> {
    let n_hat = normalize(normal, GEOM_EPS)?;
    let v_hat = normalize(view_dir, GEOM_EPS)?;
    let ndotv = dot(n_hat, v_hat).abs().clamp(0.0, 1.0);
    let ambient = config.ambient.clamp(0.0, 1.0);
    let lit = ambient + (1.0 - ambient) * ndotv;
    let ao = (0.5 + 0.5 * n_hat[2].clamp(-1.0, 1.0)).clamp(0.0, 1.0);
    let occ = (1.0 - config.concentration.clamp(0.0, 1.0) * (1.0 - ao))
        .clamp(0.0, 1.0)
        .powf(config.contrast.max(0.01));
    let f = (lit * occ).clamp(0.0, 1.0) as f32;
    Some([
        (config.base_color[0] * f).clamp(0.0, 1.0),
        (config.base_color[1] * f).clamp(0.0, 1.0),
        (config.base_color[2] * f).clamp(0.0, 1.0),
        config.base_color[3],
    ])
}

pub(super) fn eval_curvature_color_rgba(
    k: f64,
    is_gaussian: bool,
    config: &CurvatureColorConfig,
) -> [f32; 4] {
    if let Some(hue) = radius_limit_hue(k, config) {
        return hsv_to_rgba(hue, CURVATURE_SATURATION, CURVATURE_VALUE);
    }
    let raw_hue = if is_gaussian {
        gaussian_curvature_hue_deg(k, config.color_scale)
    } else {
        curvature_hue_deg(k, config.color_scale)
    };
    let hue = if config.use_bands {
        quantize_curvature_hue_deg(raw_hue)
    } else {
        raw_hue
    };
    hsv_to_rgba(hue, CURVATURE_SATURATION, CURVATURE_VALUE)
}

fn curvature_hue_deg(k: f64, color_scale: f64) -> f64 {
    let c = k * color_scale.max(SINGULARITY_TOL);
    if !c.is_finite() || c.abs() <= SINGULARITY_TOL {
        return CURVATURE_ZERO_HUE_DEG;
    }
    if c < 0.0 {
        let rho = 1.0 / c.abs();
        return (CURVATURE_ZERO_HUE_DEG * (1.0 - (-rho / CURVATURE_NEG_RHO0).exp()))
            .clamp(0.0, CURVATURE_ZERO_HUE_DEG);
    }
    (CURVATURE_ZERO_HUE_DEG + CURVATURE_POS_SPAN_DEG * (1.0 - (-c / CURVATURE_POS_TAU).exp()))
        .clamp(CURVATURE_ZERO_HUE_DEG, CURVATURE_MAX_HUE_DEG)
}

fn gaussian_curvature_hue_deg(k: f64, color_scale: f64) -> f64 {
    let c = k * color_scale.max(SINGULARITY_TOL);
    if !c.is_finite() || c.abs() <= MACHINE_GUARD_TOL {
        return CURVATURE_ZERO_HUE_DEG;
    }
    if c < 0.0 {
        return (CURVATURE_ZERO_HUE_DEG * (1.0 - (c.abs() / GAUSSIAN_TRANSFER_SCALE).tanh()))
            .clamp(0.0, CURVATURE_ZERO_HUE_DEG);
    }
    (CURVATURE_ZERO_HUE_DEG + CURVATURE_POS_SPAN_DEG * (c / GAUSSIAN_TRANSFER_SCALE).tanh())
        .clamp(CURVATURE_ZERO_HUE_DEG, CURVATURE_MAX_HUE_DEG)
}

fn quantize_curvature_hue_deg(hue_deg: f64) -> f64 {
    let h = hue_deg.clamp(0.0, CURVATURE_MAX_HUE_DEG);
    let band = ((h / CURVATURE_MAX_HUE_DEG) * CURVATURE_BAND_COUNT)
        .floor()
        .clamp(0.0, CURVATURE_BAND_COUNT - 1.0);
    (band + 0.5) * (CURVATURE_MAX_HUE_DEG / CURVATURE_BAND_COUNT)
}

fn radius_limit_hue(k: f64, config: &CurvatureColorConfig) -> Option<f64> {
    let radius = if !k.is_finite() || k.abs() <= SINGULARITY_TOL {
        f64::INFINITY
    } else {
        1.0 / k.abs()
    };
    if let Some(limit) = config
        .min_radius_limit
        .filter(|l| l.is_finite() && *l > 0.0)
    {
        return Some(if radius < limit {
            CURVATURE_MAX_HUE_DEG
        } else {
            CURVATURE_ZERO_HUE_DEG
        });
    }
    config
        .max_radius_limit
        .filter(|l| l.is_finite() && *l > 0.0)
        .map(|limit| {
            if radius > limit {
                0.0
            } else {
                CURVATURE_ZERO_HUE_DEG
            }
        })
}

fn hsv_to_rgba(hue_deg: f64, sat: f64, val: f64) -> [f32; 4] {
    let h = hue_deg.rem_euclid(360.0);
    let c = val.clamp(0.0, 1.0) * sat.clamp(0.0, 1.0);
    let x = c * (1.0 - ((h / 60.0) % 2.0 - 1.0).abs());
    let m = val.clamp(0.0, 1.0) - c;
    let (r, g, b) = match (h / 60.0).floor() as i32 {
        0 => (c, x, 0.0),
        1 => (x, c, 0.0),
        2 => (0.0, c, x),
        3 => (0.0, x, c),
        4 => (x, 0.0, c),
        _ => (c, 0.0, x),
    };
    [(r + m) as f32, (g + m) as f32, (b + m) as f32, 1.0]
}

fn camera_screen_basis(v_hat: [f64; 3], view_up: [f64; 3]) -> ([f64; 3], [f64; 3]) {
    let up_hint = normalize(view_up, GEOM_EPS).unwrap_or_else(|| default_camera_up(v_hat));
    let right = normalize(cross(up_hint, v_hat), GEOM_EPS).unwrap_or_else(|| {
        let fb = if v_hat[0].abs() < 0.9 {
            [1.0, 0.0, 0.0]
        } else {
            [0.0, 1.0, 0.0]
        };
        normalize(cross(fb, v_hat), GEOM_EPS).unwrap_or([1.0, 0.0, 0.0])
    });
    let up_eye = normalize(cross(v_hat, right), GEOM_EPS).unwrap_or([0.0, 1.0, 0.0]);
    (right, up_eye)
}

fn default_camera_up(view_dir: [f64; 3]) -> [f64; 3] {
    let v_hat = normalize(view_dir, GEOM_EPS).unwrap_or([0.0, 0.0, 1.0]);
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
    let w_hat = normalize(cross(axis, hint), GEOM_EPS).unwrap_or([0.0, 1.0, 0.0]);
    let u_hat = normalize(cross(w_hat, axis), GEOM_EPS).unwrap_or([0.0, 0.0, 1.0]);
    (u_hat, w_hat)
}
