// SPDX-License-Identifier: GPL-2.0-only
//! Shared calibrated Class-A diagnostic shader types, curvature ramps, and pure RGBA/scalar
//! evaluators used by both `oblikovati-viewport` and `oblikovati-part` (`VISUAL-ANALYSIS-MATH.md`,
//! #4255 / #4304).

mod curvature_ramp;
mod eval;
mod types;

#[cfg(test)]
mod tests;

pub use types::{
    ClayAoConfig, CurvatureColorConfig, DiagnosticShaderMode, DraftAngleConfig, DraftAngleSample,
    DraftClassification, IsophoteConfig, LightTunnelConfig, OrientationConfig, ZebraColorScheme,
    ZebraDirection, ZebraShaderConfig,
};

/// Pure calibrated diagnostic shader constants and evaluators shared by `oblikovati-viewport`
/// and `oblikovati-part` (keeps `oblikovati-foundation`'s facade compact, matching [`crate::Vec3`]).
pub struct DiagnosticShader;

impl DiagnosticShader {
    /// Degenerate normal / view-vector length guard shared by every evaluator.
    pub const GEOM_EPS: f64 = eval::DIAGNOSTIC_GEOM_EPS;
    /// Half-stripe frequency per unit screen-space normal component at `repeats = 1.0`.
    pub const ZEBRA_HALF_STRIPES_PER_REPEAT: f64 = types::ZEBRA_HALF_STRIPES_PER_REPEAT;
    /// Full dark+light Zebra cycle frequency per unit normal component.
    pub const ZEBRA_CYCLES_PER_REPEAT: f64 = types::ZEBRA_CYCLES_PER_REPEAT;
    /// Hue in degrees for zero (flat / developable) curvature (green).
    pub const CURVATURE_ZERO_HUE_DEG: f64 = curvature_ramp::CURVATURE_ZERO_HUE_DEG;
    /// Hue in degrees for strongly positive curvature (pink/magenta, not 360°).
    pub const CURVATURE_MAX_HUE_DEG: f64 = curvature_ramp::CURVATURE_MAX_HUE_DEG;
    /// Number of discrete colour bands when `use_bands` is enabled.
    pub const CURVATURE_BAND_COUNT: usize = curvature_ramp::CURVATURE_BAND_COUNT;

    /// Return the dark or light RGBA colour of one Zebra stripe for `scheme`.
    ///
    /// # Example
    /// ```
    /// use oblikovati_foundation::{DiagnosticShader, ZebraColorScheme};
    /// let light = DiagnosticShader::zebra_band_rgba(false, ZebraColorScheme::BlackWhite);
    /// assert_eq!(light, [1.0, 1.0, 1.0, 1.0]);
    /// ```
    pub const fn zebra_band_rgba(is_dark: bool, scheme: ZebraColorScheme) -> [f32; 4] {
        types::zebra_band_rgba(is_dark, scheme)
    }

    /// Compute the screen-space stripe coordinate `s` in `[-1, 1]` for Horz/Vert Zebra, oriented by
    /// `view_up`; `None` for a degenerate normal or view vector.
    ///
    /// # Example
    /// ```
    /// use oblikovati_foundation::{DiagnosticShader, ZebraShaderConfig};
    /// let cfg = ZebraShaderConfig::default();
    /// let (normal, view, up) = ([0.0, 1.0, 0.0], [0.0, 0.0, 1.0], [0.0, 1.0, 0.0]);
    /// let s = DiagnosticShader::eval_zebra_screen_coord(normal, view, up, &cfg);
    /// assert!((s.unwrap() - 1.0).abs() < 1e-12);
    /// ```
    pub fn eval_zebra_screen_coord(
        normal: [f64; 3],
        view_dir: [f64; 3],
        view_up: [f64; 3],
        config: &ZebraShaderConfig,
    ) -> Option<f64> {
        eval::eval_zebra_screen_coord(normal, view_dir, view_up, config)
    }

