// SPDX-License-Identifier: GPL-2.0-only
//! The windows of Import Points and Import AutoCAD drawing (#4430): the file, its options, and why
//! the application refused the file.

mod drawing_options;
mod point_options;
mod spatial;
#[cfg(test)]
mod tests;

use super::file_chooser::{FileChoice, FileChooser};
use crate::accessible_controls::AccessibleControls;
use crate::application::document_saving::folder_browser::FileTypeList;
use crate::{GuiCommandState, GuiShellAction};
use imgui::Ui;

const POINTS: &str = "Open Points";
const DRAWING: &str = "Open Drawing";
const REFUSED: &str = "Import Warning";

/// What the positions of a workbook become.
///
/// # Example
/// ```
/// use oblikovati_gui::GuiPointForm;
/// assert_eq!(GuiPointForm::default(), GuiPointForm::Points);
/// ```
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum GuiPointForm {
    #[default]
    Points,
    Lines,
    Spline,
}

/// The accepted options for the curves of a drawing.
///
/// # Example
/// ```
/// use oblikovati_gui::GuiDrawingImport;
/// assert!(GuiDrawingImport::default().unit.is_none(), "the unit of the file");
/// ```
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct GuiDrawingImport {
    /// The unit that the user specified; `None` takes the unit of the file.
    pub unit: Option<&'static str>,
    pub joins_ends: bool,
    pub relates_curves: bool,
    pub parametric: bool,
}

/// What the user does in the windows of an import.
///
/// # Example
/// ```
/// use oblikovati_gui::{GuiShellAction, GuiSketchImportAction};
/// let _ = GuiShellAction::SketchImport(GuiSketchImportAction::Cancel);
/// ```
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum GuiSketchImportAction {
    ImportPoints {
        path: String,
        form: GuiPointForm,
    },
    OpenDrawing(String),
    ImportDrawing(GuiDrawingImport),
    /// The user read why the file was refused.
    CloseRefusal,
    Cancel,
}

/// The open window of an import, and why the application refused the last file.
///
/// # Example
/// ```
/// use oblikovati_gui::{GuiSketchImportPage, GuiSketchImportWindow};
/// let window = GuiSketchImportWindow { page: GuiSketchImportPage::Points, refusal: None };
/// assert_eq!(window.page, GuiSketchImportPage::Points);
/// ```
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GuiSketchImportWindow {
    pub page: GuiSketchImportPage,
    pub refusal: Option<String>,
}

/// The page of an import.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GuiSketchImportPage {
    /// The user selects a workbook.
    Points,
    /// The user selects a drawing.
    Drawing,
    /// The user selects a workbook for the open 3D sketch.
    SpatialPoints,
    /// The user selects a drawing for the open 3D sketch.
    SpatialDrawing,
    /// The options for the selected drawing, with the unit that the file has.
    DrawingOptions(Option<&'static str>),
}

impl GuiSketchImportPage {
    /// The unit of the drawing while its options are open.
    fn drawing_unit(self) -> Option<Option<&'static str>> {
        match self {
            Self::DrawingOptions(found) => Some(found),
            _ => None,
        }
    }
}

pub(crate) struct SketchImportUi {
    points: FileChooser,
    point_options: point_options::PointOptionsUi,
    drawing: FileChooser,
    drawing_options: drawing_options::DrawingOptionsUi,
    spatial: spatial::SpatialImportUi,
    tells_refusal: bool,
}

impl Default for SketchImportUi {
    fn default() -> Self {
        Self {
            points: FileChooser::new(POINTS, FileTypeList::workbooks),
            point_options: Default::default(),
            drawing: FileChooser::new(DRAWING, FileTypeList::drawings),
            drawing_options: Default::default(),
            spatial: Default::default(),
            tells_refusal: false,
        }
    }
}

impl SketchImportUi {
    pub(crate) fn draw(
        &mut self,
        ui: &Ui,
        state: &GuiCommandState,
        actions: &mut Vec<GuiShellAction>,
    ) {
        let window = state.sketch_import_window.as_ref();
        let page = window.map(|window| window.page);
        let refusal = window.and_then(|window| window.refusal.as_deref());
        let mut asked = Vec::new();
        self.draw_points(ui, (page, refusal), &mut asked);
        self.draw_drawing(ui, (page, refusal), &mut asked);
        let told = &mut self.tells_refusal;
        let message = |ui: &Ui| draw_refusal(ui, refusal, told);
        asked.extend(self.spatial.draw(ui, page, message));
        actions.extend(asked.into_iter().map(GuiShellAction::SketchImport));
    }

    fn draw_points(
        &mut self,
        ui: &Ui,
        (page, refusal): (Option<GuiSketchImportPage>, Option<&str>),
        asked: &mut Vec<GuiSketchImportAction>,
    ) {
        let is_wanted = page == Some(GuiSketchImportPage::Points);
        let (options, told) = (&mut self.point_options, &mut self.tells_refusal);
        let mut closed = false;
        let choice = self.points.draw(ui, is_wanted, |ui| {
            options.draw(ui);
            closed = draw_refusal(ui, refusal, told);
        });
        let form = self.point_options.accepted();
        asked.extend(closed.then_some(GuiSketchImportAction::CloseRefusal));
        asked.extend(choice.map(|choice| match choice {
            FileChoice::Opened(path) => GuiSketchImportAction::ImportPoints { path, form },
            FileChoice::Cancelled => GuiSketchImportAction::Cancel,
        }));
    }

    fn draw_drawing(
        &mut self,
        ui: &Ui,
        (page, refusal): (Option<GuiSketchImportPage>, Option<&str>),
        asked: &mut Vec<GuiSketchImportAction>,
    ) {
        let is_wanted = page == Some(GuiSketchImportPage::Drawing);
        let told = &mut self.tells_refusal;
        let mut closed = false;
        let choice = self.drawing.draw(ui, is_wanted, |ui| {
            closed = draw_refusal(ui, refusal, told);
        });
        asked.extend(choice.map(drawing_choice));
        let found = page.and_then(GuiSketchImportPage::drawing_unit);
        let end = self.drawing_options.draw(ui, found, |ui| {
            closed |= draw_refusal(ui, refusal, told);
        });
        asked.extend(end);
        asked.extend(closed.then_some(GuiSketchImportAction::CloseRefusal));
    }
}

fn drawing_choice(choice: FileChoice) -> GuiSketchImportAction {
    match choice {
        FileChoice::Opened(path) => GuiSketchImportAction::OpenDrawing(path),
        FileChoice::Cancelled => GuiSketchImportAction::Cancel,
    }
}

/// Tell the user above the window of the file why the application refused it. True when the user
/// closed the message; the file and its options stay for a correction.
fn draw_refusal(ui: &Ui, refusal: Option<&str>, told: &mut bool) -> bool {
    if refusal.is_some() && !*told {
        ui.open_popup(REFUSED);
    }
    let was_told = std::mem::replace(told, refusal.is_some());
    let Some(_message) = ui.modal_dialog(REFUSED) else {
        // Escape closed the message.
        return refusal.is_some() && was_told;
    };
    let Some(cause) = refusal else {
        ui.close_current_popup();
        return false;
    };
    ui.plain_text_wrapped(cause);
    ends_message(ui)
}

/// The window below reads the state of the last frame, thus Escape is not for it too.
fn ends_message(ui: &Ui) -> bool {
    let closed = ui.push_button("OK") || ui.is_key_pressed_no_repeat(imgui::Key::Escape);
    if closed {
        ui.close_current_popup();
    }
    closed
}
