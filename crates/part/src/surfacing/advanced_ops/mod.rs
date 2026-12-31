// SPDX-License-Identifier: GPL-2.0-only
//! Class-A Surface tools: Set Planar and Constant/Variable Surface Offset
//! (Milestone M49 Step 6B-1, #4251, #4252, #4261).

mod offset_fit;
mod offset_trimmed;
pub mod planar_offset;
#[cfg(test)]
mod tests;

pub use offset_trimmed::{
    is_trimmed, offset_trimmed_sheet, refuse_trimmed_side, surface_parts, trimmed_face_sheet,
    with_trims_of,
};
pub use planar_offset::{offset_surface, set_planar};
