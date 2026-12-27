// SPDX-License-Identifier: GPL-2.0-only
//! Class-A Surface tools: Set Planar and Constant/Variable Surface Offset
//! (Milestone M49 Step 6B-1, #4251, #4252, #4261).

pub mod planar_offset;
#[cfg(test)]
mod tests;

pub use planar_offset::{offset_surface, set_planar};
