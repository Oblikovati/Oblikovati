// SPDX-License-Identifier: GPL-2.0-only
//! Class-A Surface tools: Set Planar and Constant/Variable Surface Offset
//! (Milestone M49 Step 6B-1, #4251, #4252, #4261).

mod offset_edges;
mod offset_fit;
mod offset_recipe;
mod offset_trimmed;
mod planar_boundary;
mod planar_loops;
pub mod planar_offset;
#[cfg(test)]
mod tests;

pub(crate) use offset_recipe::{LEAST_SPAN_CM, TRIMMED_SOURCE};
pub use offset_recipe::{OffsetMode, OffsetRecipe};
pub use offset_trimmed::{
    is_trimmed, offset_trimmed_sheet, refuse_trimmed_side, surface_parts, trimmed_face_sheet,
    with_trims_of,
};
pub(crate) use planar_boundary::require_planar;
pub(crate) use planar_loops::{closed_loops, is_closed_curve};
pub use planar_offset::{offset_surface, set_planar};
