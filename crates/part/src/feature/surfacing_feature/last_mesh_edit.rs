// SPDX-License-Identifier: GPL-2.0-only
//! The newest result of a mesh tool (#4482).
//!
//! The preview, the lines of the panel, and OK each need the same mesh from the same inputs. For a
//! million triangles each of them took 8 seconds. An edit has no other inputs than its key, thus the
//! result for an equal key is the same.
use super::{MeshToolInputs, SurfacingMeshKind};
use crate::surfacing::mesh::TriangleMesh;
use std::sync::{Arc, Mutex, PoisonError};

/// All inputs of an edit.
#[derive(Clone, Copy, Debug)]
pub(super) struct MeshEditKey<'a> {
    pub(super) kind: SurfacingMeshKind,
    pub(super) mesh: &'a TriangleMesh,
    pub(super) numbers: (u32, f64),
    pub(super) inputs: &'a MeshToolInputs,
}

/// A changed mesh, and its largest distance in cm from the source when the tool measured it.
#[derive(Debug)]
pub(crate) struct MeasuredMesh {
    pub(crate) mesh: TriangleMesh,
    pub(crate) deviation: Option<f64>,
}

#[derive(Debug)]
struct Kept {
    kind: SurfacingMeshKind,
    mesh: TriangleMesh,
    numbers: (u32, f64),
    inputs: MeshToolInputs,
    result: Arc<MeasuredMesh>,
}

impl Kept {
    fn new(key: &MeshEditKey<'_>, result: Arc<MeasuredMesh>) -> Self {
        Self {
            kind: key.kind,
            mesh: key.mesh.clone(),
            numbers: key.numbers,
            inputs: key.inputs.clone(),
            result,
        }
    }

    fn is_of(&self, key: &MeshEditKey<'_>) -> bool {
        self.kind == key.kind
            && self.numbers == key.numbers
            && self.inputs == *key.inputs
            && self.mesh == *key.mesh
    }
}

/// It keeps one result only, because a large mesh has 50 MB.
#[derive(Debug)]
pub(super) struct LastMeshEdit(Mutex<Option<Kept>>);

impl LastMeshEdit {
    pub(super) const fn new() -> Self {
        Self(Mutex::new(None))
    }

    /// The result for `key`: the kept one, or else the one of `make`. A failure is not kept.
    ///
    /// # Example
    /// `let made = LAST_EDIT.get_or_make(key, || reduce(mesh))?;`
    pub(super) fn get_or_make<E>(
        &self,
        key: MeshEditKey<'_>,
        make: impl FnOnce() -> Result<MeasuredMesh, E>,
    ) -> Result<Arc<MeasuredMesh>, E> {
        let kept = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        if let Some(kept) = kept.as_ref().filter(|kept| kept.is_of(&key)) {
            return Ok(Arc::clone(&kept.result));
        }
        // Another document does not wait for this edit.
        drop(kept);
        let result = Arc::new(make()?);
        let kept = Kept::new(&key, Arc::clone(&result));
        *self.0.lock().unwrap_or_else(PoisonError::into_inner) = Some(kept);
        Ok(result)
    }
}

#[cfg(test)]
#[path = "last_mesh_edit_tests.rs"]
mod tests;
