// SPDX-License-Identifier: GPL-2.0-only
//! The file window of Points and ACAD in a 3D sketch.

use super::{
    GuiSketchImportAction as Ask, GuiSketchImportPage as Page, drawing_choice, point_options,
};
use crate::accessible_controls::AccessibleControls;
use crate::application::document_saving::folder_browser::FileTypeList;
use crate::declarative::operation_dialogs::file_chooser::{FileChoice, FileChooser};
use imgui::Ui;

/// The dialog of File -> Open also has the title "Open", thus this one has its own identity.
const WINDOW: &str = "Open##spatial-import";
const POINTS_HELP: &str = "The first sheet has one position in each row: X in column A, Y in column B, and Z in column C.";
const DRAWING_HELP: &str =
    "The curves of an ASCII DXF drawing go on the XY plane of the 3D sketch.";

pub(super) struct SpatialImportUi {
    chooser: FileChooser,
    point_options: point_options::PointOptionsUi,
    shows_help: bool,
}

impl Default for SpatialImportUi {
    fn default() -> Self {
        Self {
            chooser: FileChooser::new(WINDOW, FileTypeList::spatial_workbooks),
            point_options: Default::default(),
            shows_help: false,
        }
    }
}

impl SpatialImportUi {
    /// Draw the file window while `page` is one of the two pages of a 3D sketch. `message` tells
    /// why a file was refused, and is true when the user closed it.
    pub(super) fn draw(
        &mut self,
        ui: &Ui,
        page: Option<Page>,
        message: impl FnOnce(&Ui) -> bool,
    ) -> Vec<Ask> {
        let is_drawing = page == Some(Page::SpatialDrawing);
        let is_wanted = self.follow(page);
        let mut closed = false;
        let choice = self.chooser.draw(ui, is_wanted, |ui| {
            if !is_drawing {
                self.point_options.draw(ui);
            }
            draw_help(ui, is_drawing, &mut self.shows_help);
            closed = message(ui);
        });
        let mut asked: Vec<Ask> = closed.then_some(Ask::CloseRefusal).into_iter().collect();
        asked.extend(choice.map(|choice| self.answer(is_drawing, choice)));
        asked
    }

    /// Offer the files of `page`; true when the window must be open.
    fn follow(&mut self, page: Option<Page>) -> bool {
        self.chooser.offer(match page {
            Some(Page::SpatialDrawing) => FileTypeList::drawings,
            _ => FileTypeList::spatial_workbooks,
        });
        let is_wanted = matches!(page, Some(Page::SpatialPoints | Page::SpatialDrawing));
        self.shows_help &= is_wanted;
        is_wanted
    }

    fn answer(&self, is_drawing: bool, choice: FileChoice) -> Ask {
        let form = self.point_options.accepted();
        match choice {
            FileChoice::Opened(path) if !is_drawing => Ask::ImportPoints { path, form },
            other => drawing_choice(other),
        }
    }
}

fn draw_help(ui: &Ui, is_drawing: bool, shown: &mut bool) {
    *shown ^= ui.sign_button("?##import-help", "Help", [0.0; 2]);
    if *shown {
        ui.plain_text_wrapped(if is_drawing {
            DRAWING_HELP
        } else {
            POINTS_HELP
        });
    }
}
