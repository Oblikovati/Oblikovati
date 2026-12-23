// SPDX-License-Identifier: GPL-2.0-only
//! The active sheet of a drawing in the document area (#4399).

use crate::{GuiAccessibleRole, GuiFrameRequest};
use oblikovati_foundation::{SheetInk, SheetScene, SheetText};

/// Free space around the sheet, in pixels of the window.
const MARGIN_PX: f64 = 12.0;
const PAPER: [f32; 4] = [0.97, 0.97, 0.95, 1.0];
const HIDDEN_DASH: [f32; 2] = [5.0, 3.0];
/// A drafting height is the height of a capital letter, and a font has also space for descenders.
const FONT_PER_LETTER: f64 = 1.4;
const NAME: &str = "Drawing Sheet Canvas";

/// The place of a sheet in the window: the largest sheet that goes into the area, in its middle.
///
/// # Example
/// ```
/// use oblikovati_gui::SheetPlacement;
/// let place = SheetPlacement::fit([0, 0, 824, 424], [400.0, 200.0]).unwrap();
/// assert_eq!(place.pixel([0.0, 0.0]), [12.0, 412.0]);
/// assert_eq!(place.sheet_mm([412, 212]), [200.0, 100.0]);
/// ```
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SheetPlacement {
    /// The lower left corner of the sheet in the window.
    corner: [f64; 2],
    pixels_per_mm: f64,
    size_mm: [f64; 2],
}

impl SheetPlacement {
    /// Put a sheet in an area `[left, top, right, bottom]` of the window; `None` when the area is
    /// too small to show it.
    ///
    /// # Example
    /// ```
    /// assert!(oblikovati_gui::SheetPlacement::fit([0, 0, 20, 20], [420.0, 297.0]).is_none());
    /// ```
    pub fn fit(area: [u32; 4], size_mm: [f64; 2]) -> Option<Self> {
        let [left, top, right, bottom] = area.map(f64::from);
        let free = [
            right - left - 2.0 * MARGIN_PX,
            bottom - top - 2.0 * MARGIN_PX,
        ];
        let pixels_per_mm = (free[0] / size_mm[0]).min(free[1] / size_mm[1]);
        (pixels_per_mm > 0.0).then(|| Self {
            corner: [
                0.5 * (left + right - size_mm[0] * pixels_per_mm),
                0.5 * (top + bottom + size_mm[1] * pixels_per_mm),
            ],
            pixels_per_mm,
            size_mm,
        })
    }

    /// The pixel of a point of the sheet; the sheet has its origin at the lower left corner.
    ///
    /// # Example
    /// ```
    /// let place = oblikovati_gui::SheetPlacement::fit([0, 0, 124, 124], [100.0, 100.0]).unwrap();
    /// assert_eq!(place.pixel([100.0, 100.0]), [112.0, 12.0]);
    /// ```
    pub fn pixel(&self, [x, y]: [f64; 2]) -> [f64; 2] {
        [
            self.corner[0] + x * self.pixels_per_mm,
            self.corner[1] - y * self.pixels_per_mm,
        ]
    }

    /// The point of the sheet at a pixel; it can be outside of the sheet.
    ///
    /// # Example
    /// ```
    /// let place = oblikovati_gui::SheetPlacement::fit([0, 0, 124, 124], [100.0, 100.0]).unwrap();
    /// assert_eq!(place.sheet_mm([12, 112]), [0.0, 0.0]);
    /// ```
    pub fn sheet_mm(&self, pixel: [i32; 2]) -> [f64; 2] {
        let [x, y] = pixel.map(f64::from);
        [
            (x - self.corner[0]) / self.pixels_per_mm,
            (self.corner[1] - y) / self.pixels_per_mm,
        ]
    }

    /// The length on the sheet of a number of pixels.
    ///
    /// # Example
    /// ```
    /// let place = oblikovati_gui::SheetPlacement::fit([0, 0, 224, 224], [100.0, 100.0]).unwrap();
    /// assert_eq!(place.length_mm(6.0), 3.0);
    /// ```
    pub fn length_mm(&self, pixels: f64) -> f64 {
        pixels / self.pixels_per_mm
    }

    /// If a point is on the sheet.
    ///
    /// # Example
    /// ```
    /// let place = oblikovati_gui::SheetPlacement::fit([0, 0, 224, 224], [100.0, 100.0]).unwrap();
    /// assert!(place.contains([50.0, 50.0]) && !place.contains([-1.0, 50.0]));
    /// ```
    pub fn contains(&self, point: [f64; 2]) -> bool {
        (0..2).all(|k| (0.0..=self.size_mm[k]).contains(&point[k]))
    }
}

