// SPDX-License-Identifier: GPL-2.0-only
//! Calibrated Class-A diagnostic shading evaluators (`VISUAL-ANALYSIS-MATH.md`,
//! Milestone M49 P3, #4255): screen-space Horz/Vert Zebra, Light Tunnel reflections,
//! `n·l` Isophotes, 5-region Draft Angle, Orientation, and Clay with AO.

use super::curvature::{SurfaceCurvatureSample, grid_param};
pub use super::shading_eval::{
    ClayAoConfig, DraftAngleConfig, DraftAngleSample, DraftClassification, OrientationConfig,
    eval_clay_ao_rgba, eval_draft_angle, eval_draft_angle_rgba, eval_draft_grid,
    eval_orientation_rgba,
};
use crate::surfacing::primary_surfaces::NurbsSurfacePatch;
use crate::vec3;
use serde::{Deserialize, Serialize};
use std::f64::consts::TAU;

const GEOM_EPS: f64 = 1e-12;
/// Half-stripe frequency per unit screen-space normal component at `repeats = 1.0`
/// (`VISUAL-ANALYSIS-MATH.md` §4.1: `Δn ≈ 0.127` per pair -> `8` cycles = `16` half-stripes).
pub const ZEBRA_HALF_STRIPES_PER_REPEAT: f64 = 16.0;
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

/// Compute the screen-space normal stripe coordinate `s ∈ [-1, 1]` for Horz/Vert Zebra.
///
/// Example: `let s = eval_zebra_screen_coord([0.0, 1.0, 0.0], [0.0, 0.0, 1.0], [0.0, 1.0, 0.0], &ZebraShaderConfig::default());`
pub fn eval_zebra_screen_coord(
    normal: [f64; 3],
    view_dir: [f64; 3],
    view_up: [f64; 3],
    config: &ZebraShaderConfig,
) -> Option<f64> {
    let n_hat = vec3::normalize(normal, GEOM_EPS)?;
    let v_hat = vec3::normalize(view_dir, GEOM_EPS)?;
    let (right_eye, up_eye) = camera_screen_basis(v_hat, view_up);
    let (primary, secondary) = match config.direction {
        ZebraDirection::Horizontal => (up_eye, right_eye),
        ZebraDirection::Vertical => (right_eye, up_eye),
    };
    let (sin_r, cos_r) = config.rotation_rad.sin_cos();
    let axis = vec3::add(vec3::scale(primary, cos_r), vec3::scale(secondary, sin_r));
    Some(vec3::dot(n_hat, axis).clamp(-1.0, 1.0))
}

/// Evaluate screen-space Zebra stripe brightness (`0.0` dark band, `1.0` light band)
/// using `view_up` to orient horizontal/vertical screen stripes.
///
/// Example: `let rgba = eval_zebra_screen_rgba([0.0, 0.5, 0.866], [0.0, 0.0, 1.0], [0.0, 1.0, 0.0], &ZebraShaderConfig::default());`
pub fn eval_zebra_screen_rgba(
    normal: [f64; 3],
    view_dir: [f64; 3],
    view_up: [f64; 3],
    config: &ZebraShaderConfig,
) -> Option<[f32; 4]> {
    let s = eval_zebra_screen_coord(normal, view_dir, view_up, config)?;
    let repeats = config
        .repeats
        .max(crate::tolerances::GEOMETRIC_COINCIDENCE_TOL);
    let phase = (s * ZEBRA_CYCLES_PER_REPEAT * repeats).rem_euclid(1.0);
    let duty = config.thickness.clamp(0.01, 0.99);
    let is_dark = phase < duty;
    Some(zebra_band_rgba(is_dark, config.color_scheme))
}

/// Return the dark or light RGBA colour for a Zebra stripe.
///
/// Example: `let black = zebra_band_rgba(true, ZebraColorScheme::BlackWhite);`
pub const fn zebra_band_rgba(is_dark: bool, scheme: ZebraColorScheme) -> [f32; 4] {
    if is_dark {
        [0.002, 0.002, 0.002, 1.0]
    } else {
        match scheme {
            ZebraColorScheme::BlackWhite => [1.0, 1.0, 1.0, 1.0],
            ZebraColorScheme::RedBlack => [0.95, 0.08, 0.08, 1.0],
        }
    }
}

