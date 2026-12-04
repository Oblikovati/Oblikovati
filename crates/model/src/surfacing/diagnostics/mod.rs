// SPDX-License-Identifier: GPL-2.0-only
//! Diagnostic shading, differential geometry, surface curvature, and curve curvature combs
//! for Class-A visual and numeric surface evaluation (Milestone M49 P3, #4255).

pub mod curvature;
pub mod curvature_ramp;
pub mod shading;
pub mod shading_eval;

#[cfg(test)]
mod calibrated_tests;
#[cfg(test)]
mod tests;

pub use curvature::{
    CurveCombSample, CurveCurvatureComb, FirstFundamentalForm, SecondFundamentalForm,
    SurfaceCurvatureSample, SurfaceDerivatives, eval_surface_curvature, eval_surface_derivatives,
    radius_of_curvature, sample_curve_curvature_comb, sample_surface_curvature_grid,
};
pub use curvature_ramp::{
    CURVATURE_BAND_COUNT, CURVATURE_MAX_HUE_DEG, CURVATURE_ZERO_HUE_DEG, CurvatureColorConfig,
    curvature_false_color_rgba, curvature_hue_deg, eval_curvature_color_rgba,
    gaussian_curvature_hue_deg, hsv_to_rgba, quantize_curvature_hue_deg,
};
pub use shading::{
    ClayAoConfig, DiagnosticShaderMode, DraftAngleConfig, DraftAngleSample, DraftClassification,
    IsophoteConfig, LightTunnelConfig, OrientationConfig, ZEBRA_HALF_STRIPES_PER_REPEAT,
    ZebraColorScheme, ZebraDirection, ZebraShaderConfig, eval_clay_ao_rgba, eval_draft_angle,
    eval_draft_angle_rgba, eval_draft_grid, eval_isophote_grid, eval_isophote_intensity,
    eval_isophote_rgba, eval_light_tunnel_intensity, eval_light_tunnel_rgba, eval_mode_scalar,
    eval_orientation_rgba, eval_zebra_grid, eval_zebra_intensity, eval_zebra_screen_coord,
    eval_zebra_screen_rgba, zebra_band_rgba,
};
