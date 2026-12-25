// SPDX-License-Identifier: GPL-2.0-only
//! The sheet of a drawing in a window: show it, move over it, and pick a point on it (#4399, #4421).
//!
//! The main window and the window of a detached drawing use the same view.

use super::sheet_canvas::SheetPainter;
use super::sheet_text::TextLayout;
use crate::application::document_creation::workspaces::WorkspaceArea;
use crate::{GuiCommandState, GuiShellAction};
use imgui::{MouseButton, Ui};
use oblikovati_foundation::{SheetInk, SheetScene};
use std::sync::Arc;

/// The free space around a sheet that fits its window, in logical pixels.
const SHEET_MARGIN: f32 = 24.;
const ZOOM_LIMITS: [f32; 2] = [0.1, 200.];
const ZOOM_PER_NOTCH: f32 = 1.15;

#[cfg(test)]
#[path = "drawing_sheet_tests.rs"]
mod tests;

/// The active sheet of a drawing, or the reason why it cannot show.
pub type GuiDrawingSheet = Result<Arc<SheetScene>, String>;

/// The running drawing command, as the sheet shows it.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct GuiSheetTool {
    /// The selected geometry and the result at the pointer, in sheet millimetres.
    pub preview: Vec<(SheetInk, Vec<[f64; 2]>)>,
    /// If the preview changes with the pointer; the view then reports each movement.
    pub follows_pointer: bool,
    /// The command that waits for clicks on the sheet; the ribbon shows its button as active.
    pub command: Option<&'static str>,
    /// The places on the sheet that a click can use now, for example around a new view.
    pub marks: Vec<GuiSheetMark>,
    /// The name of the selected note; empty when no note is selected.
    pub selected_text: String,
    /// The number of times that the user asked for the full sheet; a new number fits it again.
    pub fits: u32,
}

/// A named place on a sheet, shown while a command runs or while a view is selected.
///
/// # Example
/// ```
/// use oblikovati_gui::{GuiSheetMark, GuiSheetMarkShape};
/// let mark = GuiSheetMark {
///     name: "Selected View".into(),
///     bounds_mm: [[10.0, 10.0], [50.0, 30.0]],
///     shape: GuiSheetMarkShape::Boundary,
/// };
/// assert_eq!(mark.bounds_mm[1][0] - mark.bounds_mm[0][0], 40.0);
/// ```
#[derive(Clone, Debug, PartialEq)]
pub struct GuiSheetMark {
    pub name: String,
    /// The lower left and the upper right corner, in sheet millimetres.
    pub bounds_mm: [[f64; 2]; 2],
    pub shape: GuiSheetMarkShape,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum GuiSheetMarkShape {
    /// A frame around geometry.
    Boundary,
    /// The sheet shows the lines of this place already, thus the mark only gives it a name.
    NameOnly,
    /// The name is a text of the preview, at the lower left corner of the place.
    Text,
    /// A triangle that points along this direction of the sheet.
    Direction([f64; 2]),
}

/// A click on a sheet.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct GuiSheetPick {
    pub drawing: u64,
    pub sheet_mm: [f64; 2],
    /// The length on the sheet of one logical pixel; the reach of a pick depends on the zoom.
    pub mm_per_pixel: f64,
    pub double_click: bool,
    /// The text under the pointer, as its position in the texts of the sheet. Only the window knows
    /// how long a text is.
    pub text: Option<usize>,
}

/// Where the sheet is in the window.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct SheetPlacement {
    /// The lower left corner of the sheet, in logical pixels.
    origin: [f64; 2],
    pub(super) pixels_per_mm: f64,
}

impl SheetPlacement {
    /// A sheet measures upward and a window measures downward.
    pub(super) fn to_window(self, [x, y]: [f64; 2]) -> [f32; 2] {
        let scale = self.pixels_per_mm;
        [self.origin[0] + x * scale, self.origin[1] - y * scale].map(|value| value as f32)
    }

    pub(crate) fn to_sheet(self, point: [f32; 2]) -> [f64; 2] {
        let [x, y] = point.map(f64::from);
        [x - self.origin[0], self.origin[1] - y].map(|length| length / self.pixels_per_mm)
    }
}

/// The zoom and the position that the user chose for one drawing.
#[derive(Debug)]
pub(crate) struct SheetView {
    drawing: Option<u64>,
    zoom: f32,
    offset: [f32; 2],
    pointer: [f32; 2],
    fits: u32,
}

impl Default for SheetView {
    fn default() -> Self {
        Self {
            drawing: None,
            zoom: 1.,
            offset: [0.; 2],
            pointer: [0.; 2],
            fits: 0,
        }
    }
}

