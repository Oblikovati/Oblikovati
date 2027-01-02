// SPDX-License-Identifier: GPL-2.0-only
//! Calibrated Class-A curvature colour maps and HSV ramp helpers
//! (`VISUAL-ANALYSIS-MATH.md` §§1.3–1.3.4, #4255 / #4304).

use super::types::CurvatureColorConfig;

const SINGULARITY_TOL: f64 = 1e-12; // tol:parametric
const MACHINE_GUARD_TOL: f64 = 1e-15; // tol:machine-guard

/// Hue in degrees for zero (flat / developable) curvature (green).
pub const CURVATURE_ZERO_HUE_DEG: f64 = 150.0;
/// Hue in degrees for strongly positive curvature (pink/magenta, not 360°).
pub const CURVATURE_MAX_HUE_DEG: f64 = 328.0;
const CURVATURE_POS_SPAN_DEG: f64 = CURVATURE_MAX_HUE_DEG - CURVATURE_ZERO_HUE_DEG;
const CURVATURE_NEG_RHO0: f64 = 225.0;
const CURVATURE_POS_TAU: f64 = 0.011;
const GAUSSIAN_TRANSFER_SCALE: f64 = 3.5e-4; // tol:visual-calibration
/// Number of discrete colour bands when `use_bands` is enabled.
pub const CURVATURE_BAND_COUNT: usize = 12;
const CURVATURE_SATURATION: f64 = 0.92;
const CURVATURE_VALUE: f64 = 0.99;

/// Evaluate calibrated Alias curvature hue in `[0.0, 328.0]` for principal/mean curvature `k`.
///
/// Example: `assert!((curvature_hue_deg(0.0, 1.0) - 150.0).abs() < 1e-9);`
pub fn curvature_hue_deg(k: f64, color_scale: f64) -> f64 {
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

/// Evaluate calibrated steeper Gaussian curvature transfer function in degrees `[0.0, 328.0]`.
///
/// Example: `assert!((gaussian_curvature_hue_deg(0.0, 1.0) - 150.0).abs() < 1e-9);`
pub fn gaussian_curvature_hue_deg(k: f64, color_scale: f64) -> f64 {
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

/// Quantise a continuous curvature hue in `[0.0, 328.0]` into 12 flat band-centre hues.
///
/// Example: `assert!((0.0..=328.0).contains(&quantize_curvature_hue_deg(150.0)));`
pub fn quantize_curvature_hue_deg(hue_deg: f64) -> f64 {
    let h = hue_deg.clamp(0.0, CURVATURE_MAX_HUE_DEG);
    let bands = CURVATURE_BAND_COUNT as f64;
    let band = ((h / CURVATURE_MAX_HUE_DEG) * bands)
        .floor()
        .clamp(0.0, bands - 1.0);
    (band + 0.5) * (CURVATURE_MAX_HUE_DEG / bands)
}

/// Evaluate calibrated linear RGBA colour for a curvature value `k`.
///
/// Example: `assert_eq!(eval_curvature_color_rgba(0.0, true, &CurvatureColorConfig::default())[3], 1.0);`
pub fn eval_curvature_color_rgba(
    k: f64,
    is_gaussian: bool,
    config: &CurvatureColorConfig,
) -> [f32; 4] {
    if let Some([least, greatest]) = config.value_range {
        return curvature_false_color_rgba(k, least, greatest);
    }
    if let Some(hue) = radius_limit_hue(k, config) {
        return hsv_to_rgba(hue, CURVATURE_SATURATION, CURVATURE_VALUE);
    }
    let hue = scaled_hue(k, is_gaussian, config);
    hsv_to_rgba(hue, CURVATURE_SATURATION, CURVATURE_VALUE)
}

fn scaled_hue(k: f64, is_gaussian: bool, config: &CurvatureColorConfig) -> f64 {
    let raw_hue = if is_gaussian {
        gaussian_curvature_hue_deg(k, config.color_scale)
    } else {
        curvature_hue_deg(k, config.color_scale)
    };
    if config.use_bands {
        return quantize_curvature_hue_deg(raw_hue);
    }
    raw_hue
}

fn radius_limit_hue(k: f64, config: &CurvatureColorConfig) -> Option<f64> {
    let radius = curvature_radius(k);
    if let Some(limit) = positive_limit(config.min_radius_limit) {
        return Some(if radius < limit {
            CURVATURE_MAX_HUE_DEG
        } else {
            CURVATURE_ZERO_HUE_DEG
        });
    }
    positive_limit(config.max_radius_limit).map(|limit| {
        if radius > limit {
            0.0
        } else {
            CURVATURE_ZERO_HUE_DEG
        }
    })
}

fn curvature_radius(k: f64) -> f64 {
    if !k.is_finite() || k.abs() <= SINGULARITY_TOL {
        f64::INFINITY
    } else {
        1.0 / k.abs()
    }
}

fn positive_limit(raw: Option<f64>) -> Option<f64> {
    raw.filter(|l| l.is_finite() && *l > 0.0)
}

/// Convert HSV (`hue_deg` in `[0, 360)`, `sat` and `val` in `[0, 1]`) to RGBA with alpha `1.0`.
///
/// Example: `assert_eq!(hsv_to_rgba(150.0, 0.92, 0.99)[3], 1.0);`
pub fn hsv_to_rgba(hue_deg: f64, sat: f64, val: f64) -> [f32; 4] {
    let h = hue_deg.rem_euclid(360.0);
    let c = val.clamp(0.0, 1.0) * sat.clamp(0.0, 1.0);
    let x = c * (1.0 - ((h / 60.0) % 2.0 - 1.0).abs());
    let m = val.clamp(0.0, 1.0) - c;
    let (r, g, b) = hsv_sector_rgb(h, c, x);
    [(r + m) as f32, (g + m) as f32, (b + m) as f32, 1.0]
}

fn hsv_sector_rgb(h: f64, c: f64, x: f64) -> (f64, f64, f64) {
    match (h / 60.0).floor() as i32 {
        0 => (c, x, 0.0),
        1 => (x, c, 0.0),
        2 => (0.0, c, x),
        3 => (0.0, x, c),
        4 => (x, 0.0, c),
        _ => (c, 0.0, x),
    }
}

/// Map a scalar `value` in `[min_val, max_val]` to a normalized false-color RGBA tuple.
///
/// Example: `assert_eq!(curvature_false_color_rgba(0.0, -1.0, 1.0), [0.0, 1.0, 0.0, 1.0]);`
pub fn curvature_false_color_rgba(value: f64, min_val: f64, max_val: f64) -> [f32; 4] {
    let span = max_val - min_val;
    let t = if !value.is_finite() || !span.is_finite() || span.abs() <= SINGULARITY_TOL {
        0.5
    } else {
        ((value - min_val) / span).clamp(0.0, 1.0)
    };
    let (r, g, b) = false_color_rgb(t);
    [r as f32, g as f32, b as f32, 1.0]
}

fn false_color_rgb(t: f64) -> (f64, f64, f64) {
    if t < 0.25 {
        (0.0, t / 0.25, 1.0)
    } else if t < 0.5 {
        (0.0, 1.0, 1.0 - (t - 0.25) / 0.25)
    } else if t < 0.75 {
        ((t - 0.5) / 0.25, 1.0, 0.0)
    } else {
        (1.0, 1.0 - (t - 0.75) / 0.25, 0.0)
    }
}
