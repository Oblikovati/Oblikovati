// SPDX-License-Identifier: GPL-2.0-only
use super::*;
use crate::model::{
    DrawingBreakSpec, DrawingCropSpec, DrawingViewSketchEntity, DrawingViewSketchSpec,
};
use oblikovati_api::types::BASE_VIEW_FRONT;

fn cropped() -> DrawingDocument {
    let mut doc = DrawingDocument::new();
    doc.set_model_reference("block.opd").unwrap();
    let view = DrawingBaseViewDefinition::new("Front", BASE_VIEW_FRONT, 1.0, [100.0, 100.0]);
    doc.add_base_view_definition(0, view.unwrap()).unwrap();
    let circle = DrawingViewSketchEntity::Circle {
        center_mm: [0.0; 2],
        radius_mm: 10.0,
    };
    let sketch = DrawingViewSketchSpec {
        name: String::new(),
        entities: vec![circle],
    };
    let boundary = sketch.closed_crop_boundary().unwrap();
    let name = doc.add_view_sketch(0, "Front", sketch).unwrap();
    let crop = DrawingCropSpec {
        name: String::new(),
        boundary,
        source_sketch: Some(name),
        display_cut_lines: true,
    };
    doc.set_view_crop(0, "Front", crop).unwrap();
    doc.add_view_break(0, "Front", DrawingBreakSpec::between(-8.0, 8.0))
        .unwrap();
    doc
}

fn names(doc: &DrawingDocument) -> Vec<String> {
    let items = items_of(&doc.sheets()[0].views[0]).into_iter();
    items.map(|item| item.name).collect()
}

#[test]
fn a_sketch_goes_only_after_the_item_that_uses_it() {
    let mut doc = cropped();
    assert_eq!(names(&doc), ["Break1", "Crop", "Sketch1"]);
    let refused = doc.remove_view_item(0, "Front", "Sketch1").unwrap_err();
    assert!(
        refused.to_string().contains("\"Crop\" uses it"),
        "{refused}"
    );
    doc.remove_view_item(0, "Front", "Crop").unwrap();
    doc.remove_view_item(0, "Front", "Sketch1").unwrap();
    assert_eq!(names(&doc), ["Break1"]);
}

#[test]
fn an_unknown_item_is_refused_with_the_known_names() {
    let refused = cropped()
        .remove_view_item(0, "Front", "Break9")
        .unwrap_err();
    assert!(refused.to_string().contains("Break1"), "{refused}");
}
