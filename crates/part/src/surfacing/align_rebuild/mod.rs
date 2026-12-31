// SPDX-License-Identifier: GPL-2.0-only
//! Curve editing, surface continuity measurement & G0–G3 edge alignment,
//! and surface rebuild & fairing (Milestone M49 P2, #4254).

mod align_locks;
mod attach;
mod attach_strip;
pub mod curve_edit;
pub(super) mod curve_math;
pub(crate) use curve_math::closest_point_distance;
mod detach;
pub mod surface_align;
mod surface_align_helpers;
mod surface_align_refine;
pub mod surface_rebuild;
mod symmetry_align;

#[cfg(test)]
mod tests;

pub use attach::{AttachRecipe, attach_curves, attach_patches};
pub use curve_edit::{
    detach_curve_at, elevate_curve_degree, fair_curve_with_tangent_lock, insert_curve_knot,
    offset_curve_planar, rebuild_curve,
};
pub use detach::{detach_curve, detach_patch};
pub use surface_align::{
    AlignModifyMode, AlignSurfaceOptions, align_surface_edge_with_options,
    measure_surface_edge_continuity,
};
pub use surface_rebuild::{
    fair_surface_with_options, rebuild_surface, rebuild_surface_with_options,
};
pub use symmetry_align::{SymmetryAlign, align_to_mirror, measure_mirror_joint};
