// SPDX-License-Identifier: GPL-2.0-only
//! Direct 3D sketch line trim and extend operations with single-step undo (#4431).

use crate::{types::WorkspaceError, workspace::Workspace};
use oblikovati_foundation::{DocumentId, DocumentSketchId, DomainError, RecipeIdAllocator};
use oblikovati_sketch::{Sketch3D, SketchEntityId};
use oblikovati_storage::DocumentFiles;

const SPATIAL_EDIT_TOL: f64 = 1e-3;

impl<F: DocumentFiles> Workspace<F> {
    /// Trim a 3D sketch line at `pick_point` to the nearest intersecting sketch curves as one undo
    /// step. Returns `Ok(false)` when no interior boundary exists on the line.
    ///
    /// # Example
    /// ```
    /// use oblikovati_workspace::{MemoryDocumentFiles, Workspace};
    /// let mut ws = Workspace::new(MemoryDocumentFiles::default());
    /// assert!(ws.trim_spatial_line(1, [0.0; 3]).is_err());
    /// ```
    pub fn trim_spatial_line(
        &mut self,
        line_id: u64,
        pick_point: [f64; 3],
    ) -> Result<bool, WorkspaceError> {
        self.run_spatial_line_edit("Trim 3D Sketch", line_id, &|sketch, alloc| {
            sketch.trim_line(SketchEntityId(line_id), pick_point, SPATIAL_EDIT_TOL, alloc)
        })
    }

    /// Extend a 3D sketch line from the end nearest `pick_point` to the nearest intersecting
    /// boundary curve as one undo step. Returns `Ok(false)` when no boundary lies ahead.
    ///
    /// # Example
    /// ```
    /// use oblikovati_workspace::{MemoryDocumentFiles, Workspace};
    /// let mut ws = Workspace::new(MemoryDocumentFiles::default());
    /// assert!(ws.extend_spatial_line(1, [0.0; 3]).is_err());
    /// ```
    pub fn extend_spatial_line(
        &mut self,
        line_id: u64,
        pick_point: [f64; 3],
    ) -> Result<bool, WorkspaceError> {
        self.run_spatial_line_edit("Extend 3D Sketch", line_id, &|sketch, alloc| {
            sketch.extend_line(SketchEntityId(line_id), pick_point, SPATIAL_EDIT_TOL, alloc)
        })
    }

    fn run_spatial_line_edit(
        &mut self,
        label: &str,
        _line_id: u64,
        edit: &SpatialLineEdit<'_>,
    ) -> Result<bool, WorkspaceError> {
        let (doc_id, sketch_id) = self.require_open_spatial_sketch(label)?;
        if !self.spatial_edit_changes(doc_id, sketch_id, edit) {
            return Ok(false);
        }
        self.apply_spatial_line_edit(doc_id, sketch_id, label, edit)
    }

    fn require_open_spatial_sketch(
        &self,
        label: &str,
    ) -> Result<(DocumentId, DocumentSketchId), WorkspaceError> {
        let doc_id = self
            .active_document_id()
            .ok_or_else(|| WorkspaceError::Invalid(format!("{label}: expected an open part")))?;
        let sketch_id = self
            .state
            .sketches_of(doc_id)
            .and_then(|all| all.spatial_sketches().iter().find(|s| s.editing()))
            .map(Sketch3D::id)
            .ok_or_else(|| {
                WorkspaceError::Invalid(format!("{label}: expected an open 3D sketch"))
            })?;
        Ok((doc_id, sketch_id))
    }

    fn spatial_edit_changes(
        &self,
        doc_id: DocumentId,
        sketch_id: DocumentSketchId,
        edit: &SpatialLineEdit<'_>,
    ) -> bool {
        let sketches = self.state.sketches_of(doc_id);
        let Some(sketch) = sketches.and_then(|all| all.spatial(sketch_id)) else {
            return false;
        };
        let mut probe = 1_000_000u64;
        let mut alloc = || {
            probe += 1;
            Ok(SketchEntityId(probe))
        };
        matches!(edit(sketch, &mut alloc), Ok(Some(_)))
    }

    fn apply_spatial_line_edit(
        &mut self,
        doc_id: DocumentId,
        sketch_id: DocumentSketchId,
        label: &str,
        edit: &SpatialLineEdit<'_>,
    ) -> Result<bool, WorkspaceError> {
        self.state.edit_sketch_owner(doc_id, label, |part| {
            part.edit_spatial_sketches(|sketches, _, ids| {
                edit_open_spatial_sketch(sketches, ids, sketch_id, label, edit)
            })
        })
    }
}

type SpatialLineEdit<'a> = dyn Fn(
        &Sketch3D,
        &mut dyn FnMut() -> Result<SketchEntityId, String>,
    ) -> Result<Option<Sketch3D>, String>
    + 'a;

fn edit_open_spatial_sketch(
    sketches: &mut oblikovati_sketch::DocumentSketches,
    ids: &mut RecipeIdAllocator,
    sketch_id: DocumentSketchId,
    label: &str,
    edit: &SpatialLineEdit<'_>,
) -> Result<bool, DomainError> {
    let current = sketches
        .spatial(sketch_id)
        .ok_or_else(|| validation_err(label, "an open 3D sketch"))?;
    let mut alloc = || alloc_id(ids);
    let Some(next) = edit(current, &mut alloc).map_err(|e| validation_err(label, e))? else {
        return Ok(false);
    };
    sketches
        .replace_spatial(next)
        .map(|()| true)
        .map_err(|e| validation_err(label, e))
}

fn validation_err(label: &str, cause: impl ToString) -> DomainError {
    DomainError::Validation {
        subject: label.into(),
        expected: cause.to_string(),
    }
}

fn alloc_id(ids: &mut RecipeIdAllocator) -> Result<SketchEntityId, String> {
    ids.allocate()
        .map(SketchEntityId)
        .map_err(|cause| cause.to_string())
}
