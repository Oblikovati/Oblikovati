// SPDX-License-Identifier: GPL-2.0-only
//! Measure on the curves of sketches that are not open (#4405).

use crate::{types::WorkspaceError, workspace::Workspace};
use oblikovati_foundation::DocumentId;
use oblikovati_sketch::{DocumentSketchId, SketchEntityId};
use oblikovati_storage::DocumentFiles;

/// A curve of a finished sketch. A 3D curve has no sketch in its name, because its number is unique
/// in the document.
type FinishedCurve = (Option<DocumentSketchId>, SketchEntityId);

impl<F: DocumentFiles> Workspace<F> {
    /// True when `item` is a curve of a finished sketch: `sketch:2/entity/5` for a 2D sketch, and
    /// `entity:5` for a 3D sketch.
    ///
    /// # Example
    /// ```
    /// use oblikovati_workspace::{MemoryDocumentFiles, Workspace};
    /// assert!(Workspace::<MemoryDocumentFiles>::is_finished_curve("sketch:2/entity/5"));
    /// assert!(!Workspace::<MemoryDocumentFiles>::is_finished_curve("edge:5"));
    /// ```
    pub fn is_finished_curve(item: &str) -> bool {
        finished_curve(item).is_some()
    }

    /// The rows of Measure for one or two curves of one finished sketch, in the units of the
    /// document.
    ///
    /// # Example
    /// ```
    /// use oblikovati_workspace::{MemoryDocumentFiles, Workspace};
    /// let mut ws = Workspace::new(MemoryDocumentFiles::default());
    /// assert!(ws.measure_finished_curves(&["entity:5".into()]).is_err());
    /// ```
    pub fn measure_finished_curves(
        &mut self,
        items: &[String],
    ) -> Result<Vec<String>, WorkspaceError> {
        let document = self.active_document_id();
        let document = document.ok_or_else(|| refused(items, "a curve of an open document"))?;
        match curves_of_one_sketch(items)? {
            (Some(sketch), ids) => self.planar_curve_rows((document, sketch), &ids),
            (None, ids) => self.spatial_curve_rows(document, &ids),
        }
    }

    fn planar_curve_rows(
        &mut self,
        sketch: (DocumentId, DocumentSketchId),
        ids: &[SketchEntityId],
    ) -> Result<Vec<String>, WorkspaceError> {
        let part = self.state.require_part(sketch.0)?.document();
        let geometry = part.sketches().measure_geometry(sketch.1);
        let geometry = geometry.map_err(|cause| WorkspaceError::Invalid(cause.to_string()))?;
        let picks: Vec<_> = ids.iter().map(|id| geometry.item_of_entity(*id)).collect();
        drop(geometry);
        self.measured_rows(sketch, &picks)
    }

    fn spatial_curve_rows(
        &self,
        document: DocumentId,
        ids: &[SketchEntityId],
    ) -> Result<Vec<String>, WorkspaceError> {
        let part = self.state.require_part(document)?.document();
        let has_all = |sketch: &&oblikovati_sketch::Sketch3D| {
            ids.iter().all(|id| sketch.curve_path(id.0, 1.0).is_some())
        };
        let owner = part.sketches().spatial_sketches().iter().find(has_all);
        let owner = owner.ok_or_else(|| {
            WorkspaceError::Invalid(format!("3D curves {ids:?}: expected them in one 3D sketch"))
        })?;
        let rows = owner.measure_report(ids, part.parameters().units());
        rows.map_err(WorkspaceError::Invalid)
    }
}

/// The sketch and the curves that `items` name.
fn curves_of_one_sketch(
    items: &[String],
) -> Result<(Option<DocumentSketchId>, Vec<SketchEntityId>), WorkspaceError> {
    let curves = items.iter().map(|item| finished_curve(item));
    let curves = curves.collect::<Option<Vec<_>>>();
    let curves = curves.ok_or_else(|| refused(items, "only curves of finished sketches"))?;
    let first = curves.first().ok_or_else(|| refused(items, "a curve"))?;
    if curves.iter().any(|curve| curve.0 != first.0) {
        return Err(refused(items, "curves of one sketch"));
    }
    Ok((first.0, curves.iter().map(|curve| curve.1).collect()))
}

fn finished_curve(item: &str) -> Option<FinishedCurve> {
    if let Some(id) = item.strip_prefix("entity:") {
        return Some((None, SketchEntityId(id.parse().ok()?)));
    }
    let (sketch, id) = item.strip_prefix("sketch:")?.split_once("/entity/")?;
    let sketch = DocumentSketchId(sketch.parse().ok()?);
    Some((Some(sketch), SketchEntityId(id.parse().ok()?)))
}

fn refused(items: &[String], expected: &str) -> WorkspaceError {
    WorkspaceError::Invalid(format!("expected {expected}, got {items:?}"))
}

#[cfg(test)]
#[path = "workspace_finished_measure_tests.rs"]
mod tests;
