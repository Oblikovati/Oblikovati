// SPDX-License-Identifier: GPL-2.0-only
//! Missing high-priority Class-A Surface tools: Set Planar, Constant/Variable Surface Offset,
//! Multi-Surface Draft, Bridge Fillet, Ball Corner, Planarize Hull, and NURBS-to-Bézier
//! decomposition (Milestone M49 Step 6B-1, #4251, #4252, #4261).

pub mod blends_bezier;
pub mod planar_offset;
#[cfg(test)]
mod tests;

pub use blends_bezier::{ball_corner, bridge_fillet, nurbs_to_bezier_patches, planarize_hull};
pub use planar_offset::{multi_surface_draft, offset_surface, set_planar, variable_offset_surface};
