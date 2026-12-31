// SPDX-License-Identifier: GPL-2.0-only
//! Tests for the frame of an image that the tools and Measure use (#4430).

use crate::{
    DocumentSketchId, DocumentSketches, Sketch2D, SketchEntityId, SketchImage, SketchPlane,
};
use oblikovati_foundation::UnitsOfMeasure;

const SKETCH: DocumentSketchId = DocumentSketchId(1);
const IMAGE: SketchEntityId = SketchEntityId(9);

/// One image of 3 cm by 2 cm with its lower left corner at 1, 1.
fn with_image(visible: bool) -> DocumentSketches {
    let mut sketches = DocumentSketches::default();
    let mut sketch = Sketch2D::default();
    sketch.add_point(SketchEntityId(2), [0.0, 0.0]).unwrap();
    sketches
        .add(SKETCH, "Sketch1", SketchPlane::xy(), sketch)
        .unwrap();
    let mut image = SketchImage::new(IMAGE, "a.png".into(), [1.0; 2], 3.0, 2.0, 0.0, 1.0);
    image.visible = visible;
    sketches.add_image(SKETCH, image).unwrap();
    sketches
}

#[test]
fn a_click_finds_an_image_at_its_sides_and_not_inside() {
    let sketches = with_image(true);
    let placed = sketches.get(SKETCH).unwrap();
    let at = |point| placed.image_near(point, 0.1).map(|image| image.id);
    assert_eq!(at([4.05, 2.0]), Some(IMAGE), "the right side");
    assert_eq!(at([2.0, 0.95]), Some(IMAGE), "the lower side");
    assert_eq!(at([2.5, 2.0]), None, "the interior");
    assert_eq!(at([5.0, 1.0]), None, "in line with the lower side");
    assert_eq!(placed.image_corner_near([1.05, 1.0], 0.1), Some([1.0, 1.0]));
    assert_eq!(placed.image_corner_near([2.0, 1.0], 0.1), None);
}

#[test]
fn a_hidden_image_has_no_frame() {
    let sketches = with_image(false);
    let placed = sketches.get(SKETCH).unwrap();
    assert!(placed.image_near([4.0, 2.0], 0.1).is_none());
    assert!(placed.image_corner_near([1.0, 1.0], 0.1).is_none());
    let item = sketches.measured_item_at(SKETCH, [4.0, 1.7], 0.1).unwrap();
    assert!(item.is_none());
}

#[test]
fn measure_reads_the_length_of_a_side() {
    let sketches = with_image(true);
    let units = UnitsOfMeasure::default();
    for (place, wanted) in [([4.0, 1.7], "20.000 mm"), ([2.0, 1.0], "30.000 mm")] {
        let item = sketches.measured_item_at(SKETCH, place, 0.1).unwrap();
        let item = item.expect("a side of the image");
        assert_eq!(
            item.block_instance(),
            Some(IMAGE),
            "the image owns its side"
        );
        let geometry = sketches.measure_geometry(SKETCH).unwrap();
        let rows = geometry.report(&[item], (SketchPlane::xy(), &units));
        let rows = rows.unwrap();
        assert!(rows.contains(&format!("Length {wanted}")), "{rows:?}");
    }
}

#[test]
fn the_view_gets_the_four_sides_of_a_chosen_image() {
    let sketches = with_image(true);
    let (all, copies) = sketches.geometry_with_blocks(SKETCH, &[IMAGE.0]).unwrap();
    assert_eq!((all.lines().len(), copies.len()), (4, 8));
    let (none, copies) = sketches.geometry_with_blocks(SKETCH, &[]).unwrap();
    assert_eq!((none.lines().len(), copies.len()), (0, 0));
}
