// SPDX-License-Identifier: GPL-2.0-only
//! Calibrated Class-A diagnostic shading configurations and pure single-point normal/view
//! evaluators shared across `oblikovati-part` and `oblikovati-viewport` (#4255, #4308).

mod curvature_ramp;
mod shading_eval;

pub use curvature_ramp::CurvatureColorConfig;
pub use shading_eval::{
    ClayAoConfig, DraftAngleConfig, DraftAngleSample, DraftClassification, OrientationConfig,
};

use crate::vec3;
use serde::{Deserialize, Serialize};
use std::f64::consts::TAU;

const GEOM_EPS: f64 = 1e-12; // tol:parametric
const ZEBRA_MIN_REPEATS: f64 = 1.0e-6; // tol:parametric
/// Half-stripe frequency per unit screen-space normal component at `repeats = 1.0`
/// (`VISUAL-ANALYSIS-MATH.md` §4.1: `Δn ≈ 0.127` per pair -> `8` cycles = `16` half-stripes).
const ZEBRA_HALF_STRIPES_PER_REPEAT: f64 = 16.0;
/// Full black+white cycle frequency per unit normal component (`8.0 * repeats`).
const ZEBRA_CYCLES_PER_REPEAT: f64 = ZEBRA_HALF_STRIPES_PER_REPEAT * 0.5;

/// Diagnostic visualization mode for Class-A surface quality evaluation.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum DiagnosticShaderMode {
    /// Screen-space Horz/Vert normal zebra stripe evaluation.
    Zebra,
    /// Virtual linear light-tube highlight line evaluation (alias for Light Tunnel).
    HighlightLines,
    /// Cylindrical strip-light reflection tunnel evaluation.
    LightTunnel,
    /// Constant-illumination (`n · l`) isophote bands.
    Isophote,
    /// Gaussian curvature `K` false-color map.
    GaussianCurvature,
    /// Mean curvature `H` false-color map.
    MeanCurvature,
    /// Minimum principal curvature `kappa_min` false-color map.
    MinCurvature,
    /// Maximum principal curvature `kappa_max` false-color map.
    MaxCurvature,
    /// 5-region molding/die draft angle classification and false-color map.
    DraftAngle,
    /// Front/back surface normal orientation display.
    Orientation,
    /// Matte copper-brown clay shading with hemisphere/ambient occlusion.
    ClayAo,
}

impl DiagnosticShaderMode {
    /// Parse a shader mode name from GUI or automation strings (case-insensitive).
    ///
    /// Example: `assert_eq!(DiagnosticShaderMode::from_name("Zebra"), Some(DiagnosticShaderMode::Zebra));`
    pub fn from_name(name: &str) -> Option<Self> {
        match name.trim().to_ascii_lowercase().as_str() {
            "zebra" | "horzvert" | "horver" => Some(Self::Zebra),
            "highlightlines" | "highlight" => Some(Self::HighlightLines),
            "lighttunnel" | "ltunne" | "tunnel" => Some(Self::LightTunnel),
            "isophote" | "isophotes" | "isopho" => Some(Self::Isophote),
            "gaussiancurvature" | "gaussian" | "curvature" => Some(Self::GaussianCurvature),
            "meancurvature" | "mean" => Some(Self::MeanCurvature),
            "mincurvature" | "princmin" | "min" => Some(Self::MinCurvature),
            "maxcurvature" | "princmax" | "max" => Some(Self::MaxCurvature),
            "draftangle" | "draft" | "surevl" => Some(Self::DraftAngle),
            "orientation" | "showorientation" => Some(Self::Orientation),
            "clayao" | "clay" => Some(Self::ClayAo),
            _ => None,
        }
    }
}

/// Colour scheme for screen-space Horz/Vert Zebra stripes.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum ZebraColorScheme {
    /// High-contrast black and white stripes (`BW Horz` / `BW Vert`).
    #[default]
    BlackWhite,
    /// High-contrast red and black stripes (`RB Horz` / `RB Vert`).
    RedBlack,
}

impl ZebraColorScheme {
    /// Return the dark or light RGBA colour for a Zebra stripe.
    ///
    /// Example: `let black = ZebraColorScheme::BlackWhite.band_rgba(true);`
    pub const fn band_rgba(self, is_dark: bool) -> [f32; 4] {
        if is_dark {
            [0.002, 0.002, 0.002, 1.0]
        } else {
            match self {
                Self::BlackWhite => [1.0, 1.0, 1.0, 1.0],
                Self::RedBlack => [0.95, 0.08, 0.08, 1.0],
            }
        }
    }
}

