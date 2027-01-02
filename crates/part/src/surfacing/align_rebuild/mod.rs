// SPDX-License-Identifier: GPL-2.0-only
//! Curve editing, surface continuity measurement & G0–G3 edge alignment,
//! and surface rebuild & fairing (Milestone M49 P2, #4254).

mod align_both;
mod align_direction;
mod align_locks;
mod align_options;
mod align_spread;
mod align_structure;
mod align_tangents;
mod attach;
mod attach_strip;
pub mod curve_edit;
pub(super) mod curve_math;
mod curve_refit;
mod refit_knots;
mod refit_solve;
pub(crate) use curve_math::{
    closest_point_distance, from_homogeneous, sample_curve_params_at_arc_fractions, to_homogeneous,
};
pub use curve_refit::{CurveRefit, RebuildType, SpanLimit};
pub(crate) use curve_refit::{MOST_SPANS, refit_curve};
pub(crate) use surface_align_refine::closest_param_on_curve_norm;
mod detach;
pub mod edge_continuity;
pub mod surface_align;
mod surface_align_helpers;
mod surface_align_refine;
pub mod surface_rebuild;
mod symmetry_align;
mod symmetry_align_curve;

#[cfg(test)]
mod tests;

pub use align_both::{AlignIntersection, align_sides};
pub use align_spread::{AlignSpread, aligned_part};
pub use align_structure::AlignStructure;
pub use align_tangents::{TangentLine, tangent_lines};
pub use attach::{AttachRecipe, attach_curves, attach_patches};
pub(crate) use curve_edit::fitted_curve;
pub use curve_edit::{
    detach_curve_at, elevate_curve_degree, fair_curve_with_tangent_lock, insert_curve_knot,
    offset_curve_planar, rebuild_curve,
};
pub use detach::{detach_curve, detach_patch};
pub use edge_continuity::{measure_part_of_edge, measure_surface_edge_continuity};
pub use surface_align::{
    AlignDirection, AlignModifyMode, AlignSurfaceOptions, align_surface_edge_with_options,
};
pub use surface_rebuild::{
    fair_surface_with_options, rebuild_surface, rebuild_surface_with_options,
};
pub use symmetry_align::{SymmetryAlign, align_to_mirror, measure_mirror_joint};
pub use symmetry_align_curve::{align_curve_to_mirror, measure_mirrored_end, nearest_end};
