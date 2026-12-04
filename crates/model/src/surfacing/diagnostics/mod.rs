// SPDX-License-Identifier: GPL-2.0-only
//! Diagnostic shading, differential geometry, surface curvature, and curve curvature combs
//! for Class-A visual and numeric surface evaluation (Milestone M49 P3, #4255).

pub mod curvature;
pub mod shading;

#[cfg(test)]
mod tests;

pub use curvature::{
    CurveCombSample, CurveCurvatureComb, FirstFundamentalForm, SecondFundamentalForm,
    SurfaceCurvatureSample, SurfaceDerivatives, eval_surface_curvature, eval_surface_derivatives,
    radius_of_curvature, sample_curve_curvature_comb, sample_surface_curvature_grid,
};
pub use shading::{
    DiagnosticShaderMode, DraftAngleConfig, DraftAngleSample, DraftClassification, IsophoteConfig,
    ZebraShaderConfig, curvature_false_color_rgba, eval_draft_angle, eval_draft_grid,
    eval_isophote_grid, eval_isophote_intensity, eval_mode_scalar, eval_zebra_grid,
    eval_zebra_intensity,
};