/// Evaluate Zebra stripe intensity in `[0.0, 1.0]` using a default camera-up basis.
///
/// Example: `let intensity = eval_zebra_intensity([0.0, 0.0, 1.0], [0.0, 0.0, 1.0], &ZebraShaderConfig::default());`
pub fn eval_zebra_intensity(
    normal: [f64; 3],
    view_dir: [f64; 3],
    config: &ZebraShaderConfig,
) -> Option<f64> {
    let default_up = default_camera_up(view_dir);
    let s = eval_zebra_screen_coord(normal, view_dir, default_up, config)?;
    let repeats = config
        .repeats
        .max(crate::tolerances::GEOMETRIC_COINCIDENCE_TOL);
    let phase = (s * ZEBRA_CYCLES_PER_REPEAT * repeats).rem_euclid(1.0);
    let duty = config.thickness.clamp(0.01, 0.99);
    Some(if phase < duty { 0.0 } else { 1.0 })
}

/// Evaluate Zebra stripe intensities across a uniform `nu x nv` parameter grid on `patch`.
///
/// Example: `let grid = eval_zebra_grid(&patch, 5, 5, [0.0, 0.0, 1.0], &ZebraShaderConfig::default());`
pub fn eval_zebra_grid(
    patch: &NurbsSurfacePatch,
    nu: usize,
    nv: usize,
    view_dir: [f64; 3],
    config: &ZebraShaderConfig,
) -> Vec<Vec<Option<f64>>> {
    let rows = nu.max(1);
    let cols = nv.max(1);
    let (u_min, u_max) = patch.u_domain();
    let (v_min, v_max) = patch.v_domain();
    (0..rows)
        .map(|iu| {
            let u = grid_param(u_min, u_max, iu, rows);
            (0..cols)
                .map(|iv| {
                    let v = grid_param(v_min, v_max, iv, cols);
                    let normal = patch.normal(u, v)?;
                    eval_zebra_intensity(normal, view_dir, config)
                })
                .collect()
        })
        .collect()
}

/// Evaluate Light Tunnel reflection strip intensity in `[0.0, 1.0]` (`VISUAL-ANALYSIS-MATH.md` §4.2).
///
/// Example: `let v = eval_light_tunnel_intensity([0.0, 0.0, 1.0], [0.0, 0.0, 1.0], &LightTunnelConfig::default());`
pub fn eval_light_tunnel_intensity(
    normal: [f64; 3],
    view_dir: [f64; 3],
    config: &LightTunnelConfig,
) -> Option<f64> {
    let n_hat = vec3::normalize(normal, GEOM_EPS)?;
    let v_hat = vec3::normalize(view_dir, GEOM_EPS)?;
    let axis = vec3::normalize(config.tunnel_axis, GEOM_EPS)?;
    // Reflected ray R = 2(N·V)N - V.
    let ndotv = vec3::dot(n_hat, v_hat);
    let refl = vec3::normalize(vec3::sub(vec3::scale(n_hat, 2.0 * ndotv), v_hat), GEOM_EPS)?;
    let (u_hat, w_hat) = tunnel_plane_basis(axis);
    let psi = vec3::dot(refl, w_hat)
        .atan2(vec3::dot(refl, u_hat))
        .rem_euclid(TAU);
    let n_bands = config.band_count.max(1) as f64;
    let delta = TAU / n_bands;
    let cell_phase = (psi / delta).rem_euclid(1.0);
    let dist = (cell_phase - 0.5).abs();
    let half_w = 0.5 * config.band_width.clamp(0.0, 1.0);
    let fringe = config.band_fringe.clamp(0.0, 0.5);
    let strip = if dist <= half_w {
        1.0
    } else if fringe > GEOM_EPS && dist < half_w + fringe {
        let t = (dist - half_w) / fringe;
        1.0 - t * t * (3.0 - 2.0 * t)
    } else {
        0.0
    };
    Some((strip * config.intensity).clamp(0.0, 1.0))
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
    let floor = 0.05_f32;
    let scale = (floor + (1.0 - floor) * strip).clamp(0.0, 1.0);
    Some([
        config.color[0] * scale,
        config.color[1] * scale,
        config.color[2] * scale,
        config.color[3],
    ])
}

/// Evaluate Isophote band weight in `[0.0, 1.0]` (`1.0` = base colour, `0.0` = stripe centre)
/// on evenly spaced levels of `n · l ∈ [-1, 1]` (`VISUAL-ANALYSIS-MATH.md` §2.1).
///
/// Example: `let intensity = eval_isophote_intensity([0.0, 0.0, 1.0], [0.0, 0.0, 1.0], &IsophoteConfig::default());`
pub fn eval_isophote_intensity(
    normal: [f64; 3],
    view_dir: [f64; 3],
    config: &IsophoteConfig,
) -> Option<f64> {
    let n_hat = vec3::normalize(normal, GEOM_EPS)?;
    let raw_l = if config.use_camera_view_vector {
        view_dir
    } else {
        config.light_direction
    };
    let l_hat = vec3::normalize(raw_l, GEOM_EPS)?;
    let t = vec3::dot(n_hat, l_hat).clamp(-1.0, 1.0);
    let n_levels = config.count.max(1) as f64;
    let spacing = 2.0 / n_levels;
    let cell = ((t + 1.0) / spacing).rem_euclid(1.0);
    let dist = (cell - 0.5).abs();
    let half_w = 0.5 * config.thickness.clamp(0.0, 1.0);
    let stripe_weight = if half_w <= GEOM_EPS || dist >= half_w {
        0.0
    } else {
        let softness = config.sharpness.clamp(0.0, 1.0);
        (1.0 - softness * (dist / half_w)).clamp(0.0, 1.0)
    };
    Some((1.0 - stripe_weight).clamp(0.0, 1.0))
}

