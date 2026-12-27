// SPDX-License-Identifier: GPL-2.0-only
//! The recipe codec of the drawing commands keeps each number of the drawing (#4399).

use super::drawing_recipe_codec;
use crate::model::{DrawingAnnotationDefinition, DrawingRecipe, DrawingSheetRecipe};

fn recipe_with_a_note() -> DrawingRecipe {
    let mut sheet = DrawingSheetRecipe::a3_landscape("Sheet:1");
    sheet.annotations.push(DrawingAnnotationDefinition::Note {
        name: "Note1".into(),
        x_mm: 12.5,
        y_mm: 1.0 / 3.0,
        leader_x_mm: 0.0,
        leader_y_mm: 1e-7,
        text: "5".into(),
        characteristic: None,
        material_removal: None,
    });
    DrawingRecipe {
        model_reference: "Größe \"A\"\n.opd".into(),
        standard: Default::default(),
        active_sheet: 0,
        sheets: vec![sheet],
        sheet_formats: Vec::new(),
        dimension_styles: Vec::new(),
        length_unit: None,
    }
}

/// `oblikovati-api` turns on `arbitrary_precision` of serde_json. A number of a type with a
/// `kind` tag then comes as a map, and the direct decode of the JSON text refused it.
#[test]
fn a_recipe_with_an_annotation_comes_back_from_its_own_bytes() {
    let codec = drawing_recipe_codec();
    let recipe = recipe_with_a_note();
    let bytes = (codec.encode)(&recipe).unwrap();
    assert_eq!((codec.decode)(&bytes).unwrap(), recipe);
}

#[test]
fn bytes_that_are_not_a_recipe_are_refused_by_name() {
    let refused = (drawing_recipe_codec().decode)(b"{\"sheets\": 3}").unwrap_err();
    assert!(
        refused.to_string().contains("drawingRecipe.decode"),
        "{refused}"
    );
}
