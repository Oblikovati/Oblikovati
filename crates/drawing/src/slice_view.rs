// SPDX-License-Identifier: GPL-2.0-only
//! Sheet-space slice-line geometry for drawing Slice operations.
use crate::model::{DrawingBaseViewDefinition, DrawingSliceSpec};

/// Sheet-space slice line authored on a related drawing view.
#[derive(Clone, Debug, PartialEq)]
pub struct SliceLineGeometry {
    pub slice_name: String,
    pub source_view: String,
    pub start_mm: [f64; 2],
    pub end_mm: [f64; 2],
    pub slice_whole_part: bool,
}

/// Build sheet-space slice-line segments for all authored Slice operations on a target view.
pub fn build_slice_lines(
    sheet_views: &[DrawingBaseViewDefinition],
    slices: &[DrawingSliceSpec],
) -> Vec<SliceLineGeometry> {
    slices
        .iter()
        .filter_map(|spec| {
            let source = sheet_views.iter().find(|v| v.name == spec.source_view)?;
            let [start, end] = spec.slice_line_mm;
            Some(SliceLineGeometry {
                slice_name: spec.name.clone(),
                source_view: spec.source_view.clone(),
                start_mm: [source.center_x_mm + start[0], source.center_y_mm + start[1]],
                end_mm: [source.center_x_mm + end[0], source.center_y_mm + end[1]],
                slice_whole_part: spec.slice_whole_part,
            })
        })
        .collect()
}

#[cfg(test)]
#[path = "slice_view_tests.rs"]
mod tests;