/// Orientation of screen-space Zebra stripes.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum ZebraDirection {
    /// Horizontal screen-space stripes (`s = n · up_eye`).
    #[default]
    Horizontal,
    /// Vertical screen-space stripes (`s = n · right_eye`).
    Vertical,
}

/// Configuration for screen-space Horz/Vert Zebra evaluation (`VISUAL-ANALYSIS-MATH.md` §4.1).
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ZebraShaderConfig {
    /// Stripe frequency multiplier (`1.0` -> ~16 half-stripes per unit normal component).
    pub repeats: f64,
    /// Black/White or Red/Black colour pair.
    pub color_scheme: ZebraColorScheme,
    /// Horizontal (`n · up_eye`) or Vertical (`n · right_eye`) stripe orientation.
    pub direction: ZebraDirection,
    /// Dark-band duty cycle in `(0.0, 1.0)` (default `0.5`).
    pub thickness: f64,
    /// Optional in-plane rotation of the screen-space stripe axis in radians.
    pub rotation_rad: f64,
}

impl Default for ZebraShaderConfig {
    fn default() -> Self {
        Self {
            repeats: 1.0,
            color_scheme: ZebraColorScheme::BlackWhite,
            direction: ZebraDirection::Horizontal,
            thickness: 0.5,
            rotation_rad: 0.0,
        }
    }
}

impl ZebraShaderConfig {
    /// Half-stripe frequency per unit screen-space normal component at `repeats = 1.0`.
    pub const HALF_STRIPES_PER_REPEAT: f64 = ZEBRA_HALF_STRIPES_PER_REPEAT;

    /// Compute the screen-space normal stripe coordinate `s ∈ [-1, 1]` for Horz/Vert Zebra.
    ///
    /// Example: `let s = ZebraShaderConfig::default().eval_screen_coord([0.0, 1.0, 0.0], [0.0, 0.0, 1.0], [0.0, 1.0, 0.0]);`
    pub fn eval_screen_coord(
        &self,
        normal: [f64; 3],
        view_dir: [f64; 3],
        view_up: [f64; 3],
    ) -> Option<f64> {
        let n_hat = vec3::normalize(normal, GEOM_EPS)?;
        let v_hat = vec3::normalize(view_dir, GEOM_EPS)?;
        let (right_eye, up_eye) = camera_screen_basis(v_hat, view_up);
        let (primary, secondary) = match self.direction {
            ZebraDirection::Horizontal => (up_eye, right_eye),
            ZebraDirection::Vertical => (right_eye, up_eye),
        };
        let (sin_r, cos_r) = self.rotation_rad.sin_cos();
        let axis = vec3::add(vec3::scale(primary, cos_r), vec3::scale(secondary, sin_r));
        Some(vec3::dot(n_hat, axis).clamp(-1.0, 1.0))
    }

    /// Evaluate screen-space Zebra stripe RGBA using `view_up` to orient horizontal/vertical stripes.
    ///
    /// Example: `let rgba = ZebraShaderConfig::default().eval_screen_rgba([0.0, 0.5, 0.866], [0.0, 0.0, 1.0], [0.0, 1.0, 0.0]);`
    pub fn eval_screen_rgba(
        &self,
        normal: [f64; 3],
        view_dir: [f64; 3],
        view_up: [f64; 3],
    ) -> Option<[f32; 4]> {
        let s = self.eval_screen_coord(normal, view_dir, view_up)?;
        let repeats = self.repeats.max(ZEBRA_MIN_REPEATS);
        let phase = (s * ZEBRA_CYCLES_PER_REPEAT * repeats).rem_euclid(1.0);
        let duty = self.thickness.clamp(0.01, 0.99);
        Some(self.color_scheme.band_rgba(phase < duty))
    }

    /// Evaluate Zebra stripe intensity in `[0.0, 1.0]` using a default camera-up basis.
    ///
    /// Example: `let intensity = ZebraShaderConfig::default().eval_intensity([0.0, 0.0, 1.0], [0.0, 0.0, 1.0]);`
    pub fn eval_intensity(&self, normal: [f64; 3], view_dir: [f64; 3]) -> Option<f64> {
        let default_up = default_camera_up(view_dir);
        let s = self.eval_screen_coord(normal, view_dir, default_up)?;
        let repeats = self.repeats.max(ZEBRA_MIN_REPEATS);
        let phase = (s * ZEBRA_CYCLES_PER_REPEAT * repeats).rem_euclid(1.0);
        let duty = self.thickness.clamp(0.01, 0.99);
        Some(if phase < duty { 0.0 } else { 1.0 })
    }
}

