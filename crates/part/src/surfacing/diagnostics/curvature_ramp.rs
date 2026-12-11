// SPDX-License-Identifier: GPL-2.0-only
//! Calibrated Class-A curvature colour maps and HSV ramp helpers
//! (`VISUAL-ANALYSIS-MATH.md` §§1.3–1.3.4, Milestone M49 P3, #4255).

pub use oblikovati_foundation::CurvatureColorConfig;

/// Hue in degrees for zero (flat / developable) curvature (green).
pub const CURVATURE_ZERO_HUE_DEG: f64 = CurvatureColorConfig::ZERO_HUE_DEG;
/// Hue in degrees for strongly positive curvature (pink/magenta, not 360°).
pub const CURVATURE_MAX_HUE_DEG: f64 = CurvatureColorConfig::MAX_HUE_DEG;
/// Number of discrete colour bands when `use_bands` is enabled.
pub const CURVATURE_BAND_COUNT: usize = CurvatureColorConfig::BAND_COUNT;

/// Evaluate the calibrated Alias curvature hue in degrees `[0.0, 328.0]` for principal or mean
/// curvature `k` and Curvature Color Scale `color_scale`.
///
/// Example: `let hue = curvature_hue_deg(-0.04, 0.5);`
pub fn curvature_hue_deg(k: f64, color_scale: f64) -> f64 {
    CurvatureColorConfig::hue_deg(k, color_scale)
}

/// Evaluate the calibrated steeper Gaussian curvature transfer function in degrees `[0.0, 328.0]`.
///
/// Example: `let hue = gaussian_curvature_hue_deg(0.0, 1.0);`
pub fn gaussian_curvature_hue_deg(k: f64, color_scale: f64) -> f64 {
    CurvatureColorConfig::gaussian_hue_deg(k, color_scale)
}

/// Quantise a continuous curvature hue in `[0.0, 328.0]` into 12 flat band-centre hues.
///
/// Example: `let banded = quantize_curvature_hue_deg(150.0);`
pub fn quantize_curvature_hue_deg(hue_deg: f64) -> f64 {
    CurvatureColorConfig::quantize_hue_deg(hue_deg)
}

/// Evaluate calibrated linear RGBA colour for a curvature value `k`.
///
/// Example: `let rgba = eval_curvature_color_rgba(0.0, true, &CurvatureColorConfig::default());`
pub fn eval_curvature_color_rgba(
    k: f64,
    is_gaussian: bool,
    config: &CurvatureColorConfig,
) -> [f32; 4] {
    config.eval_rgba(k, is_gaussian)
}

/// Convert HSV (`hue_deg` in `[0, 360)`, `sat` and `val` in `[0, 1]`) to RGBA with alpha `1.0`.
///
/// Example: `let green = hsv_to_rgba(150.0, 0.92, 0.99);`
pub fn hsv_to_rgba(hue_deg: f64, sat: f64, val: f64) -> [f32; 4] {
    CurvatureColorConfig::hsv_to_rgba(hue_deg, sat, val)
}

/// Map a scalar curvature (or diagnostic) `value` in `[min_val, max_val]` to a normalized
/// false-color RGBA tuple (`Blue -> Cyan -> Green -> Yellow -> Red`, alpha `1.0`).
///
/// Example: `let rgba = curvature_false_color_rgba(0.0, -1.0, 1.0);`
pub fn curvature_false_color_rgba(value: f64, min_val: f64, max_val: f64) -> [f32; 4] {
    CurvatureColorConfig::false_color_rgba(value, min_val, max_val)
}
