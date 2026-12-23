// SPDX-License-Identifier: GPL-2.0-only
//! The active sheet as strokes and labels, for the screen (#4421).
//!
//! The DXF file and the screen use one layout: both are a [`SheetPen`].

use super::wire_dxf::draw_active_sheet;
use crate::model::DrawingDocument;
use oblikovati_foundation::DomainError;
use oblikovati_part::EvaluatedPart;
use std::f64::consts::TAU;

const CHORD_DEVIATION_MM: f64 = 0.02; // tol:display-chord — less than a thin line on paper
const HIDDEN_LAYER: &str = "HIDDEN";

/// Receives the parts of a sheet, in sheet millimetres from its lower left corner.
pub(super) trait SheetPen {
    /// The next parts belong to the view `name`, until [`SheetPen::end_view`].
    fn begin_view(&mut self, _name: &str) {}
    fn end_view(&mut self) {}
    fn emit_line(&mut self, layer: &str, a: [f64; 2], b: [f64; 2]);
    fn emit_circle(&mut self, layer: &str, center: [f64; 2], radius: f64);
    fn emit_arc(&mut self, layer: &str, center: [f64; 2], radius: f64, degrees: [f64; 2]);
    fn emit_lwpolyline(&mut self, layer: &str, points: &[[f64; 2]]);
    fn emit_text(&mut self, layer: &str, pos: [f64; 2], text: &str);

    fn emit_rect(&mut self, layer: &str, a: [f64; 2], b: [f64; 2]) {
        let corners = [a, [b[0], a[1]], b, [a[0], b[1]]];
        for (index, corner) in corners.into_iter().enumerate() {
            self.emit_line(layer, corner, corners[(index + 1) % corners.len()]);
        }
    }
}

/// One line of a sheet through its points, in sheet millimetres.
#[derive(Clone, Debug, PartialEq)]
pub struct SheetStroke {
    pub points_mm: Vec<[f64; 2]>,
    pub hidden: bool,
}

/// One text of a sheet; the position is the lower left corner of the text.
#[derive(Clone, Debug, PartialEq)]
pub struct SheetLabel {
    pub position_mm: [f64; 2],
    pub text: String,
}

/// The rectangle that the lines of one view fill.
#[derive(Clone, Debug, PartialEq)]
pub struct SheetViewBounds {
    pub name: String,
    pub min_mm: [f64; 2],
    pub max_mm: [f64; 2],
}

/// The active sheet of a drawing, ready to show.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct SheetPicture {
    pub size_mm: [f64; 2],
    pub strokes: Vec<SheetStroke>,
    pub labels: Vec<SheetLabel>,
    pub views: Vec<SheetViewBounds>,
}

impl SheetPicture {
    /// Lay out the active sheet of `document` with the part that its views show.
    ///
    /// ```
    /// let drawing = oblikovati_drawing::DrawingDocument::default();
    /// let picture = oblikovati_drawing::SheetPicture::of_active_sheet(&drawing, None).unwrap();
    /// assert!(picture.size_mm[0] > 0.0);
    /// ```
    pub fn of_active_sheet(
        document: &DrawingDocument,
        source_part: Option<&EvaluatedPart>,
    ) -> Result<Self, DomainError> {
        let mut recorder = PictureRecorder::default();
        let size_mm = draw_active_sheet(&mut recorder, document, source_part)?;
        let mut picture = recorder.picture;
        picture.size_mm = size_mm;
        Ok(picture)
    }
}

#[derive(Default)]
pub(super) struct PictureRecorder {
    pub(super) picture: SheetPicture,
    /// The name of the open view and the first stroke of it.
    open_view: Option<(String, usize)>,
}

impl PictureRecorder {
    fn stroke(&mut self, layer: &str, points_mm: Vec<[f64; 2]>) {
        let hidden = layer == HIDDEN_LAYER;
        self.picture.strokes.push(SheetStroke { points_mm, hidden });
    }
}

impl SheetPen for PictureRecorder {
    fn begin_view(&mut self, name: &str) {
        self.open_view = Some((name.to_owned(), self.picture.strokes.len()));
    }

    fn end_view(&mut self) {
        let Some((name, first)) = self.open_view.take() else {
            return;
        };
        let bounds = stroke_bounds(&self.picture.strokes[first..]);
        let view = bounds.map(|[min_mm, max_mm]| SheetViewBounds {
            name,
            min_mm,
            max_mm,
        });
        self.picture.views.extend(view);
    }

    fn emit_line(&mut self, layer: &str, a: [f64; 2], b: [f64; 2]) {
        self.stroke(layer, vec![a, b]);
    }

    fn emit_circle(&mut self, layer: &str, center: [f64; 2], radius: f64) {
        self.stroke(layer, arc_points(center, radius, 0.0, TAU));
    }

    fn emit_arc(&mut self, layer: &str, center: [f64; 2], radius: f64, degrees: [f64; 2]) {
        let start = degrees[0].to_radians();
        // A DXF arc always goes counterclockwise from the first angle to the second.
        let sweep = (degrees[1] - degrees[0]).rem_euclid(360.0).to_radians();
        self.stroke(layer, arc_points(center, radius, start, sweep));
    }

    fn emit_lwpolyline(&mut self, layer: &str, points: &[[f64; 2]]) {
        if points.len() > 1 {
            self.stroke(layer, points.to_vec());
        }
    }

    fn emit_text(&mut self, _layer: &str, position_mm: [f64; 2], text: &str) {
        let text = text.to_owned();
        self.picture.labels.push(SheetLabel { position_mm, text });
    }
}

/// Points on the arc so close that no chord leaves it by more than the display limit.
fn arc_points(center: [f64; 2], radius: f64, start: f64, sweep: f64) -> Vec<[f64; 2]> {
    let half_step = (1.0 - (CHORD_DEVIATION_MM / radius).min(1.0)).acos();
    let steps = (sweep / (2.0 * half_step)).ceil().max(1.0) as usize;
    (0..=steps)
        .map(|step| start + sweep * step as f64 / steps as f64)
        .map(|angle| {
            let (sin, cos) = angle.sin_cos();
            [center[0] + radius * cos, center[1] + radius * sin]
        })
        .collect()
}

fn stroke_bounds(strokes: &[SheetStroke]) -> Option<[[f64; 2]; 2]> {
    let mut points = strokes.iter().flat_map(|stroke| &stroke.points_mm);
    let first = *points.next()?;
    Some(points.fold([first, first], |[min, max], point| {
        [
            [min[0].min(point[0]), min[1].min(point[1])],
            [max[0].max(point[0]), max[1].max(point[1])],
        ]
    }))
}
