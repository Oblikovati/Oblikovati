// SPDX-License-Identifier: GPL-2.0-only
//! Calibrated Draft Angle, Orientation, and Clay w/ AO diagnostic evaluators backed by
//! `oblikovati-foundation` plus `NurbsSurfacePatch` grid sampling (`VISUAL-ANALYSIS-MATH.md` §§5–7).

use oblikovati_foundation::DiagnosticShader;
pub use oblikovati_foundation::{
    ClayAoConfig, DraftAngleConfig, DraftAngleSample, DraftClassification, OrientationConfig,
};

use super::curvature::grid_param;
use crate::surfacing::primary_surfaces::NurbsSurfacePatch;

pub fn eval_draft_angle(normal: [f64; 3], config: &DraftAngleConfig) -> Option<DraftAngleSample> {
    DiagnosticShader::eval_draft_angle(normal, config)
}

pub fn eval_draft_angle_rgba(normal: [f64; 3], config: &DraftAngleConfig) -> Option<[f32; 4]> {
    DiagnosticShader::eval_draft_angle_rgba(normal, config)
}

pub fn eval_orientation_rgba(
    normal: [f64; 3],
    view_dir: [f64; 3],
    config: &OrientationConfig,
) -> Option<[f32; 4]> {
    DiagnosticShader::eval_orientation_rgba(normal, view_dir, config)
}

pub fn eval_clay_ao_rgba(
    normal: [f64; 3],
    view_dir: [f64; 3],
    ao_factor: Option<f64>,
    config: &ClayAoConfig,
) -> Option<[f32; 4]> {
    DiagnosticShader::eval_clay_ao_rgba(normal, view_dir, ao_factor, config)
}

/// Evaluate draft angle samples across a uniform `nu x nv` parameter grid on `patch`.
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
