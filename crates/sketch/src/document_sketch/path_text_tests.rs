// SPDX-License-Identifier: GPL-2.0-only
//! A text on a line follows the line, changes its curve, and goes away with it.
use super::*;
use crate::{
    kernel::planar_curve::sketch::{SketchSamplingOptionsV1, sample_geometry_text},
    sketch::SketchPlane,
};

const SKETCH: DocumentSketchId = DocumentSketchId(1);
const LOW: SketchEntityId = SketchEntityId(3);
const HIGH: SketchEntityId = SketchEntityId(6);

/// Two horizontal lines, at the heights 0 and 5.
fn two_lines() -> (DocumentSketches, RecipeIdAllocator) {
    let mut sketch = Sketch2D::default();
    for (line, height) in [(LOW, 0.0), (HIGH, 5.0)] {
        let ends = [SketchEntityId(line.0 - 2), SketchEntityId(line.0 - 1)];
        sketch.add_defining_point(ends[0], [0.0, height]).unwrap();
        sketch.add_defining_point(ends[1], [9.0, height]).unwrap();
        sketch.add_line(line, ends).unwrap();
    }
    let mut sketches = DocumentSketches::default();
    let added = sketches.add(SKETCH, "Sketch1", SketchPlane::xy(), sketch);
    added.unwrap();
    let mut ids = RecipeIdAllocator::default();
    for _ in 0..20 {
        ids.allocate().unwrap();
    }
    (sketches, ids)
}

fn write(
    (sketches, ids): &mut (DocumentSketches, RecipeIdAllocator),
    text: Option<SketchEntityId>,
    (content, path): (&str, SketchEntityId),
) -> Result<SketchEntityId, SketchError> {
    let style = SketchTextStyle {
        content: content.into(),
        height: 1.0,
        ..Default::default()
    };
    let parameters = ParameterSheet::new(Default::default());
    sketches.write_path_text(
        (SKETCH, text),
        (style, path),
        (&parameters, ids),
        |layout| {
            layout.choose_sides([false, true]);
        },
    )
}

fn layout_on(path: SketchEntityId) -> SketchGeometryTextLayout {
    let mut layout = SketchGeometryTextLayout::on(path);
    layout.choose_sides([false, true]);
    layout
}

fn geometry(document: &(DocumentSketches, RecipeIdAllocator)) -> &Sketch2D {
    document.0.get(SKETCH).unwrap().geometry()
}

#[test]
fn a_text_keeps_its_identity_on_a_new_curve_and_adds_no_point() {
    let mut document = two_lines();
    let points = geometry(&document).points().len();
    let text = write(&mut document, None, ("ab", LOW)).unwrap();
    let again = write(&mut document, Some(text), ("abc", HIGH)).unwrap();
    assert_eq!(again, text);
    let sketch = geometry(&document);
    assert_eq!((sketch.points().len(), sketch.texts().len()), (points, 1));
    let stored = sketch.text(text).unwrap();
    assert_eq!(stored.style.content, "abc");
    let sides = stored.geometry_path.as_ref().unwrap().second_sides();
    assert_eq!(sides, [false, true]);
    assert_eq!(stored.anchor, sketch.line(HIGH).unwrap().endpoints[0]);
    assert!(write(&mut document, None, ("x", SketchEntityId(1))).is_err());
}

#[test]
fn the_curve_takes_its_text_with_it() {
    let mut document = two_lines();
    let text = write(&mut document, None, ("ab", LOW)).unwrap();
    let mut sketch = geometry(&document).clone();
    let retired = sketch.delete_entities(&[LOW]).unwrap();
    assert!(retired.entities.contains(&text));
    let mut sketch = geometry(&document).clone();
    let retired = sketch.delete_entities(&[text]).unwrap();
    assert_eq!(retired.entities, [text], "the line keeps its points");
}

#[test]
fn a_pick_finds_the_letters_and_not_the_free_space_or_the_curve() {
    let mut document = two_lines();
    let text = write(&mut document, None, ("l", LOW)).unwrap();
    let near =
        |at| SketchKernelService::path_text_near(geometry(&document), at, 0.2).map(|(id, _)| id);
    assert_eq!(near([0.05, 0.4]), Some(text));
    assert_eq!(near([5.0, 0.4]), None);
    assert_eq!(near([0.05, -0.5]), None);
}

#[test]
fn all_letters_stand_on_one_base_line() {
    let mut document = two_lines();
    let text = write(&mut document, None, ("a\u{b0}", LOW)).unwrap();
    let sketch = geometry(&document);
    let options = SketchSamplingOptionsV1 {
        working_scale: 1.0,
        deflection: 0.01,
        maximum_curve_points: 4096,
    };
    let style = &sketch.text(text).unwrap().style;
    let edges = sample_geometry_text(&sketch.read_index(), style, &layout_on(LOW), options);
    let points: Vec<[f64; 2]> = edges.unwrap().into_iter().flatten().collect();
    let right = points.iter().map(|at| at[0]).fold(0.0, f64::max);
    let degree = points.iter().filter(|at| at[0] > right - 0.1);
    let lowest = degree.map(|at| at[1]).fold(f64::MAX, f64::min);
    assert!(lowest > 0.3, "the degree is at the top, got {lowest}");
}
