// SPDX-License-Identifier: GPL-2.0-only

//! What a menu can do with the selected points and curves of the open sketch (#4430).

use crate::{types::WorkspaceError, workspace::Workspace};
use oblikovati_api::types::SKETCH_ENTITY_POINT;
use oblikovati_foundation::SketchConstraintId;
use oblikovati_sketch::{Sketch2D, SketchEntityId};
use oblikovati_storage::DocumentFiles;

impl<F: DocumentFiles> Workspace<F> {
    /// How many points and how many curves of the open sketch are selected.
    ///
    /// # Example
    /// ```
    /// use oblikovati_workspace::{MemoryDocumentFiles, Workspace};
    /// let ws = Workspace::new(MemoryDocumentFiles::default());
    /// assert_eq!(ws.selected_points_and_curves(), [0, 0]);
    /// ```
    pub fn selected_points_and_curves(&self) -> [usize; 2] {
        let Some(sketch) = self.edited_geometry() else {
            return [0, 0];
        };
        let selected = self.selected_sketch_entities();
        let is_point = |id: &&u64| {
            let kind = sketch.entity_kind(SketchEntityId(**id));
            kind.is_ok_and(|kind| kind == SKETCH_ENTITY_POINT)
        };
        let points = selected.iter().filter(is_point).count();
        [points, selected.len() - points]
    }

    /// True when the selection has only center points of circles, arcs, and ellipses. Such a
    /// point is a part of its curve, thus it cannot go away alone.
    ///
    /// # Example
    /// ```
    /// use oblikovati_workspace::{MemoryDocumentFiles, Workspace};
    /// let ws = Workspace::new(MemoryDocumentFiles::default());
    /// assert!(!ws.only_curve_centers_are_selected());
    /// ```
    pub fn only_curve_centers_are_selected(&self) -> bool {
        let selected = self.selected_sketch_entities();
        let Some(sketch) = self.edited_geometry().filter(|_| !selected.is_empty()) else {
            return false;
        };
        let centers = curve_centers(sketch);
        self.selected_sketch_constraints().is_empty()
            && selected
                .iter()
                .all(|id| centers.contains(&SketchEntityId(*id)))
    }

    /// Delete relations and dimensions of the open sketch by their numbers, as one undo step. The
    /// geometry and the selection stay.
    ///
    /// # Errors
    /// Refuses an empty list, a number that the sketch does not have, and a closed sketch.
    ///
    /// # Example
    /// ```
    /// use oblikovati_workspace::{MemoryDocumentFiles, Workspace};
    /// let mut ws = Workspace::new(MemoryDocumentFiles::default());
    /// assert!(ws.delete_sketch_relations(&[4]).is_err());
    /// ```
    pub fn delete_sketch_relations(&mut self, relations: &[u64]) -> Result<(), WorkspaceError> {
        let open = self.open_sketch().filter(|_| !relations.is_empty());
        let (document, sketch) = open.ok_or_else(|| {
            WorkspaceError::Invalid(format!(
                "delete constraints {relations:?}: expected constraints of an open sketch"
            ))
        })?;
        let ids = relations.iter().copied().map(SketchConstraintId);
        let ids: Vec<_> = ids.collect();
        self.state
            .edit_sketch_owner(document, "Delete Sketch Constraints", |part| {
                part.delete_sketch_items(sketch, &[], &ids)
            })?;
        Ok(())
    }
}

fn curve_centers(sketch: &Sketch2D) -> Vec<SketchEntityId> {
    let circles = sketch.circles().iter().map(|circle| circle.center);
    let arcs = sketch.arcs().iter().map(|arc| arc.center);
    let ellipses = sketch.ellipses().iter().map(|ellipse| ellipse.center());
    circles.chain(arcs).chain(ellipses).collect()
}
