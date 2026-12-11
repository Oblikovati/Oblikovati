// SPDX-License-Identifier: GPL-2.0-only
//! Calibrated Class-A curvature colour maps and HSV ramp helpers
//! (`VISUAL-ANALYSIS-MATH.md` §§1.3–1.3.4, Milestone M49 P3, #4255).

use serde::{Deserialize, Serialize};

const GEOM_EPS: f64 = 1e-12; // tol:parametric
const GAUSSIAN_EPS: f64 = 1e-15; // tol:parametric

/// Hue in degrees for zero (flat / developable) curvature (green).
pub const CURVATURE_ZERO_HUE_DEG: f64 = 150.0;
/// Hue in degrees for strongly positive curvature (pink/magenta, not 360°).
pub const CURVATURE_MAX_HUE_DEG: f64 = 328.0;
/// Positive hue span from zero (`150°`) to maximum (`328°`).
const CURVATURE_POS_SPAN_DEG: f64 = CURVATURE_MAX_HUE_DEG - CURVATURE_ZERO_HUE_DEG;
/// Empirical radius decay constant `rho0` for the negative curvature branch.
const CURVATURE_NEG_RHO0: f64 = 225.0;
/// Empirical curvature decay constant `tau` for the positive curvature branch.
const CURVATURE_POS_TAU: f64 = 0.011;
/// Characteristic Gaussian curvature scale (`|c| ~ 5e-4` full colour travel).
const GAUSSIAN_TRANSFER_SCALE: f64 = 3.5e-4;
/// Number of discrete colour bands when `use_bands` is enabled.
pub const CURVATURE_BAND_COUNT: usize = 12;
/// Measured HSV saturation of the Alias curvature hue ramp.
const CURVATURE_SATURATION: f64 = 0.92;
/// Measured HSV value of the Alias curvature hue ramp.
const CURVATURE_VALUE: f64 = 0.99;

/// Configuration for calibrated curvature false-colour evaluation.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CurvatureColorConfig {
    /// Curvature Color Scale (CCS) multiplier applied as `c = k * color_scale` (default `1.0`).
    pub color_scale: f64,
    /// When `true`, quantise the continuous hue ramp into 12 flat bands.
    pub use_bands: bool,
    /// Optional minimum radius threshold: `radius < limit` flags flat pink (`328°`), else green (`150°`).
    pub min_radius_limit: Option<f64>,
    /// Optional maximum radius threshold: `radius > limit` flags flat red (`0°`), else green (`150°`).
    pub max_radius_limit: Option<f64>,
}

impl Default for CurvatureColorConfig {
    fn default() -> Self {
        Self {
            color_scale: 1.0,
            use_bands: false,
            min_radius_limit: None,
            max_radius_limit: None,
        }
    }
}

impl CurvatureColorConfig {
    /// Hue in degrees for zero (flat / developable) curvature (green).
    pub const ZERO_HUE_DEG: f64 = CURVATURE_ZERO_HUE_DEG;
    /// Hue in degrees for strongly positive curvature (pink/magenta, not 360°).
    pub const MAX_HUE_DEG: f64 = CURVATURE_MAX_HUE_DEG;
    /// Number of discrete colour bands when `use_bands` is enabled.
    pub const BAND_COUNT: usize = CURVATURE_BAND_COUNT;

    /// Evaluate the calibrated Alias curvature hue in degrees `[0.0, 328.0]` for principal or mean
    /// curvature `k` and Curvature Color Scale `color_scale`.
    ///
    /// Example: `let hue = CurvatureColorConfig::hue_deg(-0.04, 0.5);`
    pub fn hue_deg(k: f64, color_scale: f64) -> f64 {
        let c = k * color_scale.max(GEOM_EPS);
        if !c.is_finite() || c.abs() <= GEOM_EPS {
            return CURVATURE_ZERO_HUE_DEG;
        }
        if c < 0.0 {
            let rho = 1.0 / c.abs();
            (CURVATURE_ZERO_HUE_DEG * (1.0 - (-rho / CURVATURE_NEG_RHO0).exp()))
                .clamp(0.0, CURVATURE_ZERO_HUE_DEG)
        } else {
            (CURVATURE_ZERO_HUE_DEG
                + CURVATURE_POS_SPAN_DEG * (1.0 - (-c / CURVATURE_POS_TAU).exp()))
            .clamp(CURVATURE_ZERO_HUE_DEG, CURVATURE_MAX_HUE_DEG)
        }
    }

    /// Evaluate the calibrated steeper Gaussian curvature transfer function in degrees `[0.0, 328.0]`.
    ///
    /// Example: `let hue = CurvatureColorConfig::gaussian_hue_deg(0.0, 1.0);`
    pub fn gaussian_hue_deg(k: f64, color_scale: f64) -> f64 {
        let c = k * color_scale.max(GEOM_EPS);
        if !c.is_finite() || c.abs() <= GAUSSIAN_EPS {
            return CURVATURE_ZERO_HUE_DEG;
        }
        if c < 0.0 {
            (CURVATURE_ZERO_HUE_DEG * (1.0 - (c.abs() / GAUSSIAN_TRANSFER_SCALE).tanh()))
                .clamp(0.0, CURVATURE_ZERO_HUE_DEG)
        } else {
            (CURVATURE_ZERO_HUE_DEG + CURVATURE_POS_SPAN_DEG * (c / GAUSSIAN_TRANSFER_SCALE).tanh())
                .clamp(CURVATURE_ZERO_HUE_DEG, CURVATURE_MAX_HUE_DEG)
        }
    }

