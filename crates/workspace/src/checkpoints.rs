// SPDX-License-Identifier: GPL-2.0-only
//! Checkpoints: saved states of a document that the user can open again (#4405).
//!
//! The checkpoints of the user and the automatic ones have a folder each. Thus the limit of the
//! automatic ones can never delete a checkpoint that the user saved.

use crate::{
    derived_sources::attach_derived_sources,
    numbered_saves::file_error,
    open_document::OpenDocument,
    types::WorkspaceError,
    workspace::Workspace,
    workspace_templates::{decode_new_document, extension_of_kind},
};
use oblikovati_api::types::NewFileMetadata;
use oblikovati_foundation::{DocumentId, FileIdentity, GuidSource};
use oblikovati_storage::{DocumentFiles, RawDocumentPackage};
use std::path::{Path, PathBuf};

const USER: &str = "user";
const AUTOMATIC: &str = "auto";

/// One saved state of a document.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Checkpoint {
    /// The file name without its extension.
    pub name: String,
    pub path: PathBuf,
    /// The application saved it by itself, thus a newer one can replace it.
    pub automatic: bool,
}

impl Checkpoint {
    fn of_file(path: PathBuf, automatic: bool) -> Self {
        let name = path.file_stem().unwrap_or_default().to_string_lossy();
        Self {
            name: name.into_owned(),
            path,
            automatic,
        }
    }
}

/// The number after `_cp` in the name of an automatic checkpoint.
fn automatic_number(checkpoint: &Checkpoint) -> u64 {
    let number = checkpoint.name.rsplit_once("_cp");
    number.and_then(|(_, it)| it.parse().ok()).unwrap_or(0)
}

/// A name is one part of a path, thus it cannot put the file into another folder.
fn checked_name(name: &str) -> Result<&str, WorkspaceError> {
    let name = name.trim();
    let is_bad = |c: char| c.is_control() || "/\\:*?\"<>|".contains(c);
    if name.is_empty() || name.starts_with('.') || name.contains(is_bad) {
        return Err(WorkspaceError::Invalid(format!(
            "checkpoint name {name:?}: expected a file name without a path"
        )));
    }
    Ok(name)
}

impl<F: DocumentFiles> Workspace<F> {
    /// The checkpoints of a document below `root`: those of the user by name, then the automatic
    /// ones from the oldest.
    ///
    /// # Example
    /// ```
    /// use oblikovati_foundation::{DocumentKind, SystemGuidSource};
    /// use oblikovati_workspace::{MemoryDocumentFiles, Workspace};
    /// let mut ws = Workspace::new(MemoryDocumentFiles::default());
    /// let id = ws.create_document(DocumentKind::Part, "Hood", "0.171.0", &mut SystemGuidSource).unwrap();
    /// assert!(ws.checkpoints("/checkpoints".as_ref(), id).unwrap().is_empty());
    /// ```
    pub fn checkpoints(
        &mut self,
        root: &Path,
        id: DocumentId,
    ) -> Result<Vec<Checkpoint>, WorkspaceError> {
        let mut found = self.checkpoints_in(root, (id, false))?;
        let mut automatic = self.checkpoints_in(root, (id, true))?;
        automatic.sort_by_key(automatic_number);
        found.append(&mut automatic);
        Ok(found)
    }

    fn checkpoints_in(
        &mut self,
        root: &Path,
        (id, automatic): (DocumentId, bool),
    ) -> Result<Vec<Checkpoint>, WorkspaceError> {
        let folder = self.checkpoint_folder(root, (id, automatic))?;
        let files = self.files.files_in(&folder).map_err(file_error(&folder))?;
        let files = files.into_iter();
        Ok(files
            .map(|path| Checkpoint::of_file(path, automatic))
            .collect())
    }

    /// The identity of the document names the folder, thus an unsaved document has one also.
    fn checkpoint_folder(
        &self,
        root: &Path,
        (id, automatic): (DocumentId, bool),
    ) -> Result<PathBuf, WorkspaceError> {
        let document = self.state.require_document(id)?.guid().to_string();
        let owner = if automatic { AUTOMATIC } else { USER };
        Ok(root.join(document).join(owner))
    }

    /// Save a checkpoint with the name that the user gives. A name that is in use is refused.
    ///
    /// # Example
    /// ```
    /// use oblikovati_foundation::{DocumentKind, SystemGuidSource};
    /// use oblikovati_workspace::{MemoryDocumentFiles, Workspace};
    /// let (mut ws, guids) = (Workspace::new(MemoryDocumentFiles::default()), &mut SystemGuidSource);
    /// let id = ws.create_document(DocumentKind::Part, "Hood", "0.171.0", guids).unwrap();
    /// let root = "/checkpoints".as_ref();
    /// let saved = ws.save_checkpoint(root, (id, "Before the fillet"), "0.171.0", guids).unwrap();
    /// assert_eq!(saved.name, "Before the fillet");
    /// ```
    pub fn save_checkpoint(
        &mut self,
        root: &Path,
        (id, name): (DocumentId, &str),
        version: &str,
        guids: &mut dyn GuidSource,
    ) -> Result<Checkpoint, WorkspaceError> {
        let name = checked_name(name)?;
        let used = self.checkpoints_in(root, (id, false))?;
        if used.iter().any(|it| it.name == name) {
            return Err(WorkspaceError::Invalid(format!(
                "checkpoint name {name:?}: expected a name that no checkpoint has"
            )));
        }
        self.write_checkpoint(root, (id, name, false), version, guids)
    }

