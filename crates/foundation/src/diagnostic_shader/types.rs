// SPDX-License-Identifier: GPL-2.0-only
//! Shared diagnostic shader modes, calibrated parameter structs, and band helpers
//! (`VISUAL-ANALYSIS-MATH.md`, #4255 / #4304).

use serde::{Deserialize, Serialize};

/// Half-stripe frequency per unit screen-space normal component at `repeats = 1.0`.
pub const ZEBRA_HALF_STRIPES_PER_REPEAT: f64 = 16.0;
/// Full black+white cycle frequency per unit normal component (`8.0 * repeats`).
pub const ZEBRA_CYCLES_PER_REPEAT: f64 = ZEBRA_HALF_STRIPES_PER_REPEAT * 0.5;

/// Diagnostic visualization mode for Class-A surface quality evaluation.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum DiagnosticShaderMode {
    Zebra,
    HighlightLines,
    LightTunnel,
    Isophote,
    GaussianCurvature,
    MeanCurvature,
    MinCurvature,
    MaxCurvature,
    DraftAngle,
    Orientation,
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
    #[default]
    BlackWhite,
    RedBlack,
}

/// Orientation of screen-space Zebra stripes.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum ZebraDirection {
    #[default]
    Horizontal,
    Vertical,
}

/// Configuration for screen-space Horz/Vert Zebra evaluation (`VISUAL-ANALYSIS-MATH.md` §4.1).
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ZebraShaderConfig {
    pub repeats: f64,
    pub color_scheme: ZebraColorScheme,
    pub direction: ZebraDirection,
    pub thickness: f64,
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
    pub band_count: usize,
    pub band_width: f64,
    pub band_fringe: f64,
    pub intensity: f64,
    pub color: [f32; 4],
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
    pub light_direction: [f64; 3],
    pub use_camera_view_vector: bool,
    pub count: usize,
    pub thickness: f64,
    pub sharpness: f64,
    pub base_color: [f32; 4],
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

/// Configuration for 5-region molding/die Draft Angle analysis (`VISUAL-ANALYSIS-MATH.md` §6.1).
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DraftAngleConfig {
    pub pull_direction: [f64; 3],
    pub positive_threshold_deg: f64,
    pub negative_threshold_deg: f64,
    pub positive_tolerance_deg: f64,
    pub negative_tolerance_deg: f64,
}

impl Default for DraftAngleConfig {
    fn default() -> Self {
        Self {
            pull_direction: [0.0, 0.0, 1.0],
            positive_threshold_deg: 1.0,
            negative_threshold_deg: -1.0,
            positive_tolerance_deg: 0.0,
            negative_tolerance_deg: 0.0,
        }
    }
}

/// 5-region draft angle manufacturability classification relative to a pull direction.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum DraftClassification {
    Positive,
    PositiveMarginal,
    ZeroBand,
    NegativeMarginal,
    Undercut,
}

impl DraftClassification {
    /// Return the calibrated Alias RGBA colour for this draft region.
    ///
    /// Example: `assert_eq!(DraftClassification::Positive.alias_rgba()[3], 1.0);`
    pub const fn alias_rgba(self) -> [f32; 4] {
        match self {
            Self::Positive => [0.12, 0.38, 0.92, 1.0],
            Self::PositiveMarginal => [0.10, 0.82, 0.90, 1.0],
            Self::ZeroBand => [0.16, 0.78, 0.28, 1.0],
            Self::NegativeMarginal => [0.95, 0.86, 0.14, 1.0],
            Self::Undercut => [0.90, 0.14, 0.14, 1.0],
        }
    }
}

/// Evaluated draft angle (in degrees) and its 5-region manufacturability classification.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DraftAngleSample {
    pub angle_deg: f64,
    pub classification: DraftClassification,
}

/// Configuration for calibrated curvature false-colour evaluation.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CurvatureColorConfig {
    pub color_scale: f64,
    pub use_bands: bool,
    pub min_radius_limit: Option<f64>,
    pub max_radius_limit: Option<f64>,
    /// The curvatures with the first and the last color. Without it the color follows `color_scale`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub value_range: Option<[f64; 2]>,
}

impl Default for CurvatureColorConfig {
    fn default() -> Self {
        Self {
            color_scale: 1.0,
            use_bands: false,
            min_radius_limit: None,
            max_radius_limit: None,
            value_range: None,
        }
    }
}

/// Configuration for front/back Orientation shading (`VISUAL-ANALYSIS-MATH.md` §7).
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct OrientationConfig {
    pub front_color: [f32; 4],
    pub back_color: [f32; 4],
}

impl Default for OrientationConfig {
    fn default() -> Self {
        Self {
            front_color: [0.18, 0.45, 0.92, 1.0],
            back_color: [0.88, 0.18, 0.18, 1.0],
        }
    }
}

/// Configuration for matte Clay with Ambient Occlusion shading (`VISUAL-ANALYSIS-MATH.md` §5.1).
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ClayAoConfig {
    pub base_color: [f32; 4],
    pub ambient: f64,
    pub concentration: f64,
    pub contrast: f64,
}

impl Default for ClayAoConfig {
    fn default() -> Self {
        Self {
            base_color: [160.0 / 255.0, 130.0 / 255.0, 106.0 / 255.0, 1.0],
            ambient: 0.25,
            concentration: 0.3,
            contrast: 1.0,
        }
    }
}

/// Return the dark or light RGBA colour for a Zebra stripe.
///
/// Example: `assert_eq!(zebra_band_rgba(false, ZebraColorScheme::BlackWhite), [1.0, 1.0, 1.0, 1.0]);`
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
