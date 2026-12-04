// SPDX-License-Identifier: GPL-2.0-only
//! Calibrated Draft Angle (5-region Alias), Orientation, and Clay w/ AO diagnostic evaluators
//! (`VISUAL-ANALYSIS-MATH.md` §§5–7, Milestone M49 P3, #4255).

use super::curvature::grid_param;
use crate::surfacing::primary_surfaces::NurbsSurfacePatch;
use crate::vec3;
use serde::{Deserialize, Serialize};

const GEOM_EPS: f64 = 1e-12;

/// Configuration for 5-region molding/die Draft Angle analysis (`VISUAL-ANALYSIS-MATH.md` §6.1).
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DraftAngleConfig {
    /// Mould pull / die-draw direction vector (default `[0.0, 0.0, 1.0]`).
    pub pull_direction: [f64; 3],
    /// Minimum draft angle in degrees classified as `Positive` (default `+1.0°`).
    pub positive_threshold_deg: f64,
    /// Maximum negative draft angle in degrees classified as `Undercut` (default `-1.0°`).
    pub negative_threshold_deg: f64,
    /// Positive tolerance band width below `positive_threshold_deg` in degrees (default `0.0°`).
    pub positive_tolerance_deg: f64,
    /// Negative tolerance band width above `negative_threshold_deg` in degrees (default `0.0°`).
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
    /// Draft angle `>= positive_threshold_deg` (Alias blue).
    Positive,
    /// Draft angle in `[positive_threshold_deg - positive_tolerance_deg, positive_threshold_deg)` (Alias cyan).
    PositiveMarginal,
    /// Draft angle in the zero/parting band between negative and positive regions (Alias green).
    ZeroBand,
    /// Draft angle in `(negative_threshold_deg, negative_threshold_deg + negative_tolerance_deg]` (Alias yellow).
    NegativeMarginal,
    /// Draft angle `<= negative_threshold_deg` (Alias red).
    Undercut,
}

impl DraftClassification {
    /// Return the calibrated Alias RGBA colour for this draft region.
    ///
    /// Example: `let blue = DraftClassification::Positive.alias_rgba();`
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
    /// Draft angle in degrees in `[-90.0, 90.0]` (`0` = parallel to pull, `+90` = facing pull).
    pub angle_deg: f64,
    /// 5-region classification against the configured thresholds and tolerances.
    pub classification: DraftClassification,
}

/// Configuration for front/back Orientation shading (`VISUAL-ANALYSIS-MATH.md` §7).
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct OrientationConfig {
    /// Front-facing (`n · v >= 0`) RGBA colour (default Alias blue).
    pub front_color: [f32; 4],
    /// Back-facing (`n · v < 0`) RGBA colour (default Alias red).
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

/// Configuration for Clay with Ambient Occlusion shading (`VISUAL-ANALYSIS-MATH.md` §5.1).
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ClayAoConfig {
    /// Warm copper-brown clay base RGBA colour (measured peak ~RGB 160, 130, 106).
    pub base_color: [f32; 4],
    /// Silhouette ambient floor in `[0.0, 1.0]` (default `0.25`).
    pub ambient: f64,
    /// Occlusion darkening concentration in `[0.0, 1.0]` (default `0.300`).
    pub concentration: f64,
    /// Occlusion contrast exponent (default `1.000`).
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

/// Evaluate the molding/die draft angle (in degrees) and 5-region classification for `normal`.
///
/// Example: `let sample = eval_draft_angle([0.0, 0.0, 1.0], &DraftAngleConfig::default());`
pub fn eval_draft_angle(normal: [f64; 3], config: &DraftAngleConfig) -> Option<DraftAngleSample> {
    let n_hat = vec3::normalize(normal, GEOM_EPS)?;
    let pull_hat = vec3::normalize(config.pull_direction, GEOM_EPS)?;
    let angle_deg = vec3::dot(n_hat, pull_hat)
        .clamp(-1.0, 1.0)
        .asin()
        .to_degrees();
    let pos_tol = config.positive_tolerance_deg.max(0.0);
    let neg_tol = config.negative_tolerance_deg.max(0.0);
    let classification = if angle_deg >= config.positive_threshold_deg {
        DraftClassification::Positive
    } else if pos_tol > 0.0 && angle_deg >= config.positive_threshold_deg - pos_tol {
        DraftClassification::PositiveMarginal
    } else if angle_deg <= config.negative_threshold_deg {
        DraftClassification::Undercut
    } else if neg_tol > 0.0 && angle_deg <= config.negative_threshold_deg + neg_tol {
        DraftClassification::NegativeMarginal
    } else {
        DraftClassification::ZeroBand
    };
    Some(DraftAngleSample {
        angle_deg,
        classification,
    })
}

/// Evaluate the Alias draft-angle RGBA colour for a surface `normal`.
///
/// Example: `let rgba = eval_draft_angle_rgba([0.0, 0.0, 1.0], &DraftAngleConfig::default());`
pub fn eval_draft_angle_rgba(normal: [f64; 3], config: &DraftAngleConfig) -> Option<[f32; 4]> {
    eval_draft_angle(normal, config).map(|sample| sample.classification.alias_rgba())
}

/// Evaluate draft angle samples across a uniform `nu x nv` parameter grid on `patch`.
///
/// Example: `let grid = eval_draft_grid(&patch, 5, 5, &DraftAngleConfig::default());`
pub fn eval_draft_grid(
    patch: &NurbsSurfacePatch,
    nu: usize,
    nv: usize,
    config: &DraftAngleConfig,
) -> Vec<Vec<Option<DraftAngleSample>>> {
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
                    eval_draft_angle(normal, config)
                })
                .collect()
        })
        .collect()
}

