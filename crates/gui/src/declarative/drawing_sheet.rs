// SPDX-License-Identifier: GPL-2.0-only
//! The sheet of a drawing in a window: show it, move over it, and pick a point on it (#4399, #4421).
//!
//! The main window and the window of a detached drawing use the same view.

use super::sheet_box::SheetBox;
use super::sheet_canvas::SheetPainter;
use super::sheet_motion::{GuiSheetDrag, SheetHistory};
use super::sheet_text::TextLayout;
use crate::application::document_creation::workspaces::WorkspaceArea;
use crate::{GuiCommandState, GuiShellAction, GuiViewCommand};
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
    /// The number of times that the user asked for the earlier view.
    pub returns: u32,
    /// What the left button does in place of a click.
    pub drag: Option<GuiSheetDrag>,
    pub styles: GuiDimensionStyles,
    pub table: Option<GuiSelectedTable>,
}

/// The general table that the user selected on the sheet or in the browser.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct GuiSelectedTable {
    pub name: String,
    /// The source file has other rows than the table.
    pub is_outdated: bool,
}

/// The dimension styles that the ribbon offers.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct GuiDimensionStyles {
    /// The styles of the drawing other than the style of the standard.
    pub names: Vec<String>,
    /// The style of the selected dimension; `None` is the style of the standard.
    pub assigned: Option<String>,
    /// A dimension is selected.
    pub can_assign: bool,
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
    /// The opposite corner, when the user drew a box.
    pub from_mm: Option<[f64; 2]>,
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
    pub(super) zoom: f32,
    pub(super) offset: [f32; 2],
    pointer: [f32; 2],
    fits: u32,
    pub(super) history: SheetHistory,
    drawn_box: SheetBox,
}

impl Default for SheetView {
    fn default() -> Self {
        Self {
            drawing: None,
            zoom: 1.,
            offset: [0.; 2],
            pointer: [0.; 2],
            fits: 0,
            history: SheetHistory::default(),
            drawn_box: SheetBox::default(),
        }
    }
}

/// One sheet in its window during one frame.
struct ShownSheet<'a> {
    drawing: u64,
    scene: &'a SheetScene,
    area: WorkspaceArea,
    placement: SheetPlacement,
    /// The running command; it works only on the drawing in front.
    tool: Option<&'a GuiSheetTool>,
}

