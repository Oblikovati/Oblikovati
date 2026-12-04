// SPDX-License-Identifier: GPL-2.0-only
//! Class-A diagnostic shading evaluators: Zebra reflection stripes, Isophote illumination
//! bands, Draft angle classification, and normalized false-color curvature ramps
//! (Milestone M49 P3, #4255).

use super::curvature::{SurfaceCurvatureSample, grid_param};
use crate::surfacing::primary_surfaces::NurbsSurfacePatch;
use crate::vec3;
use serde::{Deserialize, Serialize};

const GEOM_EPS: f64 = 1e-12;

/// Diagnostic visualization mode for Class-A surface quality evaluation.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum DiagnosticShaderMode {
    /// Reflection-line zebra stripe evaluation.
    Zebra,
    /// Virtual linear light-tube highlight line evaluation.
    HighlightLines,
    /// View-independent constant-illumination isophote bands.
    Isophote,
    /// Gaussian curvature `K` false-color map.
    GaussianCurvature,
    /// Mean curvature `H` false-color map.
    MeanCurvature,
    /// Minimum principal curvature `kappa_min` false-color map.
    MinCurvature,
    /// Maximum principal curvature `kappa_max` false-color map.
    MaxCurvature,
    /// Molding/die draft angle classification and false-color map.
    DraftAngle,
}

/// Configuration for Zebra reflection stripe evaluation.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ZebraShaderConfig {
    /// Number of stripe cycles across the reflection hemisphere (must be `> 0`).
    pub stripe_count: f64,
    /// Reference stripe-plane normal direction in world coordinates.
    pub direction: [f64; 3],
    /// In-plane rotation of the stripe bands in radians.
    pub rotation_rad: f64,
    /// Stripe edge sharpness (`0.0` = smooth sinusoid, higher = sharper black/white bands).
    pub sharpness: f64,
}

impl Default for ZebraShaderConfig {
    fn default() -> Self {
        Self {
            stripe_count: 12.0,
            direction: [0.0, 0.0, 1.0],
            rotation_rad: 0.0,
            sharpness: 4.0,
        }
    }
}

/// Configuration for molding/die draft angle analysis.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DraftAngleConfig {
    /// Pull / die-draw direction vector.
    pub pull_direction: [f64; 3],
    /// Minimum draft angle in degrees classified as `DraftClassification::Positive`.
    pub positive_threshold_deg: f64,
    /// Draft angle threshold in degrees below which a face is `DraftClassification::Undercut`.
    pub negative_threshold_deg: f64,
}

impl Default for DraftAngleConfig {
    fn default() -> Self {
        Self {
            pull_direction: [0.0, 0.0, 1.0],
            positive_threshold_deg: 3.0,
            negative_threshold_deg: 0.0,
        }
    }
}

/// Draft angle manufacturability classification relative to a pull direction.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum DraftClassification {
    /// Draft angle meets or exceeds `positive_threshold_deg`.
    Positive,
    /// Draft angle lies between `negative_threshold_deg` and `positive_threshold_deg`.
    Marginal,
    /// Draft angle falls strictly below `negative_threshold_deg` (die-lock / undercut).
    Undercut,
}

/// Evaluated draft angle (in degrees) and its manufacturability classification.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DraftAngleSample {
    /// Draft angle in degrees in `[-90.0, 90.0]` (`0` = parallel to pull, `+90` = facing pull).
    pub angle_deg: f64,
    /// Classification against the configured positive and negative thresholds.
    pub classification: DraftClassification,
}

/// Configuration for view-independent Isophote band evaluation.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct IsophoteConfig {
    /// Directional light vector for illumination angle `acos(N . L)`.
    pub light_direction: [f64; 3],
    /// Number of isophote bands across `[0, pi]`.
    pub bands: f64,
    /// Band edge sharpness (`0.0` = smooth cosine, higher = sharper contours).
    pub sharpness: f64,
}

impl Default for IsophoteConfig {
    fn default() -> Self {
        Self {
            light_direction: [0.0, 0.0, 1.0],
            bands: 10.0,
            sharpness: 2.0,
        }
    }
}