/// Evaluate front/back surface orientation RGBA colour (`n · v >= 0` -> front, `< 0` -> back).
///
/// Example: `let rgba = eval_orientation_rgba([0.0, 0.0, 1.0], [0.0, 0.0, 1.0], &OrientationConfig::default());`
pub fn eval_orientation_rgba(
    normal: [f64; 3],
    view_dir: [f64; 3],
    config: &OrientationConfig,
) -> Option<[f32; 4]> {
    let n_hat = vec3::normalize(normal, GEOM_EPS)?;
    let v_hat = vec3::normalize(view_dir, GEOM_EPS)?;
    Some(if vec3::dot(n_hat, v_hat) >= 0.0 {
        config.front_color
    } else {
        config.back_color
    })
}

/// Evaluate warm matte Clay w/ AO RGBA colour (`VISUAL-ANALYSIS-MATH.md` §5.1).
///
/// Pass `ao_factor = None` to use a hemisphere sky-normal occlusion proxy (`0.5 + 0.5 * n_z`).
///
/// Example: `let rgba = eval_clay_ao_rgba([0.0, 0.0, 1.0], [0.0, 0.0, 1.0], None, &ClayAoConfig::default());`
pub fn eval_clay_ao_rgba(
    normal: [f64; 3],
    view_dir: [f64; 3],
    ao_factor: Option<f64>,
    config: &ClayAoConfig,
) -> Option<[f32; 4]> {
    let n_hat = vec3::normalize(normal, GEOM_EPS)?;
    let v_hat = vec3::normalize(view_dir, GEOM_EPS)?;
    let ndotv = vec3::dot(n_hat, v_hat).abs().clamp(0.0, 1.0);
    let ambient = config.ambient.clamp(0.0, 1.0);
    let lit = ambient + (1.0 - ambient) * ndotv;
    let ao = ao_factor
        .unwrap_or_else(|| 0.5 + 0.5 * n_hat[2].clamp(-1.0, 1.0))
        .clamp(0.0, 1.0);
    let occ = (1.0 - config.concentration.clamp(0.0, 1.0) * (1.0 - ao))
        .clamp(0.0, 1.0)
        .powf(config.contrast.max(0.01));
    let factor = (lit * occ).clamp(0.0, 1.0) as f32;
    Some([
        (config.base_color[0] * factor).clamp(0.0, 1.0),
        (config.base_color[1] * factor).clamp(0.0, 1.0),
        (config.base_color[2] * factor).clamp(0.0, 1.0),
        config.base_color[3],
    ])
}
