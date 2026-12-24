// SPDX-License-Identifier: GPL-2.0-only
//! A sketch text that has its own font file (#4426).
use super::{Id, options};
use crate::kernel::planar_curve::sketch::{read_font_file, sample_sketch_display};
use crate::sketch::{Sketch2D, SketchRecipe, SketchText2D};
use oblikovati_api::types::SketchTextStyle;

const MONO: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../gui/assets/fonts/JetBrainsMono-Medium.ttf"
);

fn two_texts() -> Sketch2D {
    let mut sketch = Sketch2D::default();
    let style = SketchTextStyle {
        content: "Wi".into(),
        height: 0.5,
        ..Default::default()
    };
    for (anchor, text) in [(1, 2), (3, 4)] {
        sketch.add_defining_point(Id(anchor), [0.; 2]).unwrap();
        let text = SketchText2D::new(Id(text), Id(anchor), style.clone());
        sketch.add_text(text).unwrap();
    }
    sketch
}

fn with_file() -> Sketch2D {
    let mut sketch = two_texts();
    let font = read_font_file(MONO).unwrap();
    sketch.set_text_font(Id(2), Some(font.clone())).unwrap();
    sketch.set_text_font(Id(4), Some(font)).unwrap();
    sketch
}

fn saved_and_opened(sketch: &Sketch2D) -> (SketchRecipe, Sketch2D) {
    let text = serde_json::to_string(&sketch.recipe()).unwrap();
    let recipe: SketchRecipe = serde_json::from_str(&text).unwrap();
    let opened = Sketch2D::from_recipe(&recipe).unwrap();
    (recipe, opened)
}

#[test]
fn the_font_file_gives_the_letters_also_after_save_and_open() {
    let sketch = with_file();
    let drawn = sample_sketch_display(&sketch, options()).unwrap();
    assert_eq!(drawn.declines, []);
    let plain = sample_sketch_display(&two_texts(), options()).unwrap();
    assert_ne!(drawn.entities, plain.entities);
    let (_, opened) = saved_and_opened(&sketch);
    assert_eq!(opened, sketch);
    assert_eq!(sample_sketch_display(&opened, options()).unwrap(), drawn);
}

#[test]
fn two_texts_with_one_font_save_the_file_one_time() {
    let (recipe, opened) = saved_and_opened(&with_file());
    let files = recipe.font_files.unwrap();
    assert_eq!((recipe.version, files.len()), (26, 1));
    assert_eq!(files[0].bytes(), std::fs::read(MONO).unwrap());
    assert!(files[0].family().starts_with("JetBrains"), "{files:?}");
    let families = opened.texts().iter().map(|text| &text.style.family);
    assert!(families.eq([files[0].family(), files[0].family()]));
}

#[test]
fn a_changed_or_missing_font_file_is_an_error_by_name() {
    let (mut recipe, _) = saved_and_opened(&with_file());
    recipe.font_files = None;
    let refused = Sketch2D::from_recipe(&recipe).unwrap_err().to_string();
    assert!(refused.contains("font file \"font-"), "{refused}");
}

#[test]
fn a_new_family_name_removes_the_file() {
    let mut sketch = with_file();
    let mut style = sketch.text(Id(2)).unwrap().style.clone();
    style.content = "same font".into();
    sketch.set_text_style(Id(2), style.clone()).unwrap();
    assert!(sketch.text(Id(2)).unwrap().font.is_some());
    style.family = "Liberation Sans".into();
    sketch.set_text_style(Id(2), style).unwrap();
    assert_eq!(sketch.text(Id(2)).unwrap().font, None);
}

#[test]
fn a_file_that_is_not_a_font_is_refused() {
    let manifest = concat!(env!("CARGO_MANIFEST_DIR"), "/Cargo.toml");
    let refused = read_font_file(manifest).unwrap_err();
    assert!(refused.contains("Cargo.toml"), "{refused}");
    assert!(refused.contains("expected a TrueType"), "{refused}");
    let absent = read_font_file("/no/such/font.ttf").unwrap_err();
    assert!(absent.contains("/no/such/font.ttf"), "{absent}");
}
