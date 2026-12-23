// SPDX-License-Identifier: GPL-2.0-only
//! The sheet on the screen has the size, the lines, and the texts of the drawing (#4421).

use super::sheet_picture::{SheetPen, SheetPicture};
use crate::model::{
    DrawingBaseViewDefinition, DrawingDimensionDefinition, DrawingDimensionKind, DrawingDocument,
};
use oblikovati_api::types::BASE_VIEW_FRONT;

fn drawing_with_draft_view() -> DrawingDocument {
    let mut drawing = DrawingDocument::new();
    drawing.set_model_reference("part.opd").expect("reference");
    let front = BASE_VIEW_FRONT;
    let center = [120.0, 90.0];
    let mut view = DrawingBaseViewDefinition::new("Front", front, 1.0, center).expect("view");
    view.draft_size_mm = Some([40.0, 20.0]);
    drawing.add_base_view_definition(0, view).expect("add");
    drawing
}

#[test]
fn the_picture_has_the_border_and_the_bounds_of_each_view() {
    let drawing = drawing_with_draft_view();
    let picture = SheetPicture::of_active_sheet(&drawing, None).expect("picture");
    let size = drawing.sheets()[0].dimensions_mm().expect("size");
    assert_eq!(picture.size_mm, size);
    assert_eq!(picture.strokes[0].points_mm, [[0.0, 0.0], [size[0], 0.0]]);
    assert_eq!(picture.views.len(), 1);
    let view = &picture.views[0];
    assert_eq!(view.name, "Front");
    assert_eq!((view.min_mm, view.max_mm), ([100.0, 80.0], [140.0, 100.0]));
}

#[test]
fn the_picture_has_the_text_of_a_dimension() {
    let mut drawing = drawing_with_draft_view();
    let dimension = DrawingDimensionDefinition::new(
        "D1",
        "Front",
        DrawingDimensionKind::LinearHorizontal,
        [100.0, 80.0],
        [140.0, 80.0],
        [120.0, 70.0],
        40.0,
    );
    drawing.add_drawing_dimension(0, dimension).expect("add");
    let picture = SheetPicture::of_active_sheet(&drawing, None).expect("picture");
    let label = &picture.labels[0];
    assert_eq!(label.position_mm, [120.0, 70.0]);
    assert!(label.text.contains("40"), "{label:?}");
}

#[test]
fn an_arc_becomes_chords_that_stay_near_it() {
    let mut recorder = super::sheet_picture::PictureRecorder::default();
    recorder.emit_arc("HIDDEN", [5.0, 5.0], 30.0, [350.0, 80.0]);
    let stroke = &recorder.picture.strokes[0];
    assert!(stroke.hidden);
    let distance = |point: [f64; 2]| (point[0] - 5.0).hypot(point[1] - 5.0);
    for pair in stroke.points_mm.windows(2) {
        let middle = [0, 1].map(|axis| (pair[0][axis] + pair[1][axis]) * 0.5);
        assert!(30.0 - distance(middle) <= 0.021, "{pair:?}");
    }
    let last = stroke.points_mm[stroke.points_mm.len() - 1];
    assert!((last[1] - 5.0 - 30.0 * 80_f64.to_radians().sin()).abs() < 1e-9);
}
