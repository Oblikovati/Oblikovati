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

pub use oblikovati_foundation::{
    DiagnosticShaderMode, IsophoteConfig, LightTunnelConfig, ZebraColorScheme, ZebraDirection,
    ZebraShaderConfig,
};

const GEOM_EPS: f64 = 1e-12; // tol:parametric
/// Half-stripe frequency per unit screen-space normal component at `repeats = 1.0`.
pub const ZEBRA_HALF_STRIPES_PER_REPEAT: f64 = ZebraShaderConfig::HALF_STRIPES_PER_REPEAT;

/// Compute the screen-space normal stripe coordinate `s ∈ [-1, 1]` for Horz/Vert Zebra.
///
/// Example: `let s = eval_zebra_screen_coord([0.0, 1.0, 0.0], [0.0, 0.0, 1.0], [0.0, 1.0, 0.0], &ZebraShaderConfig::default());`
pub fn eval_zebra_screen_coord(
    normal: [f64; 3],
    view_dir: [f64; 3],
    view_up: [f64; 3],
    config: &ZebraShaderConfig,
) -> Option<f64> {
    config.eval_screen_coord(normal, view_dir, view_up)
}

/// Evaluate screen-space Zebra stripe RGBA using `view_up` to orient horizontal/vertical stripes.
///
/// Example: `let rgba = eval_zebra_screen_rgba([0.0, 0.5, 0.866], [0.0, 0.0, 1.0], [0.0, 1.0, 0.0], &ZebraShaderConfig::default());`
pub fn eval_zebra_screen_rgba(
    normal: [f64; 3],
    view_dir: [f64; 3],
    view_up: [f64; 3],
    config: &ZebraShaderConfig,
) -> Option<[f32; 4]> {
    config.eval_screen_rgba(normal, view_dir, view_up)
}

/// Return the dark or light RGBA colour for a Zebra stripe.
///
/// Example: `let black = zebra_band_rgba(true, ZebraColorScheme::BlackWhite);`
pub const fn zebra_band_rgba(is_dark: bool, scheme: ZebraColorScheme) -> [f32; 4] {
    scheme.band_rgba(is_dark)
}

/// Evaluate Zebra stripe intensity in `[0.0, 1.0]` using a default camera-up basis.
///
/// Example: `let intensity = eval_zebra_intensity([0.0, 0.0, 1.0], [0.0, 0.0, 1.0], &ZebraShaderConfig::default());`
pub fn eval_zebra_intensity(
    normal: [f64; 3],
    view_dir: [f64; 3],
    config: &ZebraShaderConfig,
) -> Option<f64> {
    config.eval_intensity(normal, view_dir)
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
                    config.eval_intensity(normal, view_dir)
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
    config.eval_intensity(normal, view_dir)
}

/// Evaluate Light Tunnel RGBA colour for a surface `normal` and `view_dir`.
///
/// Example: `let rgba = eval_light_tunnel_rgba([0.0, 0.0, 1.0], [0.0, 0.0, 1.0], &LightTunnelConfig::default());`
pub fn eval_light_tunnel_rgba(
    normal: [f64; 3],
    view_dir: [f64; 3],
    config: &LightTunnelConfig,
) -> Option<[f32; 4]> {
    config.eval_rgba(normal, view_dir)
}

/// Evaluate Isophote band weight in `[0.0, 1.0]` (`1.0` = base colour, `0.0` = stripe centre).
///
/// Example: `let intensity = eval_isophote_intensity([0.0, 0.0, 1.0], [0.0, 0.0, 1.0], &IsophoteConfig::default());`
pub fn eval_isophote_intensity(
    normal: [f64; 3],
    view_dir: [f64; 3],
    config: &IsophoteConfig,
) -> Option<f64> {
    config.eval_intensity(normal, view_dir)
}

/// Evaluate Isophote RGBA colour blending `base_color` and `stripe_color`.
///
/// Example: `let rgba = eval_isophote_rgba([0.0, 0.0, 1.0], [0.0, 0.0, 1.0], &IsophoteConfig::default());`
pub fn eval_isophote_rgba(
    normal: [f64; 3],
    view_dir: [f64; 3],
    config: &IsophoteConfig,
) -> Option<[f32; 4]> {
    config.eval_rgba(normal, view_dir)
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
                    config.eval_intensity(normal, view_dir)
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
        DiagnosticShaderMode::Zebra => zebra.eval_intensity(sample.normal, view_dir),
        DiagnosticShaderMode::HighlightLines | DiagnosticShaderMode::LightTunnel => {
            LightTunnelConfig::default().eval_intensity(sample.normal, view_dir)
        }
        DiagnosticShaderMode::Isophote => isophote.eval_intensity(sample.normal, view_dir),
        DiagnosticShaderMode::GaussianCurvature => Some(sample.gaussian),
        DiagnosticShaderMode::MeanCurvature => Some(sample.mean),
        DiagnosticShaderMode::MinCurvature => Some(sample.kappa_min),
        DiagnosticShaderMode::MaxCurvature => Some(sample.kappa_max),
        DiagnosticShaderMode::DraftAngle => draft.eval_angle(sample.normal).map(|d| d.angle_deg),
        DiagnosticShaderMode::Orientation => {
            let n_hat = vec3::normalize(sample.normal, GEOM_EPS)?;
            let v_hat = vec3::normalize(view_dir, GEOM_EPS)?;
            Some(vec3::dot(n_hat, v_hat))
        }
        DiagnosticShaderMode::ClayAo => {
            let rgba = ClayAoConfig::default().eval_rgba(sample.normal, view_dir, None)?;
            Some(f64::from(rgba[0]))
        }
    }
}
