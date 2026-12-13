// SPDX-License-Identifier: GPL-2.0-only

use super::*;
use oblikovati_api::types::NewFileMetadata;
use oblikovati_model::identity::FileIdentity;

impl<O: TransactionObserver, W: WorkspaceObserver, F: DocumentFiles> FileWorkspace<O, W, F> {
    /// Write an independent copy; the original path, identity and dirty state do not change.
    /// Example: `let copy_identity = host.save_copy(id, target_path, None, "alpha", source)?;`.
    pub fn save_copy(
        &mut self,
        id: u64,
        requested: &Path,
        metadata: Option<&NewFileMetadata>,
        version: &str,
        source: &mut dyn GuidSource,
    ) -> Result<FileIdentity, FileWorkspaceError> {
        self.retained_file(id)?.require_full_content(id)?;
        let destination = self.unowned_destination(requested)?;
        let references = self.owned_assembly_references(id);
        let original = self.retained.get_mut(&id).expect("validated binding");
        let staged = take_assembly_view(original, &destination)?;
        let mut package = copy_package(original, metadata)?;
        let mut target = ParameterPackageTarget::new(&mut package, &destination, &mut self.files)
            .with_assembly_references(references)
            .with_drawing_views(original.drawing_views.clone())
            .with_assembly_view(staged);
        self.workspace
            .save_copy(id, version, source, &mut target)
            .map_err(FileWorkspaceError::Save)
    }
}

fn copy_package(
    file: &RetainedFile,
    metadata: Option<&NewFileMetadata>,
) -> Result<DocumentPackage, FileWorkspaceError> {
    let name = name::saved_name(file, file.path.as_deref().unwrap_or(Path::new("")));
    let mut package = file.package.with_display_name(&name);
    if let Some(camera) = &file.saved_camera {
        let raw = package
            .raw()
            .with_saved_camera(Some(camera))
            .map_err(FileWorkspaceError::Package)?;
        package = package.with_raw(raw);
    }
    Ok(metadata.map_or_else(
        || package.clone(),
        |metadata| package.with_copy_metadata(metadata),
    ))
}
