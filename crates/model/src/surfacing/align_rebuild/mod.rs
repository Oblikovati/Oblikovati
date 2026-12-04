// SPDX-License-Identifier: GPL-2.0-only
//! Curve editing, surface continuity measurement & G0–G3 edge alignment,
//! and surface rebuild, detach & fairing (Milestone M49 P2, #4254).

pub mod curve_edit;
mod curve_math;
pub mod surface_align;
pub mod surface_rebuild;

#[cfg(test)]
mod tests;

pub use curve_edit::{
    CurveRebuildResult, detach_curve_at, elevate_curve_degree, fair_curve,
    fair_curve_with_tangent_lock, insert_curve_knot, offset_curve_planar, rebuild_curve,
};
pub use surface_align::{
    SurfaceEdgeContinuityReport, align_surface_edge, measure_surface_edge_continuity,
};
pub use surface_rebuild::{
    SurfaceRebuildResult, detach_surface, fair_surface, fair_surface_with_options, rebuild_surface,
    surface_bending_energy,
};
