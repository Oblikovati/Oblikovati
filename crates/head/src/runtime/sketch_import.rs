// SPDX-License-Identifier: GPL-2.0-only
//! Import Points and Import AutoCAD drawing (#4430): the file, its options, and one step of Undo.

use super::DesktopRuntime;
use oblikovati_gui::{
    GuiDrawingImport, GuiPointForm, GuiShellAction, GuiSketchImportAction as Ask,
    GuiSketchImportPage as Page, GuiSketchImportWindow,
};
use oblikovati_workspace::{DocumentFiles, WorkspaceError};
use std::path::Path;

const COMMANDS: [(&str, &str, Page); 2] = [
    ("Sketch.ImportPoints", "Import Points", Page::Points),
    ("Sketch.InsertAcad", "Import AutoCAD Drawing", Page::Drawing),
];

/// The open window, the selected drawing, and why the application refused the last file.
#[derive(Default)]
pub(super) struct SketchImportSession {
    page: Option<Page>,
    drawing: String,
    refusal: Option<String>,
}

impl<F: DocumentFiles> DesktopRuntime<F> {
    /// Open the file window of an import. False for each other command.
    pub(super) fn try_sketch_import_command(&mut self, command: &str) -> Result<bool, String> {
        let found = COMMANDS.iter().find(|(name, ..)| *name == command);
        let Some((_, title, page)) = found else {
            return Ok(false);
        };
        if self.active_sketch().is_none() {
            return Err(format!(
                "{title}: expected an open 2D sketch; edit a sketch first"
            ));
        }
        self.dismiss_all_domain_panels(true);
        self.shell.close_property_panel();
        self.frame.sketch_import = SketchImportSession {
            page: Some(*page),
            ..Default::default()
        };
        self.status_message = (*title).into();
        Ok(true)
    }

    /// Use a control of the import windows; `None` for each other action.
    pub(super) fn sketch_import_action(
        &mut self,
        action: &GuiShellAction,
    ) -> Option<Result<(), String>> {
        let GuiShellAction::SketchImport(asked) = action else {
            return None;
        };
        Some(self.use_sketch_import(asked))
    }

    fn use_sketch_import(&mut self, asked: &Ask) -> Result<(), String> {
        match asked {
            Ask::ImportPoints { path, form } => return self.import_points(Path::new(path), *form),
            Ask::ImportDrawing(options) => return self.import_drawing(options),
            Ask::OpenDrawing(path) => self.open_drawing_options(path),
            Ask::CloseRefusal => self.frame.sketch_import.refusal = None,
            Ask::Cancel => self.close_sketch_import(),
        }
        Ok(())
    }

    fn import_points(&mut self, path: &Path, form: GuiPointForm) -> Result<(), String> {
        let imported = match form {
            GuiPointForm::Points => self.workspace.import_sketch_points(path),
            GuiPointForm::Lines => self.workspace.import_sketch_point_lines(path),
            GuiPointForm::Spline => self.workspace.import_sketch_point_spline(path),
        };
        self.end_sketch_import(imported)
    }

    fn import_drawing(&mut self, options: &GuiDrawingImport) -> Result<(), String> {
        let path = self.frame.sketch_import.drawing.clone();
        let conversion = [
            options.joins_ends,
            options.relates_curves,
            options.parametric,
        ];
        let imported =
            self.workspace
                .import_sketch_drawing(Path::new(&path), options.unit, conversion);
        self.end_sketch_import(imported)
    }

    fn open_drawing_options(&mut self, path: &str) {
        let unit = self.workspace.drawing_file_unit(Path::new(path));
        let session = &mut self.frame.sketch_import;
        match unit {
            Ok(unit) => {
                session.page = Some(Page::DrawingOptions(unit));
                session.drawing = path.to_owned();
            }
            Err(cause) => session.refusal = Some(cause.to_string()),
        }
    }

    /// A refused file keeps its window, thus the user can correct the name or the options.
    fn end_sketch_import(&mut self, imported: Result<(), WorkspaceError>) -> Result<(), String> {
        if let Err(cause) = imported {
            self.frame.sketch_import.refusal = Some(cause.to_string());
            return Ok(());
        }
        self.close_sketch_import();
        self.sync_display_from_workspace().map(drop)
    }

    fn close_sketch_import(&mut self) {
        self.frame.sketch_import = Default::default();
        self.status_message = self.resting_status();
    }

    /// The import window reads Escape itself.
    pub(super) fn shows_sketch_import(&self) -> bool {
        self.frame.sketch_import.page.is_some()
    }

    /// The open window of an import.
    pub(super) fn sketch_import_window(&self) -> Option<GuiSketchImportWindow> {
        let session = &self.frame.sketch_import;
        Some(GuiSketchImportWindow {
            page: session.page?,
            refusal: session.refusal.clone(),
        })
    }
}

#[cfg(test)]
#[path = "tests/sketch_import_tests.rs"]
mod tests;
