// SPDX-License-Identifier: GPL-2.0-only
//! Missing P2/P3 curve editing and keypoint toolbox parity tools
//! (Milestone M49 Step 6B-2, #4250, #4254, #4261).

pub mod edit;
pub mod fillet;
pub mod keypoint_ext;
mod math;

#[cfg(test)]
mod tests;

pub(crate) use math::plane_through;

pub use edit::{
    CurveFilletResult, CurveFitReport, break_curve_at_inflections, combine_curves, curve_fillet,
    fit_curve_to_points, planarize_curve, project_tangent, reverse_curve, stretch_curve,
};
pub use keypoint_ext::{
    keypoint_arc_tangent, keypoint_break_curve, keypoint_join_curves,
    keypoint_line_tangent_to_circle, keypoint_rectangle,
};
