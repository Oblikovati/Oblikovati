// SPDX-License-Identifier: GPL-2.0-only
//! The dialogs behind Other in the line type list: select a type, load a type from a definition
//! file, and find that file. Each dialog is above the one that opened it.

use super::{GuiCurveFormatAction as Ask, GuiCurveFormatWindow, GuiLineTypeRow};
use crate::accessible_controls::AccessibleControls;
use crate::application::document_saving::folder_browser::{
    DialogEnd, DialogEscape, FileTypeList, FolderBrowser, dialog_buttons, file_name_field,
    file_type_field, full_path,
};
use crate::application::file_system::NativeFolders;
use crate::declarative::operation_dialogs::modal_frame::ModalFrame;
use imgui::Ui;
use std::rc::Rc;

const SELECT_WINDOW: &str = "Select Line Type";
const LOAD_WINDOW: &str = "Load Line Types";
const FILE_WINDOW: &str = "Open Line Type File";
const LIST_SIZE: [f32; 2] = [440., 380.];
const FILE_SIZE: [f32; 2] = [760., 500.];
/// The place below a list for the buttons.
const BUTTON_ROWS: f32 = 48.;
/// The definition file that the recorded application proposes (scenario geometry-format-15).
const FIRST_FILE_NAME: &str = "acadiso";
const BY_LAYER: &str = "By Layer";
const STANDARD_TYPES: [&str; 16] = [
    BY_LAYER,
    "Continuous",
    "Dashed",
    "Dash Space",
    "Long Dash Dotted",
    "Long Dash Double Dot",
    "Long Dash Triple Dot",
    "Dotted",
    "Chain",
    "Double Dash Chain",
    "Dash Double Dot",
    "Dash Dot",
    "Double Dash Dot",
    "Double Dash Double Dot",
    "Triple Dash Dot",
    "Double Dash Triple Dot",
];

/// The window that selects a line type, with the windows that it opens.
#[derive(Default)]
pub(super) struct LineTypeDialogs {
    is_new: bool,
    selected: Option<String>,
    load: LoadDialog,
    escape: DialogEscape,
}

impl LineTypeDialogs {
    pub(super) fn open(&mut self) {
        self.is_new = true;
        self.selected = None;
    }

    /// Open each window above the one before it.
    #[cfg(test)]
    pub(super) fn open_all(&mut self) {
        self.open();
        self.load.open();
        self.load.file.open();
    }

    pub(super) fn draw(&mut self, ui: &Ui, shown: &GuiCurveFormatWindow, asked: &mut Vec<Ask>) {
        let frame = ModalFrame {
            title: SELECT_WINDOW,
            size: LIST_SIZE,
            is_new: std::mem::take(&mut self.is_new),
        };
        let end = frame.draw(ui, || self.contents(ui, shown, asked));
        if matches!(end, Some(DialogEnd::Accepted)) {
            let name = self.selected.take().filter(|name| name != BY_LAYER);
            asked.push(Ask::SetLineType(name));
        }
    }

    fn contents(
        &mut self,
        ui: &Ui,
        shown: &GuiCurveFormatWindow,
        asked: &mut Vec<Ask>,
    ) -> Option<DialogEnd> {
        let standard = STANDARD_TYPES.into_iter().map(|name| (name, ""));
        let rows = standard.chain(texts_of(&shown.loaded));
        types_list(ui, "##line-types", rows, &mut self.selected);
        let loads = ui.push_button("Load");
        ui.same_line();
        let end = dialog_buttons(ui, "OK", self.selected.is_some(), false, &mut self.escape);
        if loads {
            self.load.open();
        }
        let name = self.load.draw(ui, shown, asked);
        asked.extend(name.clone().map(Ask::LoadLineType));
        self.selected = name.or(self.selected.take());
        end
    }
}

/// The types of a definition file, and the window that finds the file.
#[derive(Default)]
struct LoadDialog {
    is_new: bool,
    selected: Option<String>,
    file: FileDialog,
    escape: DialogEscape,
}

impl LoadDialog {
    fn open(&mut self) {
        self.is_new = true;
        self.selected = None;
    }

    fn file_row(&mut self, ui: &Ui, file: &str) {
        ui.plain_text("Definition file");
        ui.same_line();
        ui.plain_text(file);
        ui.same_line();
        if ui.push_button("Browse") {
            self.file.open();
        }
    }

