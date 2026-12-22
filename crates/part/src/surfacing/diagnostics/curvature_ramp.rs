// SPDX-License-Identifier: GPL-2.0-only
//! Calibrated Class-A curvature colour maps and HSV ramp helpers backed by
//! `oblikovati-foundation` (`VISUAL-ANALYSIS-MATH.md` §§1.3–1.3.4, #4255 / #4304).

pub use oblikovati_foundation::CurvatureColorConfig;
use oblikovati_foundation::DiagnosticShader;

/// Hue in degrees for zero (flat / developable) curvature (green).
pub const CURVATURE_ZERO_HUE_DEG: f64 = DiagnosticShader::CURVATURE_ZERO_HUE_DEG;
/// Hue in degrees for strongly positive curvature (pink/magenta, not 360°).
pub const CURVATURE_MAX_HUE_DEG: f64 = DiagnosticShader::CURVATURE_MAX_HUE_DEG;
/// Number of discrete colour bands when `use_bands` is enabled.
pub const CURVATURE_BAND_COUNT: usize = DiagnosticShader::CURVATURE_BAND_COUNT;

/// Evaluate the calibrated Alias curvature hue in degrees `[0.0, 328.0]` for principal or mean
/// curvature `k` and Curvature Color Scale `color_scale`.
///
/// - Strongly negative `c = k * color_scale` -> `0°` (red)
/// - `c == 0` -> `150°` (green)
/// - Strongly positive `c` -> `328°` (pink/magenta)
///
/// # Example
/// ```ignore
/// use oblikovati_part::surfacing::diagnostics::curvature_hue_deg;
/// assert!((curvature_hue_deg(0.0, 1.0) - 150.0).abs() < 1e-9);
/// ```ignore
pub fn curvature_hue_deg(k: f64, color_scale: f64) -> f64 {
    DiagnosticShader::curvature_hue_deg(k, color_scale)
}

/// Evaluate the calibrated steeper Gaussian curvature transfer function in degrees `[0.0, 328.0]`.
///
/// # Example
/// ```ignore
/// use oblikovati_part::surfacing::diagnostics::gaussian_curvature_hue_deg;
/// assert!((gaussian_curvature_hue_deg(0.0, 1.0) - 150.0).abs() < 1e-9);
/// ```ignore
pub fn gaussian_curvature_hue_deg(k: f64, color_scale: f64) -> f64 {
    DiagnosticShader::gaussian_curvature_hue_deg(k, color_scale)
}

/// Quantise a continuous curvature hue in `[0.0, 328.0]` into 12 flat band-centre hues.
///
/// # Example
/// ```ignore
/// use oblikovati_part::surfacing::diagnostics::quantize_curvature_hue_deg;
/// let banded = quantize_curvature_hue_deg(150.0);
/// assert!((0.0..=328.0).contains(&banded));
/// ```ignore
pub fn quantize_curvature_hue_deg(hue_deg: f64) -> f64 {
    DiagnosticShader::quantize_curvature_hue_deg(hue_deg)
}

/// Evaluate calibrated linear RGBA colour for a curvature value `k`.
///
/// Set `is_gaussian = true` for Gaussian curvature `K`, or `false` for principal/mean curvature.
///
/// # Example
/// ```ignore
/// use oblikovati_part::surfacing::diagnostics::{CurvatureColorConfig, eval_curvature_color_rgba};
/// let rgba = eval_curvature_color_rgba(0.0, true, &CurvatureColorConfig::default());
/// assert_eq!(rgba[3], 1.0);
/// ```ignore
pub fn eval_curvature_color_rgba(
    k: f64,
    is_gaussian: bool,
    config: &CurvatureColorConfig,
) -> [f32; 4] {
    DiagnosticShader::eval_curvature_color_rgba(k, is_gaussian, config)
}

/// Convert HSV (`hue_deg` in `[0, 360)`, `sat` and `val` in `[0, 1]`) to RGBA with alpha `1.0`.
///
/// # Example
/// ```ignore
/// use oblikovati_part::surfacing::diagnostics::hsv_to_rgba;
/// let green = hsv_to_rgba(150.0, 0.92, 0.99);
/// assert_eq!(green[3], 1.0);
/// ```ignore
pub fn hsv_to_rgba(hue_deg: f64, sat: f64, val: f64) -> [f32; 4] {
    DiagnosticShader::hsv_to_rgba(hue_deg, sat, val)
}

/// Map a scalar curvature (or diagnostic) `value` in `[min_val, max_val]` to a normalized
/// false-color RGBA tuple (`Blue -> Cyan -> Green -> Yellow -> Red`, alpha `1.0`).
///
/// # Example
/// ```ignore
/// use oblikovati_part::surfacing::diagnostics::curvature_false_color_rgba;
/// assert_eq!(curvature_false_color_rgba(0.0, -1.0, 1.0), [0.0, 1.0, 0.0, 1.0]);
/// ```ignore
pub fn curvature_false_color_rgba(value: f64, min_val: f64, max_val: f64) -> [f32; 4] {
    DiagnosticShader::curvature_false_color_rgba(value, min_val, max_val)
}