    /// Quantise a continuous curvature hue in `[0.0, 328.0]` into 12 flat band-centre hues.
    ///
    /// Example: `let banded = CurvatureColorConfig::quantize_hue_deg(150.0);`
    pub fn quantize_hue_deg(hue_deg: f64) -> f64 {
        let h = hue_deg.clamp(0.0, CURVATURE_MAX_HUE_DEG);
        let bands = CURVATURE_BAND_COUNT as f64;
        let band = ((h / CURVATURE_MAX_HUE_DEG) * bands)
            .floor()
            .clamp(0.0, bands - 1.0);
        (band + 0.5) * (CURVATURE_MAX_HUE_DEG / bands)
    }

    /// Evaluate calibrated linear RGBA colour for a curvature value `k`.
    ///
    /// Example: `let rgba = CurvatureColorConfig::default().eval_rgba(0.0, true);`
    pub fn eval_rgba(&self, k: f64, is_gaussian: bool) -> [f32; 4] {
        if let Some(rgba) = self.eval_radius_limit_rgba(k) {
            return rgba;
        }
        let raw_hue = if is_gaussian {
            Self::gaussian_hue_deg(k, self.color_scale)
        } else {
            Self::hue_deg(k, self.color_scale)
        };
        let hue = if self.use_bands {
            Self::quantize_hue_deg(raw_hue)
        } else {
            raw_hue
        };
        Self::hsv_to_rgba(hue, CURVATURE_SATURATION, CURVATURE_VALUE)
    }

    fn eval_radius_limit_rgba(&self, k: f64) -> Option<[f32; 4]> {
        let radius = if !k.is_finite() || k.abs() <= GEOM_EPS {
            f64::INFINITY
        } else {
            1.0 / k.abs()
        };
        if let Some(limit) = self.min_radius_limit
            && limit.is_finite()
            && limit > 0.0
        {
            let hue = if radius < limit {
                CURVATURE_MAX_HUE_DEG
            } else {
                CURVATURE_ZERO_HUE_DEG
            };
            return Some(Self::hsv_to_rgba(
                hue,
                CURVATURE_SATURATION,
                CURVATURE_VALUE,
            ));
        }
        if let Some(limit) = self.max_radius_limit
            && limit.is_finite()
            && limit > 0.0
        {
            let hue = if radius > limit {
                0.0
            } else {
                CURVATURE_ZERO_HUE_DEG
            };
            return Some(Self::hsv_to_rgba(
                hue,
                CURVATURE_SATURATION,
                CURVATURE_VALUE,
            ));
        }
        None
    }

    /// Convert HSV (`hue_deg` in `[0, 360)`, `sat` and `val` in `[0, 1]`) to RGBA with alpha `1.0`.
    ///
    /// Example: `let green = CurvatureColorConfig::hsv_to_rgba(150.0, 0.92, 0.99);`
    pub fn hsv_to_rgba(hue_deg: f64, sat: f64, val: f64) -> [f32; 4] {
        let h = hue_deg.rem_euclid(360.0);
        let s = sat.clamp(0.0, 1.0);
        let v = val.clamp(0.0, 1.0);
        let c = v * s;
        let x = c * (1.0 - ((h / 60.0) % 2.0 - 1.0).abs());
        let m = v - c;
        let (r, g, b) = if h < 60.0 {
            (c, x, 0.0)
        } else if h < 120.0 {
            (x, c, 0.0)
        } else if h < 180.0 {
            (0.0, c, x)
        } else if h < 240.0 {
            (0.0, x, c)
        } else if h < 300.0 {
            (x, 0.0, c)
        } else {
            (c, 0.0, x)
        };
        [(r + m) as f32, (g + m) as f32, (b + m) as f32, 1.0]
    }

    /// Map a scalar curvature (or diagnostic) `value` in `[min_val, max_val]` to a normalized
    /// false-color RGBA tuple (`Blue -> Cyan -> Green -> Yellow -> Red`, alpha `1.0`).
    ///
    /// Example: `let rgba = CurvatureColorConfig::false_color_rgba(0.0, -1.0, 1.0);`
    pub fn false_color_rgba(value: f64, min_val: f64, max_val: f64) -> [f32; 4] {
        let span = max_val - min_val;
        let t = if !value.is_finite() || !span.is_finite() || span.abs() <= GEOM_EPS {
            0.5
        } else {
            ((value - min_val) / span).clamp(0.0, 1.0)
        };
        let (r, g, b) = if t < 0.25 {
            (0.0, t / 0.25, 1.0)
        } else if t < 0.5 {
            (0.0, 1.0, 1.0 - (t - 0.25) / 0.25)
        } else if t < 0.75 {
            ((t - 0.5) / 0.25, 1.0, 0.0)
        } else {
            (1.0, 1.0 - (t - 0.75) / 0.25, 0.0)
        };
        [r as f32, g as f32, b as f32, 1.0]
    }
}