    /// Evaluate the screen-space Zebra stripe colour for `normal`, oriented by `view_up`.
    ///
    /// # Example
    /// ```
    /// use oblikovati_foundation::{DiagnosticShader, ZebraShaderConfig};
    /// let cfg = ZebraShaderConfig::default();
    /// let (normal, view, up) = ([0.0, 0.5, 0.866], [0.0, 0.0, 1.0], [0.0, 1.0, 0.0]);
    /// let rgba = DiagnosticShader::eval_zebra_screen_rgba(normal, view, up, &cfg);
    /// assert_eq!(rgba.unwrap()[3], 1.0);
    /// ```
    pub fn eval_zebra_screen_rgba(
        normal: [f64; 3],
        view_dir: [f64; 3],
        view_up: [f64; 3],
        config: &ZebraShaderConfig,
    ) -> Option<[f32; 4]> {
        eval::eval_zebra_screen_rgba(normal, view_dir, view_up, config)
    }

    /// Evaluate Zebra stripe intensity (`0.0` dark band, `1.0` light band) with a default camera-up
    /// basis derived from `view_dir`.
    ///
    /// # Example
    /// ```
    /// use oblikovati_foundation::{DiagnosticShader, ZebraShaderConfig};
    /// let cfg = ZebraShaderConfig::default();
    /// let v = DiagnosticShader::eval_zebra_intensity([0.0, 0.0, 1.0], [0.0, 0.0, 1.0], &cfg);
    /// assert!(matches!(v, Some(x) if x == 0.0 || x == 1.0));
    /// ```
    pub fn eval_zebra_intensity(
        normal: [f64; 3],
        view_dir: [f64; 3],
        config: &ZebraShaderConfig,
    ) -> Option<f64> {
        eval::eval_zebra_intensity(normal, view_dir, config)
    }

    /// Evaluate Light Tunnel reflection strip intensity in `[0.0, 1.0]` (`VISUAL-ANALYSIS-MATH.md` §4.2).
    ///
    /// # Example
    /// ```
    /// use oblikovati_foundation::{DiagnosticShader, LightTunnelConfig};
    /// let cfg = LightTunnelConfig::default();
    /// let v = DiagnosticShader::eval_light_tunnel_intensity([0.0, 0.0, 1.0], [0.0, 0.0, 1.0], &cfg);
    /// assert!((0.0..=1.0).contains(&v.unwrap()));
    /// ```
    pub fn eval_light_tunnel_intensity(
        normal: [f64; 3],
        view_dir: [f64; 3],
        config: &LightTunnelConfig,
    ) -> Option<f64> {
        eval::eval_light_tunnel_intensity(normal, view_dir, config)
    }

    /// Evaluate the Light Tunnel RGBA colour for a surface `normal` seen along `view_dir`.
    ///
    /// # Example
    /// ```
    /// use oblikovati_foundation::{DiagnosticShader, LightTunnelConfig};
    /// let cfg = LightTunnelConfig::default();
    /// let rgba = DiagnosticShader::eval_light_tunnel_rgba([0.0, 0.0, 1.0], [0.0, 0.0, 1.0], &cfg);
    /// assert_eq!(rgba.unwrap()[3], cfg.color[3]);
    /// ```
    pub fn eval_light_tunnel_rgba(
        normal: [f64; 3],
        view_dir: [f64; 3],
        config: &LightTunnelConfig,
    ) -> Option<[f32; 4]> {
        eval::eval_light_tunnel_rgba(normal, view_dir, config)
    }

    /// Evaluate the Isophote band weight in `[0.0, 1.0]` (`1.0` = base colour, `0.0` = stripe
    /// centre) on evenly spaced levels of `n · l` (`VISUAL-ANALYSIS-MATH.md` §2.1).
    ///
    /// # Example
    /// ```
    /// use oblikovati_foundation::{DiagnosticShader, IsophoteConfig};
    /// let cfg = IsophoteConfig::default();
    /// let v = DiagnosticShader::eval_isophote_intensity([0.0, 0.0, 1.0], [0.0, 0.0, 1.0], &cfg);
    /// assert!((0.0..=1.0).contains(&v.unwrap()));
    /// ```
    pub fn eval_isophote_intensity(
        normal: [f64; 3],
        view_dir: [f64; 3],
        config: &IsophoteConfig,
    ) -> Option<f64> {
        eval::eval_isophote_intensity(normal, view_dir, config)
    }

