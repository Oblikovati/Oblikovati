// SPDX-License-Identifier: GPL-2.0-only
//! The sheet of a drawing in a window: draw it, move over it, and pick a point on it (#4421).

use crate::application::document_creation::workspaces::{
    LINE_COLOR as INK_COLOR, SHEET_COLOR as PAPER_COLOR, WorkspaceArea,
};
use imgui::{DrawListMut, MouseButton, Ui};

/// The free space around a sheet that fits its window, in logical pixels.
const SHEET_MARGIN: f32 = 24.;
const ZOOM_LIMITS: [f32; 2] = [0.1, 200.];
const ZOOM_PER_NOTCH: f32 = 1.15;
/// Length of a dash and of the space after it, in sheet millimetres.
const DASH_MM: [f32; 2] = [2.5, 1.25];
const LABEL_HEIGHT_MM: f32 = 3.5;
/// Below this height a label is a smudge that costs a font scale.
const SMALLEST_LABEL_PIXELS: f32 = 2.;

#[cfg(test)]
#[path = "drawing_sheet_tests.rs"]
mod tests;

/// One line of a sheet in millimetres from the lower left corner.
#[derive(Clone, Debug, PartialEq)]
pub struct GuiSheetStroke {
    pub points_mm: Vec<[f32; 2]>,
    pub hidden: bool,
}

/// One text of a sheet; the position is its lower left corner.
#[derive(Clone, Debug, PartialEq)]
pub struct GuiSheetLabel {
    pub position_mm: [f32; 2],
    pub text: String,
}

/// The active sheet of a drawing, or the reason why it cannot show.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct GuiDrawingSheet {
    pub size_mm: [f32; 2],
    pub strokes: Vec<GuiSheetStroke>,
    pub labels: Vec<GuiSheetLabel>,
    pub issue: Option<String>,
}

/// A click on a sheet.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct GuiSheetPick {
    pub drawing: u64,
    pub sheet_mm: [f64; 2],
    pub double_click: bool,
}

/// Where the sheet is in the window.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct SheetPlacement {
    /// The lower left corner of the sheet, in logical pixels.
    origin: [f32; 2],
    pixels_per_mm: f32,
}

impl SheetPlacement {
    /// A sheet measures upward and a window measures downward.
    fn to_window(self, point_mm: [f32; 2]) -> [f32; 2] {
        [
            self.origin[0] + point_mm[0] * self.pixels_per_mm,
            self.origin[1] - point_mm[1] * self.pixels_per_mm,
        ]
    }

    pub(crate) fn to_sheet(self, point: [f32; 2]) -> [f64; 2] {
        let scale = f64::from(self.pixels_per_mm);
        [
            f64::from(point[0] - self.origin[0]) / scale,
            f64::from(self.origin[1] - point[1]) / scale,
        ]
    }
}

/// The zoom and the position that the user chose for one drawing.
#[derive(Debug)]
pub(crate) struct SheetView {
    drawing: Option<u64>,
    zoom: f32,
    offset: [f32; 2],
}

impl Default for SheetView {
    fn default() -> Self {
        Self {
            drawing: None,
            zoom: 1.,
            offset: [0.; 2],
        }
    }
}

impl SheetView {
    /// Draw `sheet` in `area` of the current window and return the click on it.
    pub(crate) fn show(
        &mut self,
        ui: &Ui,
        area: WorkspaceArea,
        drawing: u64,
        sheet: &GuiDrawingSheet,
    ) -> Option<GuiSheetPick> {
        if self.drawing != Some(drawing) {
            *self = Self::default();
            self.drawing = Some(drawing);
        }
        if let Some(issue) = &sheet.issue {
            centered_text(ui, area, issue);
            return None;
        }
        let under_pointer = ui.is_window_hovered() && contains(area, ui.io().mouse_pos);
        if under_pointer {
            self.navigate(ui, area, sheet.size_mm);
        }
        let placement = self.placement(area, sheet.size_mm);
        let list = ui.get_window_draw_list();
        let corners = ([area.left, area.top], [area.right, area.bottom]);
        list.with_clip_rect_intersect(corners.0, corners.1, || {
            draw_lines(&list, placement, sheet);
            draw_labels(ui, placement, sheet);
        });
        let clicked = under_pointer && ui.is_mouse_clicked(MouseButton::Left);
        clicked.then(|| GuiSheetPick {
            drawing,
            sheet_mm: placement.to_sheet(ui.io().mouse_pos),
            double_click: ui.is_mouse_double_clicked(MouseButton::Left),
        })
    }

