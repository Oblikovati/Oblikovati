// SPDX-License-Identifier: GPL-2.0-only
use super::*;
use crate::model::{DrawingViewSketchEntity, DrawingViewSketchSpec};
use oblikovati_api::types::{BASE_VIEW_FRONT, BASE_VIEW_TOP};

fn sample_related_views_with_line_sketch() -> (DrawingDocument, String) {
    let mut doc = DrawingDocument::new();
    doc.set_model_reference("part.opd").unwrap();
    doc.add_base_view_definition(
        0,
        DrawingBaseViewDefinition::new("VIEW1", BASE_VIEW_FRONT, 1.0, [140.0, 120.0]).unwrap(),
    )
    .unwrap();
    doc.add_base_view_definition(
        0,
        DrawingBaseViewDefinition::new_projected(
            "VIEW2",
            "VIEW1",
            BASE_VIEW_TOP,
            1.0,
            [140.0, 210.0],
        )
        .unwrap(),
    )
    .unwrap();
    let sketch_name = doc
        .add_view_sketch(
            0,
            "VIEW2",
            DrawingViewSketchSpec {
                name: String::new(),
                entities: vec![DrawingViewSketchEntity::Line {
                    start_mm: [-20.0, 0.0],
                    end_mm: [20.0, 0.0],
                }],
            },
        )
        .unwrap();
    (doc, sketch_name)
}

#[test]
fn add_edit_and_remove_slice_round_trips() {
    let (mut doc, sketch) = sample_related_views_with_line_sketch();
    let name = doc
        .add_view_slice(
            0,
            "VIEW1",
            DrawingSliceSpec {
                name: String::new(),
                source_view: "VIEW2".into(),
                source_sketch: sketch,
                slice_line_mm: [[-20.0, 0.0], [20.0, 0.0]],
                slice_whole_part: false,
            },
        )
        .unwrap();
    assert_eq!(name, "Slice1");
    assert_eq!(doc.sheets()[0].views[0].slices.len(), 1);
    let changed = DrawingSliceSpec {
        slice_whole_part: true,
        ..doc.sheets()[0].views[0].slices[0].clone()
    };
    doc.replace_view_slice(0, "VIEW1", changed).unwrap();
    let moved = vec![DrawingViewSketchEntity::Line {
        start_mm: [-20.0, 4.0],
        end_mm: [20.0, 4.0],
    }];
    doc.update_view_sketch(0, "VIEW2", "Sketch1", moved)
        .unwrap();
    let line = doc.sheets()[0].views[0].slices[0].slice_line_mm;
    assert_eq!(
        line,
        [[-20.0, 4.0], [20.0, 4.0]],
        "the slice follows its sketch"
    );
    assert!(doc.sheets()[0].views[0].slices[0].slice_whole_part);
    doc.remove_view_slice(0, "VIEW1", &name).unwrap();
    assert!(doc.sheets()[0].views[0].slices.is_empty());
}

#[test]
fn rejects_slice_from_same_view_or_zero_length_line() {
    let (mut doc, sketch) = sample_related_views_with_line_sketch();
    let err = doc
        .add_view_slice(
            0,
            "VIEW2",
            DrawingSliceSpec {
                name: String::new(),
                source_view: "VIEW2".into(),
                source_sketch: sketch.clone(),
                slice_line_mm: [[-20.0, 0.0], [20.0, 0.0]],
                slice_whole_part: false,
            },
        )
        .unwrap_err();
    assert!(err.0.contains("related"));
    let err = doc
        .add_view_slice(
            0,
            "VIEW1",
            DrawingSliceSpec {
                name: String::new(),
                source_view: "VIEW2".into(),
                source_sketch: sketch,
                slice_line_mm: [[5.0, 5.0], [5.0, 5.0]],
                slice_whole_part: false,
            },
        )
        .unwrap_err();
    assert!(err.0.contains("non-zero"));
}
