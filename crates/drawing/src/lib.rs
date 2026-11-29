// SPDX-License-Identifier: GPL-2.0-only
//! Shared projection for drawing display and saved view presentation.
mod break_out;
mod break_view;
mod crop_view;
mod detail;
mod policy;
mod projection;
mod section;
mod shaded;
mod slice_view;
pub use break_out::{BreakOutBoundaryGeometry, build_break_out_boundaries};
pub use break_view::{BreakBoundaryLines, apply_view_breaks, build_break_boundary_polyline};
pub use crop_view::{CropBoundaryGeometry, apply_view_crop, build_crop_boundary_polyline};
pub use detail::{
    clip_detail_lines, clip_detail_shaded, detail_extents_mm, detail_projection_view,
};
pub use policy::{DISPLAY_MESH, modelling_policy};
pub use projection::{DrawingProjectionService, project_evaluated_part, sample_projection};
pub use section::{SectionProjectionOutput, project_section_view};
pub use shaded::{ShadedDrawingTriangle, sample_shaded_triangles};
pub use slice_view::{SliceLineGeometry, build_slice_lines};
