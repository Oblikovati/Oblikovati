// SPDX-License-Identifier: GPL-2.0-only
//! The active project: its `.opj` file and the asset library in its design data (#4439).

use crate::{
    project::DesignProject,
    project_file::{
        ProjectRecord, decode_project, decode_record, encode_project, require_project_extension,
    },
    types::WorkspaceError,
    workspace::Workspace,
    workspace_io::commit_bytes,
};
use oblikovati_assets::{AssetCodec, ProjectAssetLibrary};
use oblikovati_storage::{DocumentFiles, create_file};
use std::path::{Path, PathBuf};

impl<F: DocumentFiles> Workspace<F> {
    /// Load a `.opj` design project file and its asset library, and make it the active project.
    /// A project with a library that cannot be read is refused, and the last project stays.
    ///
    /// # Example
    /// ```no_run
    /// let mut ws = oblikovati_workspace::Workspace::new(oblikovati_workspace::MemoryDocumentFiles::default());
    /// let _ = ws.load_project_file(std::path::Path::new("project.opj"));
    /// ```
    pub fn load_project_file(&mut self, path: &Path) -> Result<(), WorkspaceError> {
        let project = self.read_project_file(path)?;
        let assets = self.assets_of_project(&project)?;
        self.activate_project(project, assets);
        Ok(())
    }

    /// Read a `.opj` project file. The active project does not change.
    ///
    /// # Example
    /// ```no_run
    /// let mut ws = oblikovati_workspace::Workspace::new(oblikovati_workspace::MemoryDocumentFiles::default());
    /// let other = ws.read_project_file(std::path::Path::new("other.opj")).unwrap();
    /// assert_eq!(other.name(), "Other");
    /// ```
    pub fn read_project_file(&mut self, path: &Path) -> Result<DesignProject, WorkspaceError> {
        let (canonical, bytes) = self.read_canonical(path)?;
        decode_project(&canonical, &bytes)
    }

    /// Write the file of a new project and return its full path. A file that is already there is
    /// refused and stays as it is. The active project does not change.
    ///
    /// # Example
    /// ```
    /// use oblikovati_workspace::{DesignProject, MemoryDocumentFiles, Workspace};
    /// use std::path::Path;
    /// let mut workspace = Workspace::new(MemoryDocumentFiles::default());
    /// let gears = DesignProject::new("Gears", "/work");
    /// let file = workspace.create_project_file(Path::new("/work/Gears.opj"), &gears).unwrap();
    /// workspace.load_project_file(&file).unwrap();
    /// assert_eq!(workspace.project().name(), "Gears");
    /// ```
    pub fn create_project_file(
        &mut self,
        file: &Path,
        project: &DesignProject,
    ) -> Result<PathBuf, WorkspaceError> {
        require_project_extension(file)?;
        let refuse = |cause| project_io_error(file, &cause);
        let full = self.files.save_path(file).map_err(refuse)?;
        let (bytes, _) = encode_project(&full, project, &ProjectRecord::default())?;
        create_file(&full, &bytes, &mut self.files).map_err(refuse)?;
        Ok(full)
    }

    /// Write the changes of a project into its file, which must exist. When it is the file of the
    /// active project, the workspace uses the changes immediately.
    ///
    /// # Example
    /// ```
    /// use oblikovati_workspace::{DesignProject, MemoryDocumentFiles, Workspace};
    /// use std::path::Path;
    /// let mut workspace = Workspace::new(MemoryDocumentFiles::default());
    /// let mut gears = DesignProject::new("Gears", "/work");
    /// let file = workspace.create_project_file(Path::new("/work/Gears.opj"), &gears).unwrap();
    /// gears.add_library_path("/work/bearings");
    /// workspace.save_project_file(&file, &gears).unwrap();
    /// ```
    pub fn save_project_file(
        &mut self,
        file: &Path,
        project: &DesignProject,
    ) -> Result<(), WorkspaceError> {
        require_project_extension(file)?;
        let (full, bytes) = self.read_canonical(file)?;
        let before = decode_record(&full, &bytes)?;
        let (bytes, saved) = encode_project(&full, project, &before)?;
        if self.project().file() != Some(full.as_path()) {
            commit_bytes(&mut self.files, &full, &bytes)?;
            return Ok(());
        }
        // The library is read first: a library that is refused must not leave a changed file.
        let assets = self.assets_of_project(&saved)?;
        commit_bytes(&mut self.files, &full, &bytes)?;
        self.activate_project(saved, assets);
        Ok(())
    }

    fn assets_of_project(
        &mut self,
        project: &DesignProject,
    ) -> Result<ProjectAssetLibrary, WorkspaceError> {
        AssetCodec::load_project_asset_library(project.design_data(), &mut self.files)
            .map_err(WorkspaceError::Codec)
    }

    fn activate_project(&mut self, project: DesignProject, assets: ProjectAssetLibrary) {
        self.state.project = project;
        self.state.preferences_mut().project_assets = assets;
    }
}

fn project_io_error(file: &Path, cause: &std::io::Error) -> WorkspaceError {
    WorkspaceError::Io(format!("project file {}: {cause}", file.display()))
}
