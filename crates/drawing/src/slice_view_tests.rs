// SPDX-License-Identifier: GPL-2.0-only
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
