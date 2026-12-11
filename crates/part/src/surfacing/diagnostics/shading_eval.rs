// SPDX-License-Identifier: GPL-2.0-only
//! Calibrated Draft Angle (5-region Alias), Orientation, and Clay w/ AO diagnostic evaluators
//! (`VISUAL-ANALYSIS-MATH.md` §§5–7, Milestone M49 P3, #4255).

use super::curvature::grid_param;
use crate::surfacing::primary_surfaces::NurbsSurfacePatch;

pub use oblikovati_foundation::{
    ClayAoConfig, DraftAngleConfig, DraftAngleSample, DraftClassification, OrientationConfig,
};

/// Evaluate the molding/die draft angle (in degrees) and 5-region classification for `normal`.
///
/// Example: `let sample = eval_draft_angle([0.0, 0.0, 1.0], &DraftAngleConfig::default());`
pub fn eval_draft_angle(normal: [f64; 3], config: &DraftAngleConfig) -> Option<DraftAngleSample> {
    config.eval_angle(normal)
}

/// Evaluate the Alias draft-angle RGBA colour for a surface `normal`.
///
/// Example: `let rgba = eval_draft_angle_rgba([0.0, 0.0, 1.0], &DraftAngleConfig::default());`
pub fn eval_draft_angle_rgba(normal: [f64; 3], config: &DraftAngleConfig) -> Option<[f32; 4]> {
    config.eval_rgba(normal)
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
                    config.eval_angle(normal)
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
    config.eval_rgba(normal, view_dir)
}

/// Evaluate warm matte Clay w/ AO RGBA colour (`VISUAL-ANALYSIS-MATH.md` §5.1).
///
/// Example: `let rgba = eval_clay_ao_rgba([0.0, 0.0, 1.0], [0.0, 0.0, 1.0], None, &ClayAoConfig::default());`
pub fn eval_clay_ao_rgba(
    normal: [f64; 3],
    view_dir: [f64; 3],
    ao_factor: Option<f64>,
    config: &ClayAoConfig,
) -> Option<[f32; 4]> {
    config.eval_rgba(normal, view_dir, ao_factor)
}