    pub(crate) fn placement(&self, area: WorkspaceArea, size_mm: [f32; 2]) -> SheetPlacement {
        let room = [area.right - area.left, area.bottom - area.top];
        let fit = [0, 1].map(|axis| (room[axis] - 2. * SHEET_MARGIN).max(1.) / size_mm[axis]);
        let pixels_per_mm = fit[0].min(fit[1]) * self.zoom;
        let center = [
            (area.left + area.right) * 0.5 + self.offset[0],
            (area.top + area.bottom) * 0.5 + self.offset[1],
        ];
        SheetPlacement {
            origin: [
                center[0] - size_mm[0] * pixels_per_mm * 0.5,
                center[1] + size_mm[1] * pixels_per_mm * 0.5,
            ],
            pixels_per_mm,
        }
    }

    /// The wheel changes the zoom, the middle button moves the sheet or, with two clicks, fits it.
    fn navigate(&mut self, ui: &Ui, area: WorkspaceArea, size_mm: [f32; 2]) {
        if ui.is_mouse_double_clicked(MouseButton::Middle) {
            (self.zoom, self.offset) = (1., [0.; 2]);
            return;
        }
        if ui.is_mouse_down(MouseButton::Middle) {
            let moved = ui.io().mouse_delta;
            self.offset = [0, 1].map(|axis| self.offset[axis] + moved[axis]);
        }
        let notches = ui.io().mouse_wheel;
        if notches != 0. {
            self.zoom_at(area, size_mm, ui.io().mouse_pos, notches);
        }
    }

    /// The point of the sheet under the pointer stays there.
    pub(crate) fn zoom_at(
        &mut self,
        area: WorkspaceArea,
        size_mm: [f32; 2],
        pointer: [f32; 2],
        notches: f32,
    ) {
        let held = self.placement(area, size_mm).to_sheet(pointer);
        let zoom = self.zoom * ZOOM_PER_NOTCH.powf(notches);
        self.zoom = zoom.clamp(ZOOM_LIMITS[0], ZOOM_LIMITS[1]);
        let placed = self.placement(area, size_mm);
        let moved = placed.to_window(held.map(|value| value as f32));
        self.offset = [0, 1].map(|axis| self.offset[axis] + pointer[axis] - moved[axis]);
    }
}

fn contains(area: WorkspaceArea, point: [f32; 2]) -> bool {
    (area.left..area.right).contains(&point[0]) && (area.top..area.bottom).contains(&point[1])
}

/// Put one line of text in the middle of `area`.
pub(crate) fn centered_text(ui: &Ui, area: WorkspaceArea, text: &str) {
    let size = ui.calc_text_size(text);
    let position = [
        ((area.left + area.right - size[0]) * 0.5).max(area.left),
        (area.top + area.bottom - size[1]) * 0.5,
    ];
    let color = ui.style_color(imgui::StyleColor::Text);
    crate::widget_abi::literal_text(ui, position, color, text);
}

fn draw_lines(list: &DrawListMut<'_>, placement: SheetPlacement, sheet: &GuiDrawingSheet) {
    let corners = [[0.; 2], sheet.size_mm].map(|corner| placement.to_window(corner));
    list.add_rect(corners[0], corners[1], PAPER_COLOR)
        .filled(true)
        .build();
    for stroke in &sheet.strokes {
        let points = stroke.points_mm.iter();
        let points: Vec<_> = points.map(|point| placement.to_window(*point)).collect();
        if !stroke.hidden {
            list.add_polyline(points, INK_COLOR).build();
            continue;
        }
        let dash = DASH_MM.map(|length| length * placement.pixels_per_mm);
        for [start, end] in dashes(&points, dash) {
            list.add_line(start, end, INK_COLOR).build();
        }
    }
}

fn draw_labels(ui: &Ui, placement: SheetPlacement, sheet: &GuiDrawingSheet) {
    let height = LABEL_HEIGHT_MM * placement.pixels_per_mm;
    if height < SMALLEST_LABEL_PIXELS {
        return;
    }
    ui.set_window_font_scale(1.);
    ui.set_window_font_scale(height / ui.current_font_size());
    for label in &sheet.labels {
        let [x, bottom] = placement.to_window(label.position_mm);
        crate::widget_abi::literal_text(ui, [x, bottom - height], INK_COLOR, &label.text);
    }
    ui.set_window_font_scale(1.);
}

/// The dashes along a line; the pattern continues around its corners.
pub(crate) fn dashes(points: &[[f32; 2]], [dash, space]: [f32; 2]) -> Vec<[[f32; 2]; 2]> {
    let period = dash + space;
    let mut drawn = Vec::new();
    let mut phase = 0.;
    for pair in points.windows(2) {
        let [start, end] = [pair[0], pair[1]];
        let length = (end[0] - start[0]).hypot(end[1] - start[1]);
        let at = |distance: f32| {
            let part = distance / length;
            [0, 1].map(|axis| start[axis] + (end[axis] - start[axis]) * part)
        };
        let mut from = -phase;
        while from < length {
            let to = (from + dash).min(length);
            if to > 0. {
                drawn.push([at(from.max(0.)), at(to)]);
            }
            from += period;
        }
        phase = (phase + length) % period;
    }
    drawn
}
