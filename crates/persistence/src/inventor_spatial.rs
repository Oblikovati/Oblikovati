// SPDX-License-Identifier: GPL-2.0-only
//! Transitional Strangler-Fig delegation to `oblikovati-part`.
pub use oblikovati_part::legacy::codec::{
    InventorSpatialLine, InventorSpatialPoint, InventorSpatialSketch,
    project_inventor_point_and_line_sketch, read_inventor_spatial_lines_and_points,
};