    /// Evaluate the Isophote RGBA colour, blending `base_color` and `stripe_color` by band weight.
    ///
    /// # Example
    /// ```
    /// use oblikovati_foundation::{DiagnosticShader, IsophoteConfig};
    /// let cfg = IsophoteConfig::default();
    /// let rgba = DiagnosticShader::eval_isophote_rgba([0.0, 0.0, 1.0], [0.0, 0.0, 1.0], &cfg);
    /// assert_eq!(rgba.unwrap()[3], 1.0);
    /// ```
    pub fn eval_isophote_rgba(
        normal: [f64; 3],
        view_dir: [f64; 3],
        config: &IsophoteConfig,
    ) -> Option<[f32; 4]> {
        eval::eval_isophote_rgba(normal, view_dir, config)
    }

    /// Evaluate the molding/die draft angle in degrees and its 5-region classification for `normal`
    /// relative to the configured pull direction.
    ///
    /// # Example
    /// ```
    /// use oblikovati_foundation::{DiagnosticShader, DraftAngleConfig, DraftClassification};
    /// let sample = DiagnosticShader::eval_draft_angle([0.0, 0.0, 1.0], &DraftAngleConfig::default());
    /// assert_eq!(sample.unwrap().classification, DraftClassification::Positive);
    /// ```
    pub fn eval_draft_angle(
        normal: [f64; 3],
        config: &DraftAngleConfig,
    ) -> Option<DraftAngleSample> {
        eval::eval_draft_angle(normal, config)
    }

    /// Evaluate the Alias draft-angle RGBA colour for a surface `normal`.
    ///
    /// # Example
    /// ```
    /// use oblikovati_foundation::{DiagnosticShader, DraftAngleConfig, DraftClassification};
    /// let rgba = DiagnosticShader::eval_draft_angle_rgba([0.0, 0.0, -1.0], &DraftAngleConfig::default());
    /// assert_eq!(rgba, Some(DraftClassification::Undercut.alias_rgba()));
    /// ```
    pub fn eval_draft_angle_rgba(normal: [f64; 3], config: &DraftAngleConfig) -> Option<[f32; 4]> {
        eval::eval_draft_angle_rgba(normal, config)
    }

    /// Evaluate the front/back orientation colour (`n · v >= 0` is front, `< 0` is back).
    ///
    /// # Example
    /// ```
    /// use oblikovati_foundation::{DiagnosticShader, OrientationConfig};
    /// let cfg = OrientationConfig::default();
    /// let rgba = DiagnosticShader::eval_orientation_rgba([0.0, 0.0, -1.0], [0.0, 0.0, 1.0], &cfg);
    /// assert_eq!(rgba, Some(cfg.back_color));
    /// ```
    pub fn eval_orientation_rgba(
        normal: [f64; 3],
        view_dir: [f64; 3],
        config: &OrientationConfig,
    ) -> Option<[f32; 4]> {
        eval::eval_orientation_rgba(normal, view_dir, config)
    }

    /// Evaluate the warm matte Clay with AO colour (`VISUAL-ANALYSIS-MATH.md` §5.1). Pass
    /// `ao_factor = None` to use the sky-normal occlusion proxy `0.5 + 0.5 * n_z`.
    ///
    /// # Example
    /// ```
    /// use oblikovati_foundation::{ClayAoConfig, DiagnosticShader};
    /// let cfg = ClayAoConfig::default();
    /// let rgba = DiagnosticShader::eval_clay_ao_rgba([0.0, 0.0, 1.0], [0.0, 0.0, 1.0], None, &cfg);
    /// assert_eq!(rgba.unwrap()[3], cfg.base_color[3]);
    /// ```
    pub fn eval_clay_ao_rgba(
        normal: [f64; 3],
        view_dir: [f64; 3],
        ao_factor: Option<f64>,
        config: &ClayAoConfig,
    ) -> Option<[f32; 4]> {
        eval::eval_clay_ao_rgba(normal, view_dir, ao_factor, config)
    }

