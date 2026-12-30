// SPDX-License-Identifier: GPL-2.0-only
//! Paints a sheet scene in the current window (#4399).

use super::drawing_sheet::{GuiSheetMark, GuiSheetMarkShape, SheetPlacement};
use super::sheet_text::TextLayout;
use crate::GuiAccessibleRole;
use imgui::{DrawListMut, Ui};
use oblikovati_foundation::{SheetInk, SheetScene};

const PAPER: [f32; 4] = [0.97, 0.97, 0.95, 1.0];
/// Length of a dash and of the space after it, in sheet millimetres.
const DASH_MM: [f64; 2] = [2.5, 1.25];
/// Half the side of a grip, in logical pixels.
const GRIP: f32 = 3.;
const NAME: &str = "Drawing Sheet Canvas";
/// Marks are not a part of the drawing, thus they have a colour that no line of it has.
const MARK: [f32; 4] = [0.95, 0.45, 0.05, 1.0];

/// The colour of a surface with the brightness 1.
const SURFACE: [f32; 3] = [0.80, 0.84, 0.90];

type Line = (SheetInk, Vec<[f64; 2]>);

pub(super) struct SheetPainter<'a> {
    ui: &'a Ui,
    list: &'a DrawListMut<'a>,
    place: SheetPlacement,
}

impl<'a> SheetPainter<'a> {
    pub(super) fn new(ui: &'a Ui, list: &'a DrawListMut<'a>, place: SheetPlacement) -> Self {
        Self { ui, list, place }
    }

    pub(super) fn paint(&self, scene: &SheetScene, preview: &[Line]) {
        self.paper(scene.size_mm);
        for (shade, points) in &scene.fills {
            self.fill(*shade, points);
        }
        for (ink, points) in &scene.strokes {
            self.stroke(*ink, points);
        }
        for (ink, points) in preview {
            self.stroke(*ink, points);
            self.record_preview(points);
        }
        for text in &scene.texts {
            TextLayout::of(self.ui, self.place, text).draw(self.ui, colour(text.ink));
        }
    }

    /// The place of a line of the running command, for a reader that cannot see it.
    fn record_preview(&self, points: &[[f64; 2]]) {
        let mut ends = points.iter().map(|point| self.place.to_window(*point));
        let Some(first) = ends.next() else {
            return;
        };
        let [min, max] = ends.fold([first, first], |[low, high], end| {
            [
                [0, 1].map(|k| low[k].min(end[k])),
                [0, 1].map(|k| high[k].max(end[k])),
            ]
        });
        record_line("Command Preview", min, max);
    }

    pub(super) fn paint_selection(&self, scene: &SheetScene, item: &str) {
        self.selected_text(scene, item);
    }

    pub(super) fn paint_marks(&self, marks: &[GuiSheetMark]) {
        for mark in marks {
            let [lower, upper] = mark.bounds_mm;
            let min = self.place.to_window([lower[0], upper[1]]);
            let max = self.place.to_window([upper[0], lower[1]]);
            self.paint_mark_shape(mark, min, max);
            record_line(&mark.name, min, max);
        }
    }

    fn paint_mark_shape(&self, mark: &GuiSheetMark, min: [f32; 2], max: [f32; 2]) {
        match mark.shape {
            GuiSheetMarkShape::Boundary => {
                self.list.add_rect(min, max, MARK).thickness(1.5).build();
            }
            GuiSheetMarkShape::NameOnly => {}
            GuiSheetMarkShape::Text => {
                let pos = [min[0], max[1] - self.ui.text_line_height()];
                self.list
                    .add_text(pos, colour(SheetInk::Dimension), &mark.name);
            }
            GuiSheetMarkShape::Direction(towards) => {
                let [tip, a, b] = triangle(min, max, towards);
                self.list.add_triangle(tip, a, b, MARK).filled(true).build();
            }
        }
    }

    fn paper(&self, [width, height]: [f64; 2]) {
        let [min, max] = [[0.0, height], [width, 0.0]].map(|corner| self.place.to_window(corner));
        self.list.add_rect(min, max, PAPER).filled(true).build();
        record(NAME, min, max);
    }

    fn fill(&self, shade: f32, points: &[[f64; 2]]) {
        let corners: Vec<_> = points.iter().map(|at| self.place.to_window(*at)).collect();
        let colour = SURFACE.map(|part| part * shade);
        let polygon = self
            .list
            .add_polyline(corners, [colour[0], colour[1], colour[2], 1.]);
        polygon.filled(true).build();
    }

