// SPDX-License-Identifier: GPL-2.0-only
//! Shared projection for drawing display and saved view presentation.
mod detail;
mod policy;
mod projection;
mod section;
mod shaded;
pub use detail::{
    clip_detail_lines, clip_detail_shaded, detail_extents_mm, detail_projection_view,
};
pub use policy::{DISPLAY_MESH, modelling_policy};
pub use projection::{DrawingProjectionService, project_evaluated_part, sample_projection};
pub use section::{SectionProjectionOutput, project_section_view};
pub use shaded::{ShadedDrawingTriangle, sample_shaded_triangles};