    /// Evaluate the calibrated Alias curvature hue in degrees `[0.0, 328.0]` for principal or mean
    /// curvature `k` scaled by `color_scale` (red negative, green flat, magenta positive).
    ///
    /// # Example
    /// ```
    /// use oblikovati_foundation::DiagnosticShader;
    /// assert_eq!(DiagnosticShader::curvature_hue_deg(0.0, 1.0), DiagnosticShader::CURVATURE_ZERO_HUE_DEG);
    /// ```
    pub fn curvature_hue_deg(k: f64, color_scale: f64) -> f64 {
        curvature_ramp::curvature_hue_deg(k, color_scale)
    }

    /// Evaluate the steeper calibrated Gaussian curvature hue in degrees `[0.0, 328.0]`.
    ///
    /// # Example
    /// ```
    /// use oblikovati_foundation::DiagnosticShader;
    /// assert_eq!(DiagnosticShader::gaussian_curvature_hue_deg(0.0, 1.0), 150.0);
    /// ```
    pub fn gaussian_curvature_hue_deg(k: f64, color_scale: f64) -> f64 {
        curvature_ramp::gaussian_curvature_hue_deg(k, color_scale)
    }

    /// Quantise a continuous curvature hue in `[0.0, 328.0]` into one of the band-centre hues.
    ///
    /// # Example
    /// ```
    /// use oblikovati_foundation::DiagnosticShader;
    /// let banded = DiagnosticShader::quantize_curvature_hue_deg(150.0);
    /// assert!((0.0..=DiagnosticShader::CURVATURE_MAX_HUE_DEG).contains(&banded));
    /// ```
    pub fn quantize_curvature_hue_deg(hue_deg: f64) -> f64 {
        curvature_ramp::quantize_curvature_hue_deg(hue_deg)
    }

    /// Evaluate the calibrated RGBA colour for curvature `k`; `is_gaussian` selects the Gaussian
    /// transfer function instead of the principal/mean one.
    ///
    /// # Example
    /// ```
    /// use oblikovati_foundation::{CurvatureColorConfig, DiagnosticShader};
    /// let rgba = DiagnosticShader::eval_curvature_color_rgba(0.0, true, &CurvatureColorConfig::default());
    /// assert_eq!(rgba[3], 1.0);
    /// ```
    pub fn eval_curvature_color_rgba(
        k: f64,
        is_gaussian: bool,
        config: &CurvatureColorConfig,
    ) -> [f32; 4] {
        curvature_ramp::eval_curvature_color_rgba(k, is_gaussian, config)
    }

    /// Convert HSV (`hue_deg` in `[0, 360)`, `sat` and `val` in `[0, 1]`) to RGBA with alpha `1.0`.
    ///
    /// # Example
    /// ```
    /// use oblikovati_foundation::DiagnosticShader;
    /// assert_eq!(DiagnosticShader::hsv_to_rgba(0.0, 1.0, 1.0), [1.0, 0.0, 0.0, 1.0]);
    /// ```
    pub fn hsv_to_rgba(hue_deg: f64, sat: f64, val: f64) -> [f32; 4] {
        curvature_ramp::hsv_to_rgba(hue_deg, sat, val)
    }

    /// Map a scalar `value` in `[min_val, max_val]` to a blue-cyan-green-yellow-red false colour.
    ///
    /// # Example
    /// ```
    /// use oblikovati_foundation::DiagnosticShader;
    /// assert_eq!(DiagnosticShader::curvature_false_color_rgba(0.0, -1.0, 1.0), [0.0, 1.0, 0.0, 1.0]);
    /// ```
    pub fn curvature_false_color_rgba(value: f64, min_val: f64, max_val: f64) -> [f32; 4] {
        curvature_ramp::curvature_false_color_rgba(value, min_val, max_val)
    }
}
