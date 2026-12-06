// SPDX-License-Identifier: GPL-2.0-only
use super::*;
use crate::model::DrawingBaseViewDefinition;
use oblikovati_api::types::BASE_VIEW_FRONT;

fn sample_drawing() -> DrawingDocument {
    let mut doc = DrawingDocument::new();
    doc.set_model_reference("part.opd").unwrap();
    doc.add_base_view_definition(
        0,
        DrawingBaseViewDefinition::new("VIEW1", BASE_VIEW_FRONT, 1.0, [140.0, 140.0]).unwrap(),
    )
    .unwrap();
    doc
}

#[test]
fn rectangular_crop_normalizes_and_toggles_cut_lines() {
    let mut doc = sample_drawing();
    doc.set_view_crop(
        0,
        "VIEW1",
        DrawingCropSpec {
            name: String::new(),
            boundary: DrawingCropBoundary::Rectangular {
                min_mm: [15.0, 20.0],
                max_mm: [-10.0, -5.0],
            },
            source_sketch: None,
            display_cut_lines: true,
        },
    )
    .unwrap();
    let crop = doc.sheets()[0].views[0].crop.as_ref().unwrap();
    assert_eq!(crop.name, "Crop");
    assert!(crop.display_cut_lines);
    assert_eq!(
        crop.boundary,
        DrawingCropBoundary::Rectangular {
            min_mm: [-10.0, -5.0],
            max_mm: [15.0, 20.0],
        }
    );
    doc.set_view_crop_cut_lines(0, "VIEW1", false).unwrap();
    assert!(
        !doc.sheets()[0].views[0]
            .crop
            .as_ref()
            .unwrap()
            .display_cut_lines
    );
    doc.remove_view_crop(0, "VIEW1").unwrap();
    assert!(doc.sheets()[0].views[0].crop.is_none());
}

#[test]
fn view_sketch_profile_detection_and_circular_crop_sync() {
    let mut doc = sample_drawing();
    let line = DrawingViewSketchEntity::Line {
        start_mm: [-10.0, 0.0],
        end_mm: [10.0, 0.0],
    };
    let open = doc
        .add_view_sketch(
            0,
            "VIEW1",
            DrawingViewSketchSpec {
                name: String::new(),
                entities: vec![line],
            },
        )
        .unwrap();
    assert_eq!(open, "Sketch1");
    assert!(!doc.sheets()[0].views[0].sketches[0].has_closed_profile());
    let circle = DrawingViewSketchEntity::Circle {
        center_mm: [0.0, 0.0],
        radius_mm: 12.0,
    };
    let closed = doc
        .add_view_sketch(
            0,
            "VIEW1",
            DrawingViewSketchSpec {
                name: String::new(),
                entities: vec![circle],
            },
        )
        .unwrap();
    assert_eq!(closed, "Sketch2");
    let boundary = doc.sheets()[0].views[0].sketches[1]
        .closed_crop_boundary()
        .unwrap();
    doc.set_view_crop(
        0,
        "VIEW1",
        DrawingCropSpec {
            name: String::new(),
            boundary,
            source_sketch: Some(closed.clone()),
            display_cut_lines: true,
        },
    )
    .unwrap();
    let updated = DrawingViewSketchEntity::Circle {
        center_mm: [2.0, 3.0],
        radius_mm: 18.0,
    };
    doc.update_view_sketch(0, "VIEW1", &closed, vec![updated])
        .unwrap();
    assert_eq!(
        doc.sheets()[0].views[0].crop.as_ref().unwrap().boundary,
        DrawingCropBoundary::Circular {
            center_mm: [2.0, 3.0],
            radius_mm: 18.0
        }
    );
}
