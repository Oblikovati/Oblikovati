// SPDX-License-Identifier: GPL-2.0-only
//! Calibrated Class-A diagnostic shading evaluators backed by `oblikovati-foundation` plus
//! `NurbsSurfacePatch` grid and `SurfaceCurvatureSample` scalar helpers (`VISUAL-ANALYSIS-MATH.md`).

pub use super::shading_eval::{
    ClayAoConfig, DraftAngleConfig, DraftAngleSample, DraftClassification, OrientationConfig,
    eval_clay_ao_rgba, eval_draft_angle, eval_draft_angle_rgba, eval_draft_grid,
    eval_orientation_rgba,
};
use oblikovati_foundation::DiagnosticShader;
pub use oblikovati_foundation::{
    DiagnosticShaderMode, IsophoteConfig, LightTunnelConfig, ZebraColorScheme, ZebraDirection,
    ZebraShaderConfig,
};

use super::curvature::{SurfaceCurvatureSample, grid_param};
use crate::surfacing::primary_surfaces::NurbsSurfacePatch;
use crate::vec3;

pub const ZEBRA_HALF_STRIPES_PER_REPEAT: f64 = DiagnosticShader::ZEBRA_HALF_STRIPES_PER_REPEAT;

pub const fn zebra_band_rgba(is_dark: bool, scheme: ZebraColorScheme) -> [f32; 4] {
    DiagnosticShader::zebra_band_rgba(is_dark, scheme)
}

pub fn eval_zebra_screen_coord(
    normal: [f64; 3],
    view_dir: [f64; 3],
    view_up: [f64; 3],
    config: &ZebraShaderConfig,
) -> Option<f64> {
    DiagnosticShader::eval_zebra_screen_coord(normal, view_dir, view_up, config)
}

pub fn eval_zebra_screen_rgba(
    normal: [f64; 3],
    view_dir: [f64; 3],
    view_up: [f64; 3],
    config: &ZebraShaderConfig,
) -> Option<[f32; 4]> {
    DiagnosticShader::eval_zebra_screen_rgba(normal, view_dir, view_up, config)
}

pub fn eval_zebra_intensity(
    normal: [f64; 3],
    view_dir: [f64; 3],
    config: &ZebraShaderConfig,
) -> Option<f64> {
    DiagnosticShader::eval_zebra_intensity(normal, view_dir, config)
}

pub fn eval_light_tunnel_intensity(
    normal: [f64; 3],
    view_dir: [f64; 3],
    config: &LightTunnelConfig,
) -> Option<f64> {
    DiagnosticShader::eval_light_tunnel_intensity(normal, view_dir, config)
}

pub fn eval_light_tunnel_rgba(
    normal: [f64; 3],
    view_dir: [f64; 3],
    config: &LightTunnelConfig,
) -> Option<[f32; 4]> {
    DiagnosticShader::eval_light_tunnel_rgba(normal, view_dir, config)
}

pub fn eval_isophote_intensity(
    normal: [f64; 3],
    view_dir: [f64; 3],
    config: &IsophoteConfig,
) -> Option<f64> {
    DiagnosticShader::eval_isophote_intensity(normal, view_dir, config)
}

pub fn eval_isophote_rgba(
    normal: [f64; 3],
    view_dir: [f64; 3],
    config: &IsophoteConfig,
) -> Option<[f32; 4]> {
    DiagnosticShader::eval_isophote_rgba(normal, view_dir, config)
}

/// Evaluate Zebra stripe intensities across a uniform `nu x nv` parameter grid on `patch`.
pub fn eval_zebra_grid(
    patch: &NurbsSurfacePatch,
    nu: usize,
    nv: usize,
    view_dir: [f64; 3],
    config: &ZebraShaderConfig,
) -> Vec<Vec<Option<f64>>> {
    eval_patch_normal_grid(patch, nu, nv, |normal| {
        eval_zebra_intensity(normal, view_dir, config)
    })
}

/// Evaluate Isophote band intensities across a uniform `nu x nv` parameter grid on `patch`.
pub fn eval_isophote_grid(
    patch: &NurbsSurfacePatch,
    nu: usize,
    nv: usize,
    view_dir: [f64; 3],
    config: &IsophoteConfig,
) -> Vec<Vec<Option<f64>>> {
    eval_patch_normal_grid(patch, nu, nv, |normal| {
        eval_isophote_intensity(normal, view_dir, config)
    })
}