/// Evaluate Zebra reflection stripe intensity in `[0.0, 1.0]` for a surface `normal`
/// and `view_dir` (pointing from the surface toward the viewer).
/// Returns `None` if `normal`, `view_dir`, or `config.direction` is degenerate.
///
/// Example: `let intensity = eval_zebra_intensity([0.0, 0.0, 1.0], [0.0, 0.0, 1.0], &ZebraShaderConfig::default());`
pub fn eval_zebra_intensity(
    normal: [f64; 3],
    view_dir: [f64; 3],
    config: &ZebraShaderConfig,
) -> Option<f64> {
    let n_hat = vec3::normalize(normal, GEOM_EPS)?;
    let v_hat = vec3::normalize(view_dir, GEOM_EPS)?;
    let d_hat = vec3::normalize(config.direction, GEOM_EPS)?;

    // Reflection vector R = 2 (N . V) N - V.
    let ndotv = vec3::dot(n_hat, v_hat);
    let refl = vec3::normalize(vec3::sub(vec3::scale(n_hat, 2.0 * ndotv), v_hat), GEOM_EPS)?;

    // Rotate stripe reference axis by `rotation_rad` in a deterministic orthogonal plane.
    let ortho = orthogonal_unit(d_hat);
    let (sin_r, cos_r) = config.rotation_rad.sin_cos();
    let stripe_axis = vec3::add(vec3::scale(d_hat, cos_r), vec3::scale(ortho, sin_r));

    let angle = vec3::dot(refl, stripe_axis).clamp(-1.0, 1.0).asin();
    let cycles = config.stripe_count.max(0.0);
    let wave = (cycles * angle).sin();
    Some(shape_stripe_wave(wave, config.sharpness))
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

/// Evaluate the molding/die draft angle (in degrees) and classification for a surface `normal`.
/// Returns `None` if `normal` or `config.pull_direction` is degenerate.
///
/// Example: `let sample = eval_draft_angle([0.0, 0.0, 1.0], &DraftAngleConfig::default());`
pub fn eval_draft_angle(normal: [f64; 3], config: &DraftAngleConfig) -> Option<DraftAngleSample> {
    let n_hat = vec3::normalize(normal, GEOM_EPS)?;
    let pull_hat = vec3::normalize(config.pull_direction, GEOM_EPS)?;
    let angle_deg = vec3::dot(n_hat, pull_hat)
        .clamp(-1.0, 1.0)
        .asin()
        .to_degrees();
    let classification = if angle_deg < config.negative_threshold_deg {
        DraftClassification::Undercut
    } else if angle_deg < config.positive_threshold_deg {
        DraftClassification::Marginal
    } else {
        DraftClassification::Positive
    };
    Some(DraftAngleSample {
        angle_deg,
        classification,
    })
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

/// Evaluate view-independent Isophote illumination band intensity in `[0.0, 1.0]`.
/// Returns `None` if `normal` or `config.light_direction` is degenerate.
///
/// Example: `let intensity = eval_isophote_intensity([0.0, 0.0, 1.0], &IsophoteConfig::default());`
pub fn eval_isophote_intensity(normal: [f64; 3], config: &IsophoteConfig) -> Option<f64> {
    let n_hat = vec3::normalize(normal, GEOM_EPS)?;
    let l_hat = vec3::normalize(config.light_direction, GEOM_EPS)?;
    let angle = vec3::dot(n_hat, l_hat).clamp(-1.0, 1.0).acos();
    let bands = config.bands.max(0.0);
    let wave = (bands * angle).cos();
    Some(shape_stripe_wave(wave, config.sharpness))
}

/// Evaluate Isophote band intensities across a uniform `nu x nv` parameter grid on `patch`.
///
/// Example: `let grid = eval_isophote_grid(&patch, 5, 5, &IsophoteConfig::default());`
pub fn eval_isophote_grid(
    patch: &NurbsSurfacePatch,
    nu: usize,
    nv: usize,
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
                    eval_isophote_intensity(normal, config)
                })
                .collect()
        })
        .collect()
}

/// Map a scalar curvature (or diagnostic) `value` in `[min_val, max_val]` to a normalized
/// false-color RGBA tuple (`Blue -> Cyan -> Green -> Yellow -> Red`, alpha `1.0`).
///
/// Example: `let rgba = curvature_false_color_rgba(0.0, -1.0, 1.0);`
pub fn curvature_false_color_rgba(value: f64, min_val: f64, max_val: f64) -> [f32; 4] {
    let span = max_val - min_val;
    let t = if !value.is_finite() || !span.is_finite() || span.abs() <= GEOM_EPS {
        0.5
    } else {
        ((value - min_val) / span).clamp(0.0, 1.0)
    };
    let (r, g, b) = if t < 0.25 {
        let u = t / 0.25;
        (0.0, u, 1.0)
    } else if t < 0.5 {
        let u = (t - 0.25) / 0.25;
        (0.0, 1.0, 1.0 - u)
    } else if t < 0.75 {
        let u = (t - 0.5) / 0.25;
        (u, 1.0, 0.0)
    } else {
        let u = (t - 0.75) / 0.25;
        (1.0, 1.0 - u, 0.0)
    };
    [r as f32, g as f32, b as f32, 1.0]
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
        DiagnosticShaderMode::Zebra | DiagnosticShaderMode::HighlightLines => {
            eval_zebra_intensity(sample.normal, view_dir, zebra)
        }
        DiagnosticShaderMode::Isophote => eval_isophote_intensity(sample.normal, isophote),
        DiagnosticShaderMode::GaussianCurvature => Some(sample.gaussian),
        DiagnosticShaderMode::MeanCurvature => Some(sample.mean),
        DiagnosticShaderMode::MinCurvature => Some(sample.kappa_min),
        DiagnosticShaderMode::MaxCurvature => Some(sample.kappa_max),
        DiagnosticShaderMode::DraftAngle => {
            eval_draft_angle(sample.normal, draft).map(|d| d.angle_deg)
        }
    }
}

fn shape_stripe_wave(wave: f64, sharpness: f64) -> f64 {
    let k = sharpness.max(0.0);
    let shaped = if k <= 1e-6 {
        wave
    } else {
        let denom = k.tanh();
        if denom.abs() > GEOM_EPS {
            (k * wave).tanh() / denom
        } else {
            wave
        }
    };
    (0.5 + 0.5 * shaped).clamp(0.0, 1.0)
}

fn orthogonal_unit(dir: [f64; 3]) -> [f64; 3] {
    let candidate = if dir[0].abs() < 0.9 {
        [1.0, 0.0, 0.0]
    } else {
        [0.0, 1.0, 0.0]
    };
    vec3::normalize(vec3::cross(dir, candidate), GEOM_EPS).unwrap_or([0.0, 0.0, 1.0])
}