    fn stroke(&self, ink: SheetInk, points: &[[f64; 2]]) {
        let points = points.iter().map(|at| self.place.to_window(*at));
        let points: Vec<_> = points.collect();
        if ink != SheetInk::Hidden {
            let line = self.list.add_polyline(points, colour(ink));
            line.thickness(thickness(ink)).build();
            return;
        }
        let dash = DASH_MM.map(|length| (length * self.place.pixels_per_mm) as f32);
        for [start, end] in dashes(&points, dash) {
            self.list.add_line(start, end, colour(ink)).build();
        }
    }

    /// A frame with a grip at each corner around all the lines of the selected text.
    fn selected_text(&self, scene: &SheetScene, item: &str) {
        let texts = scene.texts.iter();
        let own = texts.filter(|text| !item.is_empty() && text.item == item);
        let boxes = own.map(|text| TextLayout::of(self.ui, self.place, text).bounds());
        let around = boxes.reduce(|a, b| {
            let low = [0, 1].map(|k| a[0][k].min(b[0][k]));
            [low, [0, 1].map(|k| a[1][k].max(b[1][k]))]
        });
        let Some([min, max]) = around else {
            return;
        };
        self.list.add_rect(min, max, MARK).thickness(1.5).build();
        record("Selected Text", min, max);
        for corner in [min, [max[0], min[1]], max, [min[0], max[1]]] {
            let [low, high] = [-GRIP, GRIP].map(|by| corner.map(|side| side + by));
            self.list.add_rect(low, high, MARK).filled(true).build();
            record("Text Grip", low, high);
        }
    }
}

/// A level line has no height, and a reader ignores a place without a size.
fn record_line(name: &str, min: [f32; 2], max: [f32; 2]) {
    record(name, min.map(|low| low - 0.5), max.map(|high| high + 0.5));
}

fn record(name: &str, min: [f32; 2], max: [f32; 2]) {
    let bounds = [min[0], min[1], max[0], max[1]];
    let role = GuiAccessibleRole::StaticText;
    crate::accessibility::record_widget(role, name, bounds, true, false);
}

fn colour(ink: SheetInk) -> [f32; 4] {
    match ink {
        SheetInk::Border => [0.25, 0.25, 0.28, 1.0],
        SheetInk::Visible => [0.08, 0.08, 0.10, 1.0],
        SheetInk::Hidden | SheetInk::Symbol => [0.40, 0.40, 0.44, 1.0],
        SheetInk::Overlay => [0.55, 0.30, 0.65, 1.0],
        SheetInk::Sketch => [0.10, 0.35, 0.85, 1.0],
        SheetInk::Annotation | SheetInk::Dimension => [0.12, 0.20, 0.45, 1.0],
        SheetInk::Selected => [0.05, 0.62, 0.22, 1.0],
        SheetInk::Lost => [0.80, 0.10, 0.50, 1.0],
    }
}

fn thickness(ink: SheetInk) -> f32 {
    if matches!(ink, SheetInk::Visible | SheetInk::Selected) {
        1.6
    } else {
        1.0
    }
}

/// The tip and the two other corners of a triangle in a rectangle of the window. The sheet measures
/// upward, thus its directions turn around here.
pub(super) fn triangle(min: [f32; 2], max: [f32; 2], towards: [f64; 2]) -> [[f32; 2]; 3] {
    let middle = [0, 1].map(|k| (min[k] + max[k]) * 0.5);
    let half = [0, 1].map(|k| (max[k] - min[k]) * 0.5);
    let [x, y] = [towards[0] as f32, -towards[1] as f32];
    let corner = |along: f32, aside: f32| {
        [
            middle[0] + half[0] * (x * along - y * aside),
            middle[1] + half[1] * (y * along + x * aside),
        ]
    };
    [corner(1., 0.), corner(-1., 1.), corner(-1., -1.)]
}

/// The dashes along a line; the pattern continues around its corners.
pub(crate) fn dashes(points: &[[f32; 2]], [dash, space]: [f32; 2]) -> Vec<[[f32; 2]; 2]> {
    let period = dash + space;
    let mut drawn = Vec::new();
    let mut phase = 0.;
    for pair in points.windows(2) {
        phase = push_segment_dashes([pair[0], pair[1]], (dash, period), phase, &mut drawn);
    }
    drawn
}

fn push_segment_dashes(
    [start, end]: [[f32; 2]; 2],
    (dash, period): (f32, f32),
    phase: f32,
    drawn: &mut Vec<[[f32; 2]; 2]>,
) -> f32 {
    let length = (end[0] - start[0]).hypot(end[1] - start[1]);
    let at = |d: f32| [0, 1].map(|a| start[a] + (end[a] - start[a]) * (d / length));
    let mut from = -phase;
    while from < length {
        let to = (from + dash).min(length);
        if to > 0. {
            drawn.push([at(from.max(0.)), at(to)]);
        }
        from += period;
    }
    (phase + length) % period
}