    /// Save an automatic checkpoint, and keep at most `limit` of them. The oldest ones go away.
    ///
    /// # Example
    /// ```
    /// use oblikovati_foundation::{DocumentKind, SystemGuidSource};
    /// use oblikovati_workspace::{MemoryDocumentFiles, Workspace};
    /// let (mut ws, guids) = (Workspace::new(MemoryDocumentFiles::default()), &mut SystemGuidSource);
    /// let id = ws.create_document(DocumentKind::Part, "Hood", "0.171.0", guids).unwrap();
    /// let root = "/checkpoints".as_ref();
    /// let saved = ws.save_automatic_checkpoint(root, (id, 10), "0.171.0", guids).unwrap();
    /// assert_eq!(saved.name, "Hood_cp1");
    /// ```
    pub fn save_automatic_checkpoint(
        &mut self,
        root: &Path,
        (id, limit): (DocumentId, usize),
        version: &str,
        guids: &mut dyn GuidSource,
    ) -> Result<Checkpoint, WorkspaceError> {
        let mut older = self.checkpoints_in(root, (id, true))?;
        older.sort_by_key(automatic_number);
        let number = older.last().map_or(0, automatic_number) + 1;
        let name = format!("{}_cp{number}", self.checkpoint_stem(id)?);
        let saved = self.write_checkpoint(root, (id, &name, true), version, guids)?;
        let excess = (older.len() + 1).saturating_sub(limit.max(1));
        for old in &older[..excess] {
            let deleted = self.files.delete_file(&old.path);
            deleted.map_err(file_error(&old.path))?;
        }
        Ok(saved)
    }

    /// A display name can have characters that a file name cannot have.
    fn checkpoint_stem(&self, id: DocumentId) -> Result<String, WorkspaceError> {
        let name = self.state.require_document(id)?.display_name();
        let stem = Path::new(name).file_stem().unwrap_or_default();
        let stem = stem.to_string_lossy().into_owned();
        Ok(checked_name(&stem).map_or_else(|_| "Scene".into(), str::to_owned))
    }

    fn write_checkpoint(
        &mut self,
        root: &Path,
        (id, name, automatic): (DocumentId, &str, bool),
        version: &str,
        guids: &mut dyn GuidSource,
    ) -> Result<Checkpoint, WorkspaceError> {
        let folder = self.checkpoint_folder(root, (id, automatic))?;
        self.files
            .make_folder(&folder)
            .map_err(file_error(&folder))?;
        let path = folder.join(format!("{name}{}", self.extension_of(id)?));
        // The file keeps the name of the document, because the checkpoint replaces that document.
        let metadata = NewFileMetadata {
            display_name: self.state.require_document(id)?.display_name().into(),
            ..Default::default()
        };
        self.save_document_copy(id, (&path, &metadata), version, guids)?;
        Ok(Checkpoint::of_file(path, automatic))
    }

    fn extension_of(&self, id: DocumentId) -> Result<&'static str, WorkspaceError> {
        let kind = self.state.require_document(id)?.kind();
        Ok(extension_of_kind(kind))
    }

    /// Replace the document by the state in `file`. The document keeps its file, its identity
    /// and its camera, and its history starts again. The result is the new number of the document.
    ///
    /// # Example
    /// ```
    /// use oblikovati_foundation::{DocumentKind, SystemGuidSource};
    /// use oblikovati_workspace::{MemoryDocumentFiles, Workspace};
    /// let (mut ws, guids) = (Workspace::new(MemoryDocumentFiles::default()), &mut SystemGuidSource);
    /// let id = ws.create_document(DocumentKind::Part, "Hood", "0.171.0", guids).unwrap();
    /// let root = "/checkpoints".as_ref();
    /// let saved = ws.save_checkpoint(root, (id, "Start"), "0.171.0", guids).unwrap();
    /// let opened = ws.open_checkpoint(id, &saved.path).unwrap();
    /// assert_eq!(ws.active_document_id(), Some(opened));
    /// ```
    pub fn open_checkpoint(
        &mut self,
        id: DocumentId,
        file: &Path,
    ) -> Result<DocumentId, WorkspaceError> {
        let replaced = self.state.require_document(id)?;
        let (path, identity) = (replaced.path().map(Path::to_owned), replaced.identity());
        let identity = identity.clone();
        let opened = self.state.allocate_document_id()?;
        let mut document = self.read_checkpoint(file, opened, identity)?;
        self.link_derived_parts(&mut document, path.as_deref().unwrap_or(file));
        document.replace_file_content(path);
        let (kind, camera) = (document.kind(), self.state.camera_for_document(id));
        self.state
            .insert_opened_with_camera(opened, kind, document, Some(camera));
        self.state.auto_link_references(opened);
        self.state.refresh_links(opened)?;
        self.state.close_document(id, true)?;
        Ok(opened)
    }

    /// The part in a checkpoint finds its sources from the `place` of the document.
    fn link_derived_parts(&mut self, document: &mut OpenDocument, place: &Path) {
        if let Some(part) = document.as_part_mut() {
            let files = &mut self.files;
            part.sync_derived_in_place(|part| attach_derived_sources(part, place, files));
        }
    }

    fn read_checkpoint(
        &mut self,
        file: &Path,
        id: DocumentId,
        identity: FileIdentity,
    ) -> Result<OpenDocument, WorkspaceError> {
        let (_, bytes) = self.read_canonical(file)?;
        let package = RawDocumentPackage::decode(&bytes)
            .map_err(|cause| WorkspaceError::Codec(cause.to_string()))?;
        let undo = self.state.preferences.options.undo_depth;
        decode_new_document(id, &package, identity, undo)
    }
}

#[cfg(test)]
#[path = "checkpoints_tests.rs"]
mod tests;