pub(super) fn eval_patch_normal_grid<T>(
    patch: &NurbsSurfacePatch,
    nu: usize,
    nv: usize,
    mut f: impl FnMut([f64; 3]) -> Option<T>,
) -> Vec<Vec<Option<T>>> {
    let (rows, cols) = (nu.max(1), nv.max(1));
    let (u_dom, v_dom) = (patch.u_domain(), patch.v_domain());
    (0..rows)
        .map(|iu| {
            eval_grid_row(
                patch,
                grid_param(u_dom.0, u_dom.1, iu, rows),
                v_dom,
                cols,
                &mut f,
            )
        })
        .collect()
}

fn eval_grid_row<T>(
    patch: &NurbsSurfacePatch,
    u: f64,
    (v_min, v_max): (f64, f64),
    cols: usize,
    f: &mut impl FnMut([f64; 3]) -> Option<T>,
) -> Vec<Option<T>> {
    (0..cols)
        .map(|iv| {
            patch
                .normal(u, grid_param(v_min, v_max, iv, cols))
                .and_then(&mut *f)
        })
        .collect()
}

/// Extract the scalar diagnostic value for a given `DiagnosticShaderMode` from a curvature sample.
pub fn eval_mode_scalar(
    sample: &SurfaceCurvatureSample,
    mode: DiagnosticShaderMode,
    view_dir: [f64; 3],
    zebra: &ZebraShaderConfig,
    isophote: &IsophoteConfig,
    draft: &DraftAngleConfig,
) -> Option<f64> {
    if let Some(curv) = curvature_mode_scalar(sample, mode) {
        return Some(curv);
    }
    shading_mode_scalar(sample.normal, mode, view_dir, zebra, isophote, draft)
}

fn curvature_mode_scalar(
    sample: &SurfaceCurvatureSample,
    mode: DiagnosticShaderMode,
) -> Option<f64> {
    match mode {
        DiagnosticShaderMode::GaussianCurvature => Some(sample.gaussian),
        DiagnosticShaderMode::MeanCurvature => Some(sample.mean),
        DiagnosticShaderMode::MinCurvature => Some(sample.kappa_min),
        DiagnosticShaderMode::MaxCurvature => Some(sample.kappa_max),
        _ => None,
    }
}

fn shading_mode_scalar(
    normal: [f64; 3],
    mode: DiagnosticShaderMode,
    view_dir: [f64; 3],
    zebra: &ZebraShaderConfig,
    isophote: &IsophoteConfig,
    draft: &DraftAngleConfig,
) -> Option<f64> {
    match mode {
        DiagnosticShaderMode::Zebra => eval_zebra_intensity(normal, view_dir, zebra),
        DiagnosticShaderMode::HighlightLines | DiagnosticShaderMode::LightTunnel => {
            eval_light_tunnel_intensity(normal, view_dir, &LightTunnelConfig::default())
        }
        DiagnosticShaderMode::Isophote => eval_isophote_intensity(normal, view_dir, isophote),
        DiagnosticShaderMode::DraftAngle => eval_draft_angle(normal, draft).map(|d| d.angle_deg),
        DiagnosticShaderMode::Orientation => orientation_cosine(normal, view_dir),
        DiagnosticShaderMode::ClayAo => clay_ao_red(normal, view_dir),
        _ => None,
    }
}

fn clay_ao_red(normal: [f64; 3], view_dir: [f64; 3]) -> Option<f64> {
    eval_clay_ao_rgba(normal, view_dir, None, &ClayAoConfig::default()).map(|c| f64::from(c[0]))
}

fn orientation_cosine(normal: [f64; 3], view_dir: [f64; 3]) -> Option<f64> {
    let n_hat = vec3::normalize(normal, DiagnosticShader::GEOM_EPS)?;
    let v_hat = vec3::normalize(view_dir, DiagnosticShader::GEOM_EPS)?;
    Some(vec3::dot(n_hat, v_hat))
}