/// Evaluate Isophote RGBA colour blending `base_color` and `stripe_color`.
///
/// Example: `let rgba = eval_isophote_rgba([0.0, 0.0, 1.0], [0.0, 0.0, 1.0], &IsophoteConfig::default());`
pub fn eval_isophote_rgba(
    normal: [f64; 3],
    view_dir: [f64; 3],
    config: &IsophoteConfig,
) -> Option<[f32; 4]> {
    let base_weight = eval_isophote_intensity(normal, view_dir, config)? as f32;
    let stripe_weight = 1.0 - base_weight;
    Some(std::array::from_fn(|i| {
        (config.base_color[i] * base_weight + config.stripe_color[i] * stripe_weight)
            .clamp(0.0, 1.0)
    }))
}

/// Evaluate Isophote band intensities across a uniform `nu x nv` parameter grid on `patch`.
///
/// Example: `let grid = eval_isophote_grid(&patch, 5, 5, [0.0, 0.0, 1.0], &IsophoteConfig::default());`
pub fn eval_isophote_grid(
    patch: &NurbsSurfacePatch,
    nu: usize,
    nv: usize,
    view_dir: [f64; 3],
    config: &IsophoteConfig,
) -> Vec<Vec<Option<f64>>> {
    let rows = nu.max(1);
    let cols = nv.max(1);
    let (u_min, u_max) = patch.u_domain();
    let (v_min, v_max) = patch.v_domain();
    (0..rows)
        .map(|iu| {
            let u = grid_param(u_min, u_max, iu, rows);
            (0..cols)
                .map(|iv| {
                    let v = grid_param(v_min, v_max, iv, cols);
                    let normal = patch.normal(u, v)?;
                    eval_isophote_intensity(normal, view_dir, config)
                })
                .collect()
        })
        .collect()
}

/// Extract the scalar diagnostic value for a given `DiagnosticShaderMode` from a curvature
/// sample and shader configurations.
///
/// Example: `let val = eval_mode_scalar(&sample, DiagnosticShaderMode::GaussianCurvature, [0.0, 0.0, 1.0], &ZebraShaderConfig::default(), &IsophoteConfig::default(), &DraftAngleConfig::default());`
pub fn eval_mode_scalar(
    sample: &SurfaceCurvatureSample,
    mode: DiagnosticShaderMode,
    view_dir: [f64; 3],
    zebra: &ZebraShaderConfig,
    isophote: &IsophoteConfig,
    draft: &DraftAngleConfig,
) -> Option<f64> {
    match mode {
        DiagnosticShaderMode::Zebra => eval_zebra_intensity(sample.normal, view_dir, zebra),
        DiagnosticShaderMode::HighlightLines | DiagnosticShaderMode::LightTunnel => {
            eval_light_tunnel_intensity(sample.normal, view_dir, &LightTunnelConfig::default())
        }
        DiagnosticShaderMode::Isophote => {
            eval_isophote_intensity(sample.normal, view_dir, isophote)
        }
        DiagnosticShaderMode::GaussianCurvature => Some(sample.gaussian),
        DiagnosticShaderMode::MeanCurvature => Some(sample.mean),
        DiagnosticShaderMode::MinCurvature => Some(sample.kappa_min),
        DiagnosticShaderMode::MaxCurvature => Some(sample.kappa_max),
        DiagnosticShaderMode::DraftAngle => {
            eval_draft_angle(sample.normal, draft).map(|d| d.angle_deg)
        }
        DiagnosticShaderMode::Orientation => {
            let n_hat = vec3::normalize(sample.normal, GEOM_EPS)?;
            let v_hat = vec3::normalize(view_dir, GEOM_EPS)?;
            Some(vec3::dot(n_hat, v_hat))
        }
        DiagnosticShaderMode::ClayAo => {
            let rgba = eval_clay_ao_rgba(sample.normal, view_dir, None, &ClayAoConfig::default())?;
            Some(f64::from(rgba[0]))
        }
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