/// Configuration for cylindrical Light Tunnel reflection evaluation (`VISUAL-ANALYSIS-MATH.md` §4.2).
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LightTunnelConfig {
    /// Number of evenly spaced strip lights around the tunnel cylinder (default `10`).
    pub band_count: usize,
    /// Fractional angular width of each bright strip in `(0.0, 1.0]` (default `0.200`).
    pub band_width: f64,
    /// Soft transition fringe width at each strip edge in `[0.0, 0.5]` (default `0.0`).
    pub band_fringe: f64,
    /// Light strip intensity multiplier (default `1.0`).
    pub intensity: f64,
    /// Strip tint RGBA colour (default white).
    pub color: [f32; 4],
    /// World-space cylinder axis direction (default `[1.0, 0.0, 0.0]`).
    pub tunnel_axis: [f64; 3],
}

impl Default for LightTunnelConfig {
    fn default() -> Self {
        Self {
            band_count: 10,
            band_width: 0.2,
            band_fringe: 0.0,
            intensity: 1.0,
            color: [1.0, 1.0, 1.0, 1.0],
            tunnel_axis: [1.0, 0.0, 0.0],
        }
    }
}

impl LightTunnelConfig {
    /// Evaluate Light Tunnel reflection strip intensity in `[0.0, 1.0]` (`VISUAL-ANALYSIS-MATH.md` §4.2).
    ///
    /// Example: `let v = LightTunnelConfig::default().eval_intensity([0.0, 0.0, 1.0], [0.0, 0.0, 1.0]);`
    pub fn eval_intensity(&self, normal: [f64; 3], view_dir: [f64; 3]) -> Option<f64> {
        let n_hat = vec3::normalize(normal, GEOM_EPS)?;
        let v_hat = vec3::normalize(view_dir, GEOM_EPS)?;
        let axis = vec3::normalize(self.tunnel_axis, GEOM_EPS)?;
        let ndotv = vec3::dot(n_hat, v_hat);
        let refl = vec3::normalize(vec3::sub(vec3::scale(n_hat, 2.0 * ndotv), v_hat), GEOM_EPS)?;
        let (u_hat, w_hat) = tunnel_plane_basis(axis);
        let psi = vec3::dot(refl, w_hat)
            .atan2(vec3::dot(refl, u_hat))
            .rem_euclid(TAU);
        let delta = TAU / (self.band_count.max(1) as f64);
        let dist = ((psi / delta).rem_euclid(1.0) - 0.5).abs();
        let half_w = 0.5 * self.band_width.clamp(0.0, 1.0);
        let fringe = self.band_fringe.clamp(0.0, 0.5);
        let strip = if dist <= half_w {
            1.0
        } else if fringe > GEOM_EPS && dist < half_w + fringe {
            let t = (dist - half_w) / fringe;
            1.0 - t * t * (3.0 - 2.0 * t)
        } else {
            0.0
        };
        Some((strip * self.intensity).clamp(0.0, 1.0))
    }

    /// Evaluate Light Tunnel RGBA colour for a surface `normal` and `view_dir`.
    ///
    /// Example: `let rgba = LightTunnelConfig::default().eval_rgba([0.0, 0.0, 1.0], [0.0, 0.0, 1.0]);`
    pub fn eval_rgba(&self, normal: [f64; 3], view_dir: [f64; 3]) -> Option<[f32; 4]> {
        let strip = self.eval_intensity(normal, view_dir)? as f32;
        let floor = 0.05_f32;
        let scale = (floor + (1.0 - floor) * strip).clamp(0.0, 1.0);
        Some([
            self.color[0] * scale,
            self.color[1] * scale,
            self.color[2] * scale,
            self.color[3],
        ])
    }
}

/// Configuration for `n · l` Isophote band evaluation (`VISUAL-ANALYSIS-MATH.md` §2.1).
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct IsophoteConfig {
    /// Fixed world-space light direction when `use_camera_view_vector` is `false` (default `(0, 0, 1)`).
    pub light_direction: [f64; 3],
    /// When `true`, substitute the active camera view vector `V` as the light direction.
    pub use_camera_view_vector: bool,
    /// Number of evenly spaced levels across `n · l ∈ [-1, 1]` (default `8`).
    pub count: usize,
    /// Band width as a fraction of the level spacing in `(0.0, 1.0]` (default `0.15`).
    pub thickness: f64,
    /// Edge softness in `[0.0, 1.0]` (`0.0` = hard box band, `1.0` = smooth triangular dip).
    pub sharpness: f64,
    /// Surface base RGBA colour between stripes (default light neutral).
    pub base_color: [f32; 4],
    /// Isophote stripe RGBA colour (default black).
    pub stripe_color: [f32; 4],
}

