// SPDX-License-Identifier: GPL-2.0-only
//! The click that places the copies, and the files and components that it makes.

use super::CopyWindow;
use crate::runtime::DesktopRuntime;
use oblikovati_foundation::{DocumentId, Vec3};
use oblikovati_gui::{GuiCopyKind, GuiCopyStatus};
use oblikovati_workspace::{DocumentFiles, WorkspaceError};
use std::path::PathBuf;

/// The source, its new file, and the name of the copy without a number.
type Copies = Vec<(u64, Option<PathBuf>, String)>;

impl<F: DocumentFiles> DesktopRuntime<F> {
    pub(in crate::runtime) fn places_copies(&self) -> bool {
        self.copy_window_in_front().is_some_and(|it| it.is_placing)
    }

    /// The first component goes to the cursor, and the others keep their distance to it.
    pub(super) fn copy_shift(
        &self,
        window: &CopyWindow,
        pixel: [i32; 2],
    ) -> Result<[f64; 3], String> {
        let first = window.included().next();
        let first = first.ok_or("Place components: expected a component to copy")?;
        let from = [3, 7, 11].map(|cell| first.placement.transform.cells[cell]);
        let to = self.point_beside(pixel, self.current_camera.target)?;
        Ok(Vec3::sub(to, from))
    }

    pub(in crate::runtime) fn place_copies_at(&mut self, pixel: [i32; 2]) -> Result<(), String> {
        let window = self.copy_window_in_front();
        let window = window.ok_or("Place components: expected components to place")?;
        let shift = self.copy_shift(window, pixel)?;
        self.finish_copies(shift)
    }

    pub(super) fn finish_copies(&mut self, shift: [f64; 3]) -> Result<(), String> {
        let window = self.frame.copies.take();
        let window = window.ok_or("Copy Components: expected an open window")?;
        self.clear_model_items();
        self.status_message = "Ready".into();
        let made = self.make_copies(&window, shift);
        // The files that are made already stay, thus the view must show the state after a failure.
        self.sync_display_from_workspace()?;
        made.map_err(|cause| cause.to_string())
    }

    fn make_copies(&mut self, window: &CopyWindow, shift: [f64; 3]) -> Result<(), WorkspaceError> {
        self.write_component_files(window)?;
        let (assembly, copies) = self.target_of_copies(window)?;
        let options = (window.draft.relationships, window.draft.grounded);
        let workspace = &mut self.workspace;
        let placed = match &window.plane {
            Some((_, plane)) => {
                workspace.place_component_mirrors(assembly, &copies, *plane, options)?
            }
            None => workspace.place_component_copies(assembly, &copies, shift, options)?,
        };
        if window.draft.new_assembly {
            workspace.keep_only_components(assembly, &placed)?;
            let _ = workspace.save_document(assembly, &self.version, &mut self.guids)?;
        }
        Ok(())
    }

    fn write_component_files(&mut self, window: &CopyWindow) -> Result<(), WorkspaceError> {
        for output in window.outputs.rows.iter().skip(1) {
            let path = output.path();
            let target = (path.as_path(), output.display.as_str());
            let mut rows = window.included();
            let source = rows.find(|row| row.document == output.document);
            let (workspace, version, guids) = (&mut self.workspace, &self.version, &mut self.guids);
            match (window.kind, source) {
                (GuiCopyKind::Mirror, Some(row)) => {
                    let from = (window.assembly, row.id);
                    workspace.mirror_component_file(from, target, version, guids)?;
                }
                _ => workspace.copy_document_file(output.document, target, version, guids)?,
            }
        }
        Ok(())
    }

    /// The assembly that gets the copies. A new assembly starts as a copy of the open one, and its
    /// components have the same order but other numbers.
    fn target_of_copies(
        &mut self,
        window: &CopyWindow,
    ) -> Result<(DocumentId, Copies), WorkspaceError> {
        let copies: Copies = window.included().map(|row| copy_of(window, row)).collect();
        let Some(output) = window.outputs.rows.first().filter(|row| row.is_new) else {
            return Ok((window.assembly, copies));
        };
        let path = output.path();
        let target = (path.as_path(), output.display.as_str());
        let (workspace, version, guids) = (&mut self.workspace, &self.version, &mut self.guids);
        let before = workspace.component_ids(window.assembly)?;
        workspace.copy_document_file(window.assembly, target, version, guids)?;
        let opened = workspace.open_document(&path, version, guids)?;
        let after = workspace.component_ids(opened)?;
        Ok((opened, renumber_copies(copies, &before, &after)?))
    }
}

fn renumber_copies(
    copies: Copies,
    before: &[u64],
    after: &[u64],
) -> Result<Copies, WorkspaceError> {
    copies
        .into_iter()
        .map(|(source, file, name)| {
            let id = before
                .iter()
                .position(|id| *id == source)
                .and_then(|index| after.get(index).copied())
                .ok_or_else(|| {
                    WorkspaceError::Invalid(format!(
                        "component {source}: expected the component in the new assembly"
                    ))
                })?;
            Ok((id, file, name))
        })
        .collect()
}

fn copy_of(window: &CopyWindow, row: &super::CopyRow) -> (u64, Option<PathBuf>, String) {
    let mut new = window.outputs.rows.iter().skip(1);
    let output = new.find(|it| it.document == row.document);
    let output = output.filter(|_| row.status == GuiCopyStatus::NewFile);
    let stem = row
        .name
        .rsplit_once(':')
        .map_or(row.name.as_str(), |it| it.0);
    let name = output.map_or(stem, |it| it.display.as_str());
    (row.id, output.map(|it| it.path()), name.to_owned())
}
