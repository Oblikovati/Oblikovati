// SPDX-License-Identifier: GPL-2.0-only
//! The materials and the appearances of the project are on disk as soon as they change (#4429).

use crate::workspace::Workspace;
use oblikovati_assets::{AssetCodec, ProjectAssetLibrary};
use oblikovati_storage::DocumentFiles;
use std::path::Path;

impl<F: DocumentFiles> Workspace<F> {
    /// Use the changed library, and write it into the design data of the project first. A library
    /// that cannot be written is refused, and the last one stays. A project without a folder for
    /// its design data keeps the change for this session only.
    pub(crate) fn keep_project_assets(&mut self, next: ProjectAssetLibrary) -> Result<(), String> {
        let before = &self.state.preferences().project_assets;
        if let Some(folder) = self.state.project.design_data() {
            write_changes(folder, (before, &next), &mut self.files)?;
        }
        self.state.preferences_mut().project_assets = next;
        Ok(())
    }
}

/// Each family has its own file, and a write of one expects that the other did not change.
fn write_changes<F: DocumentFiles>(
    folder: &Path,
    (before, next): (&ProjectAssetLibrary, &ProjectAssetLibrary),
    files: &mut F,
) -> Result<(), String> {
    if before == next {
        return Ok(());
    }
    if before.materials().ordered().eq(next.materials().ordered()) {
        AssetCodec::persist_project_appearances(folder, before, next, files)
    } else {
        AssetCodec::persist_project_materials(folder, before, next, files)
    }
}
