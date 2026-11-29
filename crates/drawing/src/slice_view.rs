// SPDX-License-Identifier: GPL-2.0-only
//! Sheet-space slice-line geometry for drawing Slice operations.
use oblikovati_model::drawing::{DrawingBaseViewDefinition, DrawingSliceSpec};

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
mod tests {
    use super::*;
    use oblikovati_api::types::{BASE_VIEW_FRONT, BASE_VIEW_TOP};

    #[test]
    fn builds_sheet_space_slice_lines_from_related_view() {
        let base =
            DrawingBaseViewDefinition::new("VIEW1", BASE_VIEW_FRONT, 1.0, [100.0, 100.0]).unwrap();
        let top = DrawingBaseViewDefinition::new_projected(
            "VIEW2",
            "VIEW1",
            BASE_VIEW_TOP,
            1.0,
            [100.0, 190.0],
        )
        .unwrap();
        let spec = DrawingSliceSpec {
            name: "Slice1".into(),
            source_view: "VIEW2".into(),
            source_sketch: "Sketch1".into(),
            slice_line_mm: [[-15.0, 2.0], [15.0, 2.0]],
            slice_whole_part: true,
        };
        let lines = build_slice_lines(&[base, top], &[spec]);
        assert_eq!(lines.len(), 1);
        assert_eq!(lines[0].slice_name, "Slice1");
        assert_eq!(lines[0].source_view, "VIEW2");
        assert_eq!(lines[0].start_mm, [85.0, 192.0]);
        assert_eq!(lines[0].end_mm, [115.0, 192.0]);
        assert!(lines[0].slice_whole_part);
    }
}