/// Paints below all panels. The sheet is in pixels of the window, and the user interface has its
/// own scale.
struct SheetPainter<'a> {
    ui: &'a imgui::Ui,
    place: SheetPlacement,
    scale: [f32; 2],
}

pub(crate) fn draw(ui: &imgui::Ui, request: &GuiFrameRequest, area: Option<[u32; 4]>) {
    let Some((scene, area)) = request.commands.sheet_scene.as_deref().zip(area) else {
        return;
    };
    let Some(place) = SheetPlacement::fit(area, scene.size_mm) else {
        return;
    };
    let painter = SheetPainter {
        ui,
        place,
        scale: request.layout_scale(),
    };
    painter.paper(scene);
    for (ink, points) in &scene.strokes {
        painter.stroke(*ink, points);
    }
    for (ink, points) in &request.commands.sheet_preview {
        painter.stroke(*ink, points);
    }
    for text in &scene.texts {
        painter.text(text);
    }
}

impl SheetPainter<'_> {
    fn point(&self, at: [f64; 2]) -> [f32; 2] {
        let pixel = self.place.pixel(at);
        [0, 1].map(|k| pixel[k] as f32 / self.scale[k])
    }

    fn paper(&self, scene: &SheetScene) {
        let [width, height] = scene.size_mm;
        let [min, max] = [[0.0, height], [width, 0.0]].map(|corner| self.point(corner));
        let list = self.ui.get_background_draw_list();
        list.add_rect(min, max, PAPER).filled(true).build();
        let bounds = [min[0], min[1], max[0], max[1]];
        crate::accessibility::record_widget(
            GuiAccessibleRole::StaticText,
            NAME,
            bounds,
            true,
            false,
        );
    }

    fn stroke(&self, ink: SheetInk, points: &[[f64; 2]]) {
        let points: Vec<_> = points.iter().map(|at| self.point(*at)).collect();
        let list = self.ui.get_background_draw_list();
        let dashes = match ink {
            SheetInk::Hidden => dashed(&points),
            _ => points.windows(2).map(|ends| [ends[0], ends[1]]).collect(),
        };
        for [start, end] in dashes {
            let line = list.add_line(start, end, colour(ink));
            line.thickness(thickness(ink)).build();
        }
    }

    fn text(&self, text: &SheetText) {
        let height = text.height_mm * FONT_PER_LETTER / self.place.length_mm(1.0);
        let height = height as f32 / self.scale[1];
        let natural = self.ui.calc_text_size(&text.text);
        let factor = height / self.ui.current_font_size();
        let size = natural.map(|side| side * factor);
        let [x, y] = self.point(text.position_mm);
        let corner = if text.centred {
            [x - 0.5 * size[0], y - 0.5 * size[1]]
        } else {
            [x, y - size[1]]
        };
        let ink = colour(text.ink);
        crate::widget_abi::background_sized_text(self.ui, corner, height, ink, &text.text);
        let bounds = [
            corner[0],
            corner[1],
            corner[0] + size[0],
            corner[1] + size[1],
        ];
        let role = GuiAccessibleRole::StaticText;
        crate::accessibility::record_widget(role, &text.text, bounds, true, false);
    }
}

fn colour(ink: SheetInk) -> [f32; 4] {
    match ink {
        SheetInk::Border => [0.25, 0.25, 0.28, 1.0],
        SheetInk::Visible => [0.08, 0.08, 0.10, 1.0],
        SheetInk::Hidden | SheetInk::Symbol => [0.40, 0.40, 0.44, 1.0],
        SheetInk::Sketch => [0.10, 0.35, 0.85, 1.0],
        SheetInk::Annotation | SheetInk::Dimension => [0.12, 0.20, 0.45, 1.0],
        SheetInk::Lost => [0.80, 0.10, 0.50, 1.0],
    }
}

fn thickness(ink: SheetInk) -> f32 {
    if ink == SheetInk::Visible { 1.6 } else { 1.0 }
}

/// Divide a line through points into dashes that go around its corners.
fn dashed(points: &[[f32; 2]]) -> Vec<[[f32; 2]; 2]> {
    let [dash, gap] = HIDDEN_DASH;
    let mut dashes = Vec::new();
    let mut before = 0.0;
    for ends in points.windows(2) {
        let [a, b] = [ends[0], ends[1]];
        let length = (b[0] - a[0]).hypot(b[1] - a[1]);
        let at = |along: f32| [0, 1].map(|k| a[k] + (b[k] - a[k]) * along / length);
        let mut start = -(before % (dash + gap));
        while start < length {
            let part = [start.max(0.0), (start + dash).min(length)];
            if part[0] < part[1] {
                dashes.push(part.map(at));
            }
            start += dash + gap;
        }
        before += length;
    }
    dashes
}

#[cfg(test)]
#[path = "sheet_canvas_tests.rs"]
mod tests;