impl Default for IsophoteConfig {
    fn default() -> Self {
        Self {
            light_direction: [0.0, 0.0, 1.0],
            use_camera_view_vector: false,
            count: 8,
            thickness: 0.15,
            sharpness: 0.5,
            base_color: [0.92, 0.92, 0.92, 1.0],
            stripe_color: [0.02, 0.02, 0.02, 1.0],
        }
    }
}

impl IsophoteConfig {
    /// Evaluate Isophote band weight in `[0.0, 1.0]` (`1.0` = base colour, `0.0` = stripe centre).
    ///
    /// Example: `let intensity = IsophoteConfig::default().eval_intensity([0.0, 0.0, 1.0], [0.0, 0.0, 1.0]);`
    pub fn eval_intensity(&self, normal: [f64; 3], view_dir: [f64; 3]) -> Option<f64> {
        let n_hat = vec3::normalize(normal, GEOM_EPS)?;
        let raw_l = if self.use_camera_view_vector {
            view_dir
        } else {
            self.light_direction
        };
        let l_hat = vec3::normalize(raw_l, GEOM_EPS)?;
        let t = vec3::dot(n_hat, l_hat).clamp(-1.0, 1.0);
        let spacing = 2.0 / (self.count.max(1) as f64);
        let dist = (((t + 1.0) / spacing).rem_euclid(1.0) - 0.5).abs();
        let half_w = 0.5 * self.thickness.clamp(0.0, 1.0);
        let stripe_weight = if half_w <= GEOM_EPS || dist >= half_w {
            0.0
        } else {
            let softness = self.sharpness.clamp(0.0, 1.0);
            (1.0 - softness * (dist / half_w)).clamp(0.0, 1.0)
        };
        Some((1.0 - stripe_weight).clamp(0.0, 1.0))
    }

    /// Evaluate Isophote RGBA colour blending `base_color` and `stripe_color`.
    ///
    /// Example: `let rgba = IsophoteConfig::default().eval_rgba([0.0, 0.0, 1.0], [0.0, 0.0, 1.0]);`
    pub fn eval_rgba(&self, normal: [f64; 3], view_dir: [f64; 3]) -> Option<[f32; 4]> {
        let base_weight = self.eval_intensity(normal, view_dir)? as f32;
        let stripe_weight = 1.0 - base_weight;
        Some(std::array::from_fn(|i| {
            (self.base_color[i] * base_weight + self.stripe_color[i] * stripe_weight)
                .clamp(0.0, 1.0)
        }))
    }
}

fn camera_screen_basis(v_hat: [f64; 3], view_up: [f64; 3]) -> ([f64; 3], [f64; 3]) {
    let up_hint = vec3::normalize(view_up, GEOM_EPS).unwrap_or_else(|| default_camera_up(v_hat));
    let right = vec3::normalize(vec3::cross(up_hint, v_hat), GEOM_EPS).unwrap_or_else(|| {
        let fallback = if v_hat[0].abs() < 0.9 {
            [1.0, 0.0, 0.0]
        } else {
            [0.0, 1.0, 0.0]
        };
        vec3::normalize(vec3::cross(fallback, v_hat), GEOM_EPS).unwrap_or([1.0, 0.0, 0.0])
    });
    let up_eye = vec3::normalize(vec3::cross(v_hat, right), GEOM_EPS).unwrap_or([0.0, 1.0, 0.0]);
    (right, up_eye)
}

fn default_camera_up(view_dir: [f64; 3]) -> [f64; 3] {
    let v_hat = vec3::normalize(view_dir, GEOM_EPS).unwrap_or([0.0, 0.0, 1.0]);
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
    let w_hat = vec3::normalize(vec3::cross(axis, hint), GEOM_EPS).unwrap_or([0.0, 1.0, 0.0]);
    let u_hat = vec3::normalize(vec3::cross(w_hat, axis), GEOM_EPS).unwrap_or([0.0, 0.0, 1.0]);
    (u_hat, w_hat)
}
