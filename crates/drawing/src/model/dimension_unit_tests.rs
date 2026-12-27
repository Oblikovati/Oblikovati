// SPDX-License-Identifier: GPL-2.0-only
//! The length unit of a drawing is the unit of its default dimension style (#4434).

use super::{DrawingDimensionStyle, DrawingDocument};
use crate::DrawingRecipe;

#[test]
fn the_unit_reaches_the_default_style_and_the_saved_recipe() {
    let mut drawing = DrawingDocument::new();
    assert!(
        !serde_json::to_string(drawing.recipe())
            .unwrap()
            .contains("lengthUnit")
    );
    drawing.set_length_unit("in").unwrap();
    assert_eq!(
        drawing.resolve_dimension_style(None).linear_unit.suffix(),
        "in"
    );
    let saved = serde_json::to_string(drawing.recipe()).unwrap();
    let recipe: DrawingRecipe = serde_json::from_str(&saved).unwrap();
    assert_eq!(
        DrawingDocument::from_recipe(recipe).unwrap().length_unit(),
        "in"
    );

    let own = DrawingDimensionStyle::for_standard(drawing.recipe().standard);
    drawing.save_dimension_style(own.clone()).unwrap();
    let kept = drawing
        .dimension_styles()
        .into_iter()
        .find(|style| style.name == own.name);
    assert_eq!(kept.unwrap().linear_unit, own.linear_unit);
}
