// SPDX-License-Identifier: GPL-2.0-only
use super::*;
use crate::tests::model_compat::document_sketch::SketchBlockInstance;
use oblikovati_api::types::{Color, OVERRIDE_COLOR_SOURCE};

fn color(r: u8, g: u8, b: u8) -> Color {
    Color {
        r,
        g,
        b,
        opacity: 1.0,
        source: OVERRIDE_COLOR_SOURCE,
    }
}
fn placed_block() -> DocumentSketches {
    let mut sketches = document();
    let sketch = DocumentSketchId(1);
    sketches
        .capture_block_definition("Rib", sketch, &[SketchEntityId(4)])
        .unwrap();
    let instance = SketchBlockInstance::new(SketchEntityId(20), "Rib", [1.0; 2], 0.0, 1.0).unwrap();
    sketches.insert_block_instance(sketch, instance).unwrap();
    sketches
}
#[test]
fn independent_colors_round_trip_and_clear_without_changing_old_recipes() {
    let mut sketches = placed_block();
    let original = sketches.clone();
    let cyan = color(0, 255, 255);
    let red = color(255, 0, 0);
    sketches
        .set_block_definition_color("Rib", Some(cyan.clone()))
        .unwrap();
    sketches
        .set_block_instance_color(DocumentSketchId(1), SketchEntityId(20), Some(red.clone()))
        .unwrap();
    let recipe = sketches.recipe();
    assert_eq!(recipe.version, 16);
    let bytes = serde_json::to_vec(&recipe).unwrap();
    let restored = DocumentSketches::from_recipe(&serde_json::from_slice(&bytes).unwrap()).unwrap();
    assert!(restored.same_recipe(&sketches));
    assert_eq!(restored.block_definitions()[0].color(), Some(&cyan));
    assert_eq!(
        restored.get(DocumentSketchId(1)).unwrap().block_instances()[0].color(),
        Some(&red)
    );
    let mut legacy = recipe;
    legacy.version = 15;
    assert!(DocumentSketches::from_recipe(&legacy).is_err());
    sketches.set_block_definition_color("Rib", None).unwrap();
    sketches
        .set_block_instance_color(DocumentSketchId(1), SketchEntityId(20), None)
        .unwrap();
    assert!(sketches.same_recipe(&original));
    assert_eq!(sketches.recipe().version, 11);
}
#[test]
fn invalid_color_or_identity_never_changes_the_document() {
    let mut sketches = placed_block();
    let before = sketches.clone();
    let mut bad = color(0, 255, 255);
    bad.opacity = f64::NAN;
    assert!(
        sketches
            .set_block_definition_color("Rib", Some(bad))
            .is_err()
    );
    assert!(
        sketches
            .set_block_definition_color("missing", None)
            .is_err()
    );
    assert!(
        sketches
            .set_block_instance_color(DocumentSketchId(1), SketchEntityId(99), None)
            .is_err()
    );
    assert!(sketches.same_recipe(&before));
}

#[test]
fn the_line_of_an_instance_is_its_own_or_the_one_of_its_definition() {
    let mut sketches = placed_block();
    let shown = |sketches: &DocumentSketches| {
        let sketch = sketches.get(DocumentSketchId(1)).unwrap();
        sketches.shown_instance_line(&sketch.block_instances()[0])
    };
    assert_eq!(shown(&sketches), (None, None));
    let dashed = Some("dashed".to_owned());
    sketches
        .set_block_definition_style("Rib", None, dashed, Some(0.61), None)
        .unwrap();
    assert_eq!(shown(&sketches), (Some("Dashed".into()), Some(0.61)));
    let target = (DocumentSketchId(1), SketchEntityId(20));
    let own = (Some("Dotted".to_owned()), Some(1.19), Some(0.0));
    sketches
        .set_block_instance_style(target, Some(color(255, 128, 64)), own)
        .unwrap();
    assert_eq!(shown(&sketches), (Some("Dotted".into()), Some(1.19)));
    let sketch = sketches.get(DocumentSketchId(1)).unwrap();
    assert_eq!(sketch.block_instances()[0].line_scale(), Some(0.0));
}

#[test]
fn a_definition_shows_the_line_that_all_its_curves_have() {
    let mut sketches = placed_block();
    let mut geometry = Sketch2D::default();
    for (line, ends, y) in [(6, [4, 5], 0.0), (9, [7, 8], 1.0)] {
        let ends = ends.map(SketchEntityId);
        let places = [[0.0, y], [1.0, y]];
        for (end, place) in ends.into_iter().zip(places) {
            geometry.add_point(end, place).unwrap();
        }
        geometry.add_line(SketchEntityId(line), ends).unwrap();
    }
    let format = |line_weight| oblikovati_api::types::SketchEntityFormat {
        line_type: oblikovati_api::types::SKETCH_LINE_DASHED,
        line_weight,
        ..Default::default()
    };
    for line in [6, 9] {
        geometry
            .set_entity_format(SketchEntityId(line), format(0.61))
            .unwrap();
    }
    sketches
        .define_block_geometry("Dash", geometry.clone())
        .unwrap();
    let last =
        |sketches: &DocumentSketches| sketches.block_definitions().last().unwrap().shown_line();
    assert_eq!(last(&sketches), (Some("Dashed".into()), Some(0.61)));
    geometry
        .set_entity_format(SketchEntityId(9), format(1.0))
        .unwrap();
    sketches.define_block_geometry("Mixed", geometry).unwrap();
    assert_eq!(last(&sketches), (None, None));
}
