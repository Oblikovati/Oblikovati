// SPDX-License-Identifier: GPL-2.0-only
//! Local viewport diagnostic shading modes and calibrated parameter structs decoupled from
//! `oblikovati-model` (`VISUAL-ANALYSIS-MATH.md`, #4255 / #4304).

/// Viewport diagnostic visualization mode for Class-A surface quality evaluation.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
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

/// Colour scheme for screen-space Horz/Vert Zebra stripes.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum ZebraColorScheme {
    #[default]
    BlackWhite,
    RedBlack,
}

/// Orientation of screen-space Zebra stripes.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum ZebraDirection {
    #[default]
    Horizontal,
    Vertical,
}

/// Configuration for screen-space Horz/Vert Zebra evaluation.
#[derive(Clone, Copy, Debug, PartialEq)]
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

/// Configuration for cylindrical Light Tunnel reflection evaluation.
#[derive(Clone, Copy, Debug, PartialEq)]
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

/// Configuration for `n · l` Isophote band evaluation.
#[derive(Clone, Copy, Debug, PartialEq)]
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

/// Configuration for 5-region molding/die Draft Angle analysis.
#[derive(Clone, Copy, Debug, PartialEq)]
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
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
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
    /// # Example
    /// ```
    /// use oblikovati_viewport::DraftClassification;
    /// assert_eq!(DraftClassification::Positive.alias_rgba()[3], 1.0);
    /// ```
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

/// Configuration for calibrated curvature false-colour evaluation.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CurvatureColorConfig {
    pub color_scale: f64,
    pub use_bands: bool,
    pub min_radius_limit: Option<f64>,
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

/// Configuration for front/back Orientation shading.
#[derive(Clone, Copy, Debug, PartialEq)]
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

/// Configuration for matte Clay with Ambient Occlusion shading.
#[derive(Clone, Copy, Debug, PartialEq)]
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
/// # Example
/// ```
/// use oblikovati_viewport::{ZebraColorScheme, zebra_band_rgba};
/// assert_eq!(zebra_band_rgba(false, ZebraColorScheme::BlackWhite), [1.0, 1.0, 1.0, 1.0]);
/// ```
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
