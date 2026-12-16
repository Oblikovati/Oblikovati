// SPDX-License-Identifier: GPL-2.0-only
//! Shared calibrated Class-A diagnostic shader types, curvature ramps, and pure RGBA/scalar
//! evaluators used by both `oblikovati-viewport` and `oblikovati-part` (`VISUAL-ANALYSIS-MATH.md`,
//! #4255 / #4304).

mod curvature_ramp;
mod eval;
mod types;

pub use types::{
    ClayAoConfig, CurvatureColorConfig, DiagnosticShaderMode, DraftAngleConfig, DraftAngleSample,
    DraftClassification, IsophoteConfig, LightTunnelConfig, OrientationConfig, ZebraColorScheme,
    ZebraDirection, ZebraShaderConfig,
};

/// Pure calibrated diagnostic shader constants and evaluators shared by `oblikovati-viewport`
/// and `oblikovati-part` (keeps `oblikovati-foundation`'s facade compact, matching [`crate::Vec3`]).
pub struct DiagnosticShader;

impl DiagnosticShader {
    pub const GEOM_EPS: f64 = eval::DIAGNOSTIC_GEOM_EPS;
    pub const ZEBRA_HALF_STRIPES_PER_REPEAT: f64 = types::ZEBRA_HALF_STRIPES_PER_REPEAT;
    pub const ZEBRA_CYCLES_PER_REPEAT: f64 = types::ZEBRA_CYCLES_PER_REPEAT;
    pub const CURVATURE_ZERO_HUE_DEG: f64 = curvature_ramp::CURVATURE_ZERO_HUE_DEG;
    pub const CURVATURE_MAX_HUE_DEG: f64 = curvature_ramp::CURVATURE_MAX_HUE_DEG;
    pub const CURVATURE_BAND_COUNT: usize = curvature_ramp::CURVATURE_BAND_COUNT;

    pub const fn zebra_band_rgba(is_dark: bool, scheme: ZebraColorScheme) -> [f32; 4] {
        types::zebra_band_rgba(is_dark, scheme)
    }

    pub fn eval_zebra_screen_coord(
        normal: [f64; 3],
        view_dir: [f64; 3],
        view_up: [f64; 3],
        config: &ZebraShaderConfig,
    ) -> Option<f64> {
        eval::eval_zebra_screen_coord(normal, view_dir, view_up, config)
    }

    pub fn eval_zebra_screen_rgba(
        normal: [f64; 3],
        view_dir: [f64; 3],
        view_up: [f64; 3],
        config: &ZebraShaderConfig,
    ) -> Option<[f32; 4]> {
        eval::eval_zebra_screen_rgba(normal, view_dir, view_up, config)
    }

    pub fn eval_zebra_intensity(
        normal: [f64; 3],
        view_dir: [f64; 3],
        config: &ZebraShaderConfig,
    ) -> Option<f64> {
        eval::eval_zebra_intensity(normal, view_dir, config)
    }

    pub fn eval_light_tunnel_intensity(
        normal: [f64; 3],
        view_dir: [f64; 3],
        config: &LightTunnelConfig,
    ) -> Option<f64> {
        eval::eval_light_tunnel_intensity(normal, view_dir, config)
    }

    pub fn eval_light_tunnel_rgba(
        normal: [f64; 3],
        view_dir: [f64; 3],
        config: &LightTunnelConfig,
    ) -> Option<[f32; 4]> {
        eval::eval_light_tunnel_rgba(normal, view_dir, config)
    }

    pub fn eval_isophote_intensity(
        normal: [f64; 3],
        view_dir: [f64; 3],
        config: &IsophoteConfig,
    ) -> Option<f64> {
        eval::eval_isophote_intensity(normal, view_dir, config)
    }

    pub fn eval_isophote_rgba(
        normal: [f64; 3],
        view_dir: [f64; 3],
        config: &IsophoteConfig,
    ) -> Option<[f32; 4]> {
        eval::eval_isophote_rgba(normal, view_dir, config)
    }

    pub fn eval_draft_angle(
        normal: [f64; 3],
        config: &DraftAngleConfig,
    ) -> Option<DraftAngleSample> {
        eval::eval_draft_angle(normal, config)
    }

    pub fn eval_draft_angle_rgba(normal: [f64; 3], config: &DraftAngleConfig) -> Option<[f32; 4]> {
        eval::eval_draft_angle_rgba(normal, config)
    }

    pub fn eval_orientation_rgba(
        normal: [f64; 3],
        view_dir: [f64; 3],
        config: &OrientationConfig,
    ) -> Option<[f32; 4]> {
        eval::eval_orientation_rgba(normal, view_dir, config)
    }

    pub fn eval_clay_ao_rgba(
        normal: [f64; 3],
        view_dir: [f64; 3],
        ao_factor: Option<f64>,
        config: &ClayAoConfig,
    ) -> Option<[f32; 4]> {
        eval::eval_clay_ao_rgba(normal, view_dir, ao_factor, config)
    }

    pub fn curvature_hue_deg(k: f64, color_scale: f64) -> f64 {
        curvature_ramp::curvature_hue_deg(k, color_scale)
    }

    pub fn gaussian_curvature_hue_deg(k: f64, color_scale: f64) -> f64 {
        curvature_ramp::gaussian_curvature_hue_deg(k, color_scale)
    }

    pub fn quantize_curvature_hue_deg(hue_deg: f64) -> f64 {
        curvature_ramp::quantize_curvature_hue_deg(hue_deg)
    }

    pub fn eval_curvature_color_rgba(
        k: f64,
        is_gaussian: bool,
        config: &CurvatureColorConfig,
    ) -> [f32; 4] {
        curvature_ramp::eval_curvature_color_rgba(k, is_gaussian, config)
    }

    pub fn hsv_to_rgba(hue_deg: f64, sat: f64, val: f64) -> [f32; 4] {
        curvature_ramp::hsv_to_rgba(hue_deg, sat, val)
    }

    pub fn curvature_false_color_rgba(value: f64, min_val: f64, max_val: f64) -> [f32; 4] {
        curvature_ramp::curvature_false_color_rgba(value, min_val, max_val)
    }
}
