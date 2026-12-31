// SPDX-License-Identifier: GPL-2.0-only
use super::super::{SpatialSketch, SpatialSketchRecipe};
use crate::{DocumentSketches, SketchEntityId};
use oblikovati_api::types::SketchEntityFormat;
use serde_json::json;

/// The lines 10 and 11 from the point 1.
fn open_sketch() -> DocumentSketches {
    let recipe = json!({
        "id": 1, "name": null, "visible": true, "editing": true,
        "points": [
            {"id": 1, "position": [0.0, 0.0, 0.0]}, {"id": 2, "position": [2.0, 0.0, 0.0]},
            {"id": 3, "position": [0.0, 0.0, 2.0]}
        ],
        "lines": [{"id": 10, "endpoints": [1, 2]}, {"id": 11, "endpoints": [1, 3]}]
    });
    let recipe: SpatialSketchRecipe = serde_json::from_value(recipe).expect("an old recipe");
    let mut sketches = DocumentSketches::default();
    let sketch = SpatialSketch::from_recipe(&recipe).expect("sketch");
    sketches.add_spatial(sketch).expect("new sketch");
    sketches
}

fn weight(sketches: &DocumentSketches, id: u64) -> Option<f64> {
    let format = sketches.spatial_sketches()[0].curve_format(SketchEntityId(id));
    format.map(|format| format.line_weight)
}

fn thick(format: &mut SketchEntityFormat) {
    format.line_weight = 0.5;
}

#[test]
fn a_format_stays_in_the_file_and_the_default_leaves_no_entry() {
    let mut sketches = open_sketch();
    let old = serde_json::to_string(&sketches.spatial_sketches()[0].recipe()).expect("text");
    assert!(!old.contains("curve_formats"), "an old file stays equal");
    sketches
        .format_spatial_curves(&[11, 10], thick)
        .expect("format");
    let saved = serde_json::to_string(&sketches.spatial_sketches()[0].recipe()).expect("text");
    let read: SpatialSketchRecipe = serde_json::from_str(&saved).expect("recipe");
    assert_eq!(read.curve_formats[0].curve, SketchEntityId(10));
    let read = SpatialSketch::from_recipe(&read).expect("sketch");
    assert_eq!(&read, &sketches.spatial_sketches()[0]);
    let reset = |format: &mut SketchEntityFormat| *format = SketchEntityFormat::default();
    sketches
        .format_spatial_curves(&[10], reset)
        .expect("default");
    assert_eq!(
        (weight(&sketches, 10), weight(&sketches, 11)),
        (None, Some(0.5))
    );
}

#[test]
fn only_a_curve_takes_a_format() {
    let mut sketches = open_sketch();
    let refused = sketches.format_spatial_curves(&[10, 1], thick);
    assert!(
        refused
            .expect_err("a point")
            .to_string()
            .contains("entity 1")
    );
    assert_eq!(weight(&sketches, 10), None, "no curve changes");
}

#[test]
fn the_format_of_a_deleted_curve_goes_with_it() {
    let mut sketches = open_sketch();
    sketches
        .format_spatial_curves(&[10, 11], thick)
        .expect("format");
    sketches
        .delete_spatial_entities(&[10].into())
        .expect("deleted");
    assert_eq!(sketches.spatial_sketches()[0].curve_formats().len(), 1);
    assert_eq!(weight(&sketches, 11), Some(0.5));
}