impl ShownSheet<'_> {
    fn drag(&self) -> Option<GuiSheetDrag> {
        self.tool.and_then(|tool| tool.drag)
    }

    fn draws_box(&self) -> bool {
        self.drag() == Some(GuiSheetDrag::Box)
    }

    /// A click at the pointer, without the text below it.
    fn pick(&self, ui: &Ui) -> GuiSheetPick {
        GuiSheetPick {
            drawing: self.drawing,
            sheet_mm: self.placement.to_sheet(ui.io().mouse_pos),
            mm_per_pixel: self.placement.pixels_per_mm.recip(),
            double_click: ui.is_mouse_double_clicked(MouseButton::Left),
            from_mm: None,
            text: None,
        }
    }

    fn pick_with_text(&self, ui: &Ui) -> GuiSheetPick {
        GuiSheetPick {
            text: text_at(ui, self.placement, self.scene),
            ..self.pick(ui)
        }
    }

    fn paint(&self, ui: &Ui, drawn_box: Option<GuiSheetMark>) {
        let area = self.area;
        let list = ui.get_window_draw_list();
        list.with_clip_rect_intersect([area.left, area.top], [area.right, area.bottom], || {
            let painter = SheetPainter::new(ui, &list, self.placement);
            painter.paint(self.scene, self.tool.map_or(&[], |tool| &tool.preview));
            painter.paint_marks(self.tool.map_or(&[], |tool| &tool.marks));
            painter.paint_marks(drawn_box.as_slice());
            let selected = self.tool.map_or("", |tool| &tool.selected_text);
            painter.paint_selection(self.scene, selected);
        });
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
        self.start_drawing(drawing);
        let scene = match state.drawing_sheets.get(&drawing) {
            Some(Ok(scene)) => scene,
            Some(Err(issue)) => return centered_text(ui, area, issue),
            None => return centered_text(ui, area, "The sheet is not ready."),
        };
        let tool = (state.document == Some(drawing)).then_some(&state.sheet_tool);
        self.show_scene(ui, (area, drawing, scene), tool, actions);
    }

    fn show_scene(
        &mut self,
        ui: &Ui,
        (area, drawing, scene): (WorkspaceArea, u64, &SheetScene),
        tool: Option<&GuiSheetTool>,
        actions: &mut Vec<GuiShellAction>,
    ) {
        self.follow_view_requests(tool, actions);
        let under_pointer = ui.is_window_hovered() && contains(area, ui.io().mouse_pos);
        if under_pointer {
            self.navigate(ui, (area, scene.size_mm), moves_of(tool));
        }
        let shown = self.shown_sheet(area, drawing, scene, tool);
        shown.paint(ui, self.follow_drawn_box(ui, &shown));
        if under_pointer {
            self.report_pointer(ui, &shown, actions);
        }
    }

    fn shown_sheet<'a>(
        &self,
        area: WorkspaceArea,
        drawing: u64,
        scene: &'a SheetScene,
        tool: Option<&'a GuiSheetTool>,
    ) -> ShownSheet<'a> {
        let placement = self.placement(area, scene.size_mm);
        ShownSheet {
            drawing,
            scene,
            area,
            placement,
            tool,
        }
    }

    /// The zoom and the position belong to one drawing.
    fn start_drawing(&mut self, drawing: u64) {
        if self.drawing != Some(drawing) {
            *self = Self::default();
            self.drawing = Some(drawing);
        }
    }

    fn follow_view_requests(
        &mut self,
        tool: Option<&GuiSheetTool>,
        actions: &mut Vec<GuiShellAction>,
    ) {
        let Some(tool) = tool else { return };
        self.fit_on_request(tool.fits);
        if !self.return_on_request(tool.returns) {
            let none = "Previous View: there is no earlier view";
            let prompt = GuiViewCommand::Prompt(Some(none));
            actions.push(GuiShellAction::ViewCommand(prompt));
        }
    }

    /// The box that the user draws now, until the left button is up.
    fn follow_drawn_box(&mut self, ui: &Ui, shown: &ShownSheet<'_>) -> Option<GuiSheetMark> {
        let left = MouseButton::Left;
        let holds = ui.is_mouse_down(left) || ui.is_mouse_released(left);
        if !shown.draws_box() || !holds {
            self.drawn_box.forget();
        }
        self.drawn_box
            .mark(shown.placement.to_sheet(ui.io().mouse_pos))
    }

    fn report_pointer(
        &mut self,
        ui: &Ui,
        shown: &ShownSheet<'_>,
        actions: &mut Vec<GuiShellAction>,
    ) {
        let pointer = ui.io().mouse_pos;
        let moved = std::mem::replace(&mut self.pointer, pointer) != pointer;
        if moved && shown.tool.is_some_and(|tool| tool.follows_pointer) {
            let pt = shown.placement.to_sheet(pointer);
            actions.push(GuiShellAction::PointAtSheet(shown.drawing, pt));
        }
        self.report_pointer_clicks(ui, shown, actions);
    }

    fn report_pointer_clicks(
        &mut self,
        ui: &Ui,
        shown: &ShownSheet<'_>,
        actions: &mut Vec<GuiShellAction>,
    ) {
        if shown.draws_box() {
            let pick = self.drawn_box.take(ui, shown.pick(ui));
            actions.extend(pick.map(GuiShellAction::PickSheet));
        } else if shown.drag().is_none() && ui.is_mouse_clicked(MouseButton::Left) {
            actions.push(GuiShellAction::PickSheet(shown.pick_with_text(ui)));
        }
        if ui.is_mouse_clicked(MouseButton::Right) {
            actions.push(GuiShellAction::OpenSheetMenu(shown.pick_with_text(ui)));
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
            self.fit();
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

/// A tool that draws a box does not move the sheet.
fn moves_of(tool: Option<&GuiSheetTool>) -> Option<GuiSheetDrag> {
    let drag = tool.and_then(|tool| tool.drag);
    drag.filter(|drag| *drag != GuiSheetDrag::Box)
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
