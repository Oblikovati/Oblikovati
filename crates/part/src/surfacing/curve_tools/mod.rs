// SPDX-License-Identifier: GPL-2.0-only
//! Missing P2/P3 curve editing and keypoint toolbox parity tools
//! (Milestone M49 Step 6B-2, #4250, #4254, #4261).

pub mod edit;
pub mod fillet;
pub mod keypoint_ext;
mod math;

#[cfg(test)]
mod tests;

pub(crate) use edit::plane_with_locked_ends;
pub(crate) use math::{
    GEOM_EPS, best_fit_plane, build_rational_arc, orthonormal_basis, plane_through, validate_point,
};

pub use edit::{planarize_curve, planarize_with_locked_ends, reverse_curve};
pub use fillet::{CurveFilletResult, conic_fillet, curve_fillet, require_fillet_plane};
pub use keypoint_ext::keypoint_join_curves;