    /// The type that the user accepts.
    fn draw(
        &mut self,
        ui: &Ui,
        shown: &GuiCurveFormatWindow,
        asked: &mut Vec<Ask>,
    ) -> Option<String> {
        let frame = ModalFrame {
            title: LOAD_WINDOW,
            size: LIST_SIZE,
            is_new: std::mem::take(&mut self.is_new),
        };
        let end = frame.draw(ui, || self.contents(ui, shown, asked))?;
        let accepted = matches!(end, DialogEnd::Accepted);
        self.selected.take().filter(|_| accepted)
    }

    fn contents(
        &mut self,
        ui: &Ui,
        shown: &GuiCurveFormatWindow,
        asked: &mut Vec<Ask>,
    ) -> Option<DialogEnd> {
        self.file_row(ui, &shown.file);
        ui.plain_text("Available line types");
        let rows = texts_of(&shown.available);
        types_list(ui, "##available-types", rows, &mut self.selected);
        let end = dialog_buttons(ui, "OK", self.selected.is_some(), false, &mut self.escape);
        if let Some(path) = self.file.draw(ui) {
            asked.push(Ask::ReadLineTypes(path));
            self.selected = None;
        }
        end
    }
}

fn texts_of(rows: &[GuiLineTypeRow]) -> impl Iterator<Item = (&str, &str)> {
    rows.iter().map(|row| (&*row.name, &*row.description))
}

/// The window that finds a definition file. It starts in the folder of the last accepted file.
#[derive(Default)]
struct FileDialog {
    is_new: bool,
    folder: Option<String>,
    browser: Option<FolderBrowser>,
    name: String,
    file_type: usize,
    escape: DialogEscape,
}

impl FileDialog {
    fn open(&mut self) {
        let mut browser = FolderBrowser::new(Rc::new(NativeFolders));
        if let Some(folder) = &self.folder {
            browser.folder.clone_from(folder);
        }
        browser.refresh();
        self.browser = Some(browser);
        self.name = FIRST_FILE_NAME.into();
        self.file_type = 0;
        self.is_new = true;
    }

    /// The path of the accepted file.
    fn draw(&mut self, ui: &Ui) -> Option<String> {
        let frame = ModalFrame {
            title: FILE_WINDOW,
            size: FILE_SIZE,
            is_new: std::mem::take(&mut self.is_new),
        };
        let end = frame.draw(ui, || self.contents(ui))?;
        let folder = self.browser.take()?.folder;
        if !matches!(end, DialogEnd::Accepted) {
            return None;
        }
        let path = full_path(&folder, &file_name(self.name.trim()));
        self.folder = Some(folder_of(&path).unwrap_or(folder));
        Some(path)
    }

    fn contents(&mut self, ui: &Ui) -> Option<DialogEnd> {
        let types = FileTypeList::line_types();
        let browser = self.browser.as_mut()?;
        if let Some(name) = browser.controls(ui, "Look in", types.filter(self.file_type)) {
            self.name = name;
        }
        ui.separator();
        let entered = file_name_field(ui, &mut self.name);
        file_type_field(ui, &types, &mut self.file_type);
        let can_open = !self.name.trim().is_empty();
        dialog_buttons(ui, "Open", can_open, entered, &mut self.escape)
    }
}

/// The folder of an accepted file: the user can also write a complete path as the name.
fn folder_of(path: &str) -> Option<String> {
    let folder = std::path::Path::new(path).parent()?;
    Some(folder.display().to_string())
}

/// The user can write the name of a definition file without its end.
fn file_name(typed: &str) -> String {
    match std::path::Path::new(typed).extension() {
        Some(_) => typed.to_owned(),
        None => format!("{typed}.lin"),
    }
}

/// A list of types; a click selects one.
fn types_list<'a>(
    ui: &Ui,
    id: &str,
    rows: impl Iterator<Item = (&'a str, &'a str)>,
    selected: &mut Option<String>,
) {
    let height = ui.content_region_avail()[1] - BUTTON_ROWS;
    let region = crate::widget_abi::scroll_region(ui, id, [0., height]);
    for (name, description) in rows.take_while(|_| region.visible) {
        let is_selected = selected.as_deref() == Some(name);
        if ui.choice_row_config(name).selected(is_selected).build() {
            *selected = Some(name.to_owned());
        }
        if !description.is_empty() {
            ui.same_line_with_pos(LIST_SIZE[0] / 2.);
            ui.muted_text(description);
        }
    }
}

#[cfg(test)]
#[path = "line_types_tests.rs"]
mod tests;
