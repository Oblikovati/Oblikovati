// SPDX-License-Identifier: GPL-2.0-only
use super::*;
use crate::model::{DrawingBaseViewDefinition, DrawingViewSketchEntity, DrawingViewSketchSpec};
use oblikovati_api::types::BASE_VIEW_FRONT;

fn sample_drawing_with_circle_sketch() -> (DrawingDocument, String) {
    let mut doc = DrawingDocument::new();
    doc.set_model_reference("part.opd").unwrap();
    doc.add_base_view_definition(
        0,
        DrawingBaseViewDefinition::new("VIEW1", BASE_VIEW_FRONT, 1.0, [140.0, 140.0]).unwrap(),
    )
    .unwrap();
    let sketch_name = doc
        .add_view_sketch(
            0,
            "VIEW1",
            DrawingViewSketchSpec {
                name: String::new(),
                entities: vec![DrawingViewSketchEntity::Circle {
                    center_mm: [0.0, 0.0],
                    radius_mm: 15.0,
                }],
            },
        )
        .unwrap();
    (doc, sketch_name)
}

#[test]
fn add_edit_and_remove_break_out_round_trips() {
    let (mut doc, sketch) = sample_drawing_with_circle_sketch();
    let name = doc
        .add_view_break_out(
            0,
            "VIEW1",
            DrawingBreakOutSpec {
                name: String::new(),
                boundary: DrawingCropBoundary::Circular {
                    center_mm: [0.0, 0.0],
                    radius_mm: 15.0,
                },
                source_sketch: sketch.clone(),
                depth_mode: DrawingBreakOutDepthMode::ThroughPart,
                depth_mm: 0.0,
                depth_point_mm: None,
                depth_view: None,
                depth_sketch: None,
                target_part: Some("VIEW1".into()),
                section_all_parts: false,
                components_within_section_cut: false,
            },
        )
        .unwrap();
    assert_eq!(name, "Break Out1");
    assert_eq!(doc.sheets()[0].views[0].break_outs.len(), 1);
    let changed = DrawingBreakOutSpec {
        depth_mode: DrawingBreakOutDepthMode::FromPoint,
        depth_mm: 5.0,
        depth_point_mm: Some([2.0, 3.0]),
        ..doc.sheets()[0].views[0].break_outs[0].clone()
    };
    doc.replace_view_break_out(0, "VIEW1", changed).unwrap();
    let edited = &doc.sheets()[0].views[0].break_outs[0];
    assert_eq!(edited.depth_mode, DrawingBreakOutDepthMode::FromPoint);
    assert_eq!(edited.depth_mm, 5.0);
    assert_eq!(edited.depth_point_mm, Some([2.0, 3.0]));
    doc.remove_view_break_out(0, "VIEW1", &name).unwrap();
    assert!(doc.sheets()[0].views[0].break_outs.is_empty());
}