impl SheetView {
    /// Show the sheet of `drawing` in `area` of the current window, with the clicks on it.
    pub(crate) fn show(
        &mut self,
        ui: &Ui,
        (area, drawing): (WorkspaceArea, u64),
        state: &GuiCommandState,
        actions: &mut Vec<GuiShellAction>,
    ) {
        if self.drawing != Some(drawing) {
            *self = Self::default();
            self.drawing = Some(drawing);
        }
        let scene = match state.drawing_sheets.get(&drawing) {
            Some(Ok(scene)) => scene,
            Some(Err(issue)) => return centered_text(ui, area, issue),
            None => return centered_text(ui, area, "The sheet is not ready."),
        };
        // A command runs only on the drawing in front.
        let tool = (state.document == Some(drawing)).then_some(&state.sheet_tool);
        if let Some(tool) = tool {
            self.fit_on_request(tool.fits);
        }
        let under_pointer = ui.is_window_hovered() && contains(area, ui.io().mouse_pos);
        if under_pointer {
            self.navigate(ui, area, scene.size_mm);
        }
        let placement = self.placement(area, scene.size_mm);
        let preview = tool.map_or(&[][..], |tool| &tool.preview);
        let marks = tool.map_or(&[][..], |tool| &tool.marks);
        let list = ui.get_window_draw_list();
        list.with_clip_rect_intersect([area.left, area.top], [area.right, area.bottom], || {
            let painter = SheetPainter::new(ui, &list, placement);
            painter.paint(scene, preview);
            painter.paint_marks(marks);
            painter.paint_selection(scene, tool.map_or("", |tool| &tool.selected_text));
        });
        // A view can be beside the paper, thus the clicks there count too.
        if under_pointer {
            let follows = tool.is_some_and(|tool| tool.follows_pointer);
            self.report_pointer(ui, (placement, drawing, scene), follows, actions);
        }
    }

    fn report_pointer(
        &mut self,
        ui: &Ui,
        (placement, drawing, scene): (SheetPlacement, u64, &SheetScene),
        follows: bool,
        actions: &mut Vec<GuiShellAction>,
    ) {
        let pointer = ui.io().mouse_pos;
        let sheet_mm = placement.to_sheet(pointer);
        let before = std::mem::replace(&mut self.pointer, pointer);
        if follows && before != pointer {
            actions.push(GuiShellAction::PointAtSheet(drawing, sheet_mm));
        }
        let pick = GuiSheetPick {
            drawing,
            sheet_mm,
            mm_per_pixel: placement.pixels_per_mm.recip(),
            double_click: ui.is_mouse_double_clicked(MouseButton::Left),
            text: None,
        };
        let text = || text_at(ui, placement, scene);
        if ui.is_mouse_clicked(MouseButton::Left) {
            actions.push(GuiShellAction::PickSheet(GuiSheetPick {
                text: text(),
                ..pick
            }));
        }
        if ui.is_mouse_clicked(MouseButton::Right) {
            actions.push(GuiShellAction::OpenSheetMenu(GuiSheetPick {
                text: text(),
                ..pick
            }));
        }
    }

    pub(crate) fn placement(&self, area: WorkspaceArea, size_mm: [f64; 2]) -> SheetPlacement {
        let room = [area.right - area.left, area.bottom - area.top];
        let room = room.map(|side| f64::from((side - 2. * SHEET_MARGIN).max(1.)));
        let fit = (room[0] / size_mm[0]).min(room[1] / size_mm[1]);
        let pixels_per_mm = fit * f64::from(self.zoom);
        let center = [
            (area.left + area.right) * 0.5 + self.offset[0],
            (area.top + area.bottom) * 0.5 + self.offset[1],
        ];
        let [x, y] = center.map(f64::from);
        SheetPlacement {
            origin: [
                x - size_mm[0] * pixels_per_mm * 0.5,
                y + size_mm[1] * pixels_per_mm * 0.5,
            ],
            pixels_per_mm,
        }
    }

    pub(crate) fn fit_on_request(&mut self, fits: u32) {
        if std::mem::replace(&mut self.fits, fits) != fits {
            (self.zoom, self.offset) = (1., [0.; 2]);
        }
    }

    /// The wheel changes the zoom, the middle button moves the sheet or, with two clicks, fits it.
    fn navigate(&mut self, ui: &Ui, area: WorkspaceArea, size_mm: [f64; 2]) {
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
        size_mm: [f64; 2],
        pointer: [f32; 2],
        notches: f32,
    ) {
        let held = self.placement(area, size_mm).to_sheet(pointer);
        let zoom = self.zoom * ZOOM_PER_NOTCH.powf(notches);
        self.zoom = zoom.clamp(ZOOM_LIMITS[0], ZOOM_LIMITS[1]);
        let moved = self.placement(area, size_mm).to_window(held);
        self.offset = [0, 1].map(|axis| self.offset[axis] + pointer[axis] - moved[axis]);
    }
}

/// The last text is on top of the others.
fn text_at(ui: &Ui, placement: SheetPlacement, scene: &SheetScene) -> Option<usize> {
    let pointer = ui.io().mouse_pos;
    let mut texts = scene.texts.iter();
    texts.rposition(|text| TextLayout::of(ui, placement, text).contains(pointer))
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
