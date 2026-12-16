// SPDX-License-Identifier: GPL-2.0-only
//! Calibrated Class-A curvature colour maps and HSV ramp helpers backed by
//! `oblikovati-foundation` (`VISUAL-ANALYSIS-MATH.md` §§1.3–1.3.4, #4255 / #4304).

pub use oblikovati_foundation::CurvatureColorConfig;
use oblikovati_foundation::DiagnosticShader;

pub const CURVATURE_ZERO_HUE_DEG: f64 = DiagnosticShader::CURVATURE_ZERO_HUE_DEG;
pub const CURVATURE_MAX_HUE_DEG: f64 = DiagnosticShader::CURVATURE_MAX_HUE_DEG;
pub const CURVATURE_BAND_COUNT: usize = DiagnosticShader::CURVATURE_BAND_COUNT;

pub fn curvature_hue_deg(k: f64, color_scale: f64) -> f64 {
    DiagnosticShader::curvature_hue_deg(k, color_scale)
}

pub fn gaussian_curvature_hue_deg(k: f64, color_scale: f64) -> f64 {
    DiagnosticShader::gaussian_curvature_hue_deg(k, color_scale)
}

pub fn quantize_curvature_hue_deg(hue_deg: f64) -> f64 {
    DiagnosticShader::quantize_curvature_hue_deg(hue_deg)
}

pub fn eval_curvature_color_rgba(
    k: f64,
    is_gaussian: bool,
    config: &CurvatureColorConfig,
) -> [f32; 4] {
    DiagnosticShader::eval_curvature_color_rgba(k, is_gaussian, config)
}

pub fn hsv_to_rgba(hue_deg: f64, sat: f64, val: f64) -> [f32; 4] {
    DiagnosticShader::hsv_to_rgba(hue_deg, sat, val)
}

pub fn curvature_false_color_rgba(value: f64, min_val: f64, max_val: f64) -> [f32; 4] {
    DiagnosticShader::curvature_false_color_rgba(value, min_val, max_val)
}
