// SPDX-License-Identifier: GPL-2.0-only
//! Calibrated Draft Angle, Orientation, and Clay w/ AO diagnostic evaluators backed by
//! `oblikovati-foundation` plus `NurbsSurfacePatch` grid sampling (`VISUAL-ANALYSIS-MATH.md` §§5–7).

use oblikovati_foundation::DiagnosticShader;
pub use oblikovati_foundation::{
    ClayAoConfig, DraftAngleConfig, DraftAngleSample, DraftClassification, OrientationConfig,
};

use crate::surfacing::primary_surfaces::NurbsSurfacePatch;

/// Evaluate the molding/die draft angle (in degrees) and 5-region classification for `normal`.
///
/// Example: `let sample = eval_draft_angle([0.0, 0.0, 1.0], &DraftAngleConfig::default());`
pub fn eval_draft_angle(normal: [f64; 3], config: &DraftAngleConfig) -> Option<DraftAngleSample> {
    DiagnosticShader::eval_draft_angle(normal, config)
}

/// Evaluate the Alias draft-angle RGBA colour for a surface `normal`.
///
/// Example: `let rgba = eval_draft_angle_rgba([0.0, 0.0, 1.0], &DraftAngleConfig::default());`
pub fn eval_draft_angle_rgba(normal: [f64; 3], config: &DraftAngleConfig) -> Option<[f32; 4]> {
    DiagnosticShader::eval_draft_angle_rgba(normal, config)
}

/// Evaluate front/back surface orientation RGBA colour (`n · v >= 0` -> front, `< 0` -> back).
///
/// Example: `let rgba = eval_orientation_rgba([0.0, 0.0, 1.0], [0.0, 0.0, 1.0], &OrientationConfig::default());`
pub fn eval_orientation_rgba(
    normal: [f64; 3],
    view_dir: [f64; 3],
    config: &OrientationConfig,
) -> Option<[f32; 4]> {
    DiagnosticShader::eval_orientation_rgba(normal, view_dir, config)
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
    DiagnosticShader::eval_clay_ao_rgba(normal, view_dir, ao_factor, config)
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
    super::shading::eval_patch_normal_grid(patch, nu, nv, |normal| eval_draft_angle(normal, config))
}
