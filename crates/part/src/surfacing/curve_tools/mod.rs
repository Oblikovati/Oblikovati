// SPDX-License-Identifier: GPL-2.0-only
//! Missing P2/P3 curve editing and keypoint toolbox parity tools
//! (Milestone M49 Step 6B-2, #4250, #4254, #4261).

mod combine;
mod crossing;
mod cut_loops;
mod division;
pub mod edit;
pub mod fillet;
mod inflection;
pub mod keypoint_ext;
mod math;
pub(crate) mod reshape;
mod sample_fit;
mod stroke_fit;
mod tangent_line;

#[cfg(test)]
mod combine_tests;
#[cfg(test)]
mod crossing_tests;
#[cfg(test)]
mod cut_loops_tests;
#[cfg(test)]
mod division_tests;
#[cfg(test)]
mod sample_fit_tests;
#[cfg(test)]
mod stroke_fit_tests;
#[cfg(test)]
mod tangent_line_tests;
#[cfg(test)]
mod tests;

pub(crate) use division::{crossing_places, divisions};
use division::{places_between, settled_places};
pub(crate) use inflection::inflections;
pub(crate) use sample_fit::fit_through;
pub(crate) use stroke_fit::{StrokeFit, fit_stroke};

pub use combine::combine_projections;
pub use crossing::trim_curve_at_crossing;
pub use cut_loops::offset_without_loops;
pub(crate) use edit::plane_with_locked_ends;
pub(crate) use math::{
    GEOM_EPS, best_fit_plane, build_rational_arc, orthonormal_basis, plane_through, validate_point,
};

pub use edit::{planarize_curve, planarize_with_locked_ends, reverse_curve};
pub use fillet::{CurveFilletResult, conic_fillet, curve_fillet, require_fillet_plane};
pub use keypoint_ext::keypoint_join_curves;
pub use tangent_line::tangent_line;
