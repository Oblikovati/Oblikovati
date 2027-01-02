// SPDX-License-Identifier: GPL-2.0-only
//! Import Points and Import AutoCAD drawing (#4430): the file, its options, and one step of Undo.

use super::DesktopRuntime;
use oblikovati_gui::{
    GuiDrawingImport, GuiPointForm, GuiShellAction, GuiSketchImportAction as Ask,
    GuiSketchImportPage as Page, GuiSketchImportWindow,
};
use oblikovati_workspace::{DocumentFiles, WorkspaceError};
use std::path::Path;

const COMMANDS: [(&str, &str, Page); 4] = [
    ("Sketch.ImportPoints", "Import Points", Page::Points),
    ("Sketch.InsertAcad", "Import AutoCAD Drawing", Page::Drawing),
    (
        "Sketch3D.ImportPoints",
        "Import Points",
        Page::SpatialPoints,
    ),
    (
        "Sketch3D.InsertAcad",
        "Import AutoCAD Drawing",
        Page::SpatialDrawing,
    ),
];

/// The open window, the selected drawing, and why the application refused the last file.
#[derive(Default)]
pub(super) struct SketchImportSession {
    page: Option<Page>,
    drawing: String,
    is_spatial: bool,
    refusal: Option<String>,
}

impl<F: DocumentFiles> DesktopRuntime<F> {
    /// Open the file window of an import. False for each other command.
    pub(super) fn try_sketch_import_command(&mut self, command: &str) -> Result<bool, String> {
        let found = COMMANDS.iter().find(|(name, ..)| *name == command);
        let Some((_, title, page)) = found else {
            return Ok(false);
        };
        let is_spatial = matches!(page, Page::SpatialPoints | Page::SpatialDrawing);
        self.require_import_sketch(title, is_spatial)?;
        self.dismiss_all_domain_panels(true);
        self.shell.close_property_panel();
        self.frame.sketch_import = SketchImportSession {
            page: Some(*page),
            is_spatial,
            ..Default::default()
        };
        self.status_message = (*title).into();
        Ok(true)
    }

    fn require_import_sketch(&self, title: &str, is_spatial: bool) -> Result<(), String> {
        let (is_open, kind) = match is_spatial {
            true => (self.open_spatial_sketch().is_some(), "3D"),
            false => (self.active_sketch().is_some(), "2D"),
        };
        if !is_open {
            return Err(format!(
                "{title}: expected an open {kind} sketch; edit a sketch first"
            ));
        }
        Ok(())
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
        let ws = &mut self.workspace;
        let imported = match (form, self.frame.sketch_import.is_spatial) {
            (GuiPointForm::Points, false) => ws.import_sketch_points(path),
            (GuiPointForm::Lines, false) => ws.import_sketch_point_lines(path),
            (GuiPointForm::Spline, false) => ws.import_sketch_point_spline(path),
            (GuiPointForm::Points, true) => ws.import_spatial_points(path),
            (GuiPointForm::Lines, true) => ws.import_spatial_lines(path),
            (GuiPointForm::Spline, true) => ws.import_spatial_spline(path),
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
        let (ws, path) = (&mut self.workspace, Path::new(&path));
        let imported = match self.frame.sketch_import.is_spatial {
            true => ws.import_spatial_drawing(path, options.unit, conversion),
            false => ws.import_sketch_drawing(path, options.unit, conversion),
        };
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
