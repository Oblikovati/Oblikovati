// SPDX-License-Identifier: GPL-2.0-only

//! What a menu can do with the selected points and curves of the open sketch (#4430).

use crate::{types::WorkspaceError, workspace::Workspace};
use oblikovati_api::types::SKETCH_ENTITY_POINT;
use oblikovati_foundation::SketchConstraintId;
use oblikovati_sketch::{Sketch2D, SketchEntityId};
use oblikovati_storage::DocumentFiles;

impl<F: DocumentFiles> Workspace<F> {
    /// True when all selected curves of the open sketch are construction geometry; `None` without a
    /// selected curve.
    ///
    /// # Example
    /// ```
    /// use oblikovati_workspace::{MemoryDocumentFiles, Workspace};
    /// let ws = Workspace::new(MemoryDocumentFiles::default());
    /// assert_eq!(ws.selected_curves_are_construction(), None);
    /// ```
    pub fn selected_curves_are_construction(&self) -> Option<bool> {
        let (sketch, curves) = self.curves_of_selection()?;
        let is_construction = |id| sketch.is_explicit_construction(id).unwrap_or(false);
        Some(curves.into_iter().all(is_construction))
    }

    /// True when all selected curves are centerlines. Only lines can be centerlines, thus the
    /// result is `None` when one of the curves is not a line.
    ///
    /// # Example
    /// ```
    /// use oblikovati_workspace::{MemoryDocumentFiles, Workspace};
    /// let ws = Workspace::new(MemoryDocumentFiles::default());
    /// assert_eq!(ws.selected_lines_are_centerlines(), None);
    /// ```
    pub fn selected_lines_are_centerlines(&self) -> Option<bool> {
        let (sketch, curves) = self.curves_of_selection()?;
        let mut axes = curves.into_iter().map(|id| sketch.is_centerline(id).ok());
        axes.try_fold(true, |all, axis| Some(all && axis?))
    }

    /// The open sketch and its selected curves; `None` without a curve.
    pub(crate) fn curves_of_selection(&self) -> Option<(&Sketch2D, Vec<SketchEntityId>)> {
        let sketch = self.edited_geometry()?;
        let selected = self.selected_sketch_entities().into_iter();
        let mut curves: Vec<_> = selected.map(SketchEntityId).collect();
        curves.retain(|id| sketch.point(*id).is_err() && sketch.entity_kind(*id).is_ok());
        (!curves.is_empty()).then_some((sketch, curves))
    }

    /// The Fix relations of the selected items and of the points that define them, such as the
    /// center of a circle. A projected curve is held by its link, thus it has no Fix.
    ///
    /// # Example
    /// ```
    /// use oblikovati_workspace::{MemoryDocumentFiles, Workspace};
    /// let ws = Workspace::new(MemoryDocumentFiles::default());
    /// assert!(ws.selected_fix_relations().is_empty());
    /// ```
    pub fn selected_fix_relations(&self) -> Vec<u64> {
        let Some(sketch) = self.edited_geometry() else {
            return Vec::new();
        };
        if !self.selected_projected_entities().is_empty() {
            return Vec::new();
        }
        let items = self.selected_sketch_entities_with_anchors().into_iter();
        let items: Vec<_> = items.map(SketchEntityId).collect();
        let fixes = sketch.fixes_on(&items).into_iter();
        fixes.map(|relation| relation.0).collect()
    }

    /// True when all selected points are center points; `None` without a selected point.
    ///
    /// # Example
    /// ```
    /// use oblikovati_workspace::{MemoryDocumentFiles, Workspace};
    /// let ws = Workspace::new(MemoryDocumentFiles::default());
    /// assert_eq!(ws.selected_points_are_centers(), None);
    /// ```
    pub fn selected_points_are_centers(&self) -> Option<bool> {
        let sketch = self.edited_geometry()?;
        let selected = self.selected_sketch_entities().into_iter();
        let mut points = selected.map(SketchEntityId).collect::<Vec<_>>();
        points.retain(|id| sketch.entity_kind(*id) == Ok(SKETCH_ENTITY_POINT));
        let is_center = |id: &SketchEntityId| sketch.is_center_point(*id);
        (!points.is_empty()).then(|| points.iter().all(is_center))
    }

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

    /// Selected entity IDs of the open 2D sketch that have an associative projection record.
    ///
    /// # Example
    /// ```
    /// use oblikovati_workspace::{MemoryDocumentFiles, Workspace};
    /// let ws = Workspace::new(MemoryDocumentFiles::default());
    /// assert!(ws.selected_projected_entities().is_empty());
    /// ```
    pub fn selected_projected_entities(&self) -> Vec<SketchEntityId> {
        let Some((document, sketch)) = self.open_sketch() else {
            return Vec::new();
        };
        let Some(placed) = self
            .state
            .sketches_of(document)
            .and_then(|sketches| sketches.get(sketch).ok())
        else {
            return Vec::new();
        };
        let projected = placed.geometry_projections();
        self.selected_sketch_entities()
            .iter()
            .map(|id| SketchEntityId(*id))
            .filter(|id| projected.iter().any(|rec| rec.entity == *id))
            .collect()
    }

    /// Break the associative projection links of all currently selected projected 2D sketch
    /// entities in one undoable step.
    ///
    /// # Errors
    /// Refuses when no sketch is open or no selected entity has a projection link.
    ///
    /// # Example
    /// ```
    /// use oblikovati_workspace::{MemoryDocumentFiles, Workspace};
    /// let mut ws = Workspace::new(MemoryDocumentFiles::default());
    /// assert!(ws.break_selected_sketch_projection_links().is_err());
    /// ```
    pub fn break_selected_sketch_projection_links(&mut self) -> Result<usize, WorkspaceError> {
        let (document, sketch) = self.open_sketch().ok_or_else(|| {
            WorkspaceError::Invalid("Break Link: expected an open 2D sketch".into())
        })?;
        let targets = self.selected_projected_entities();
        if targets.is_empty() {
            return Err(WorkspaceError::Invalid(
                "Break Link: select at least one projected sketch entity".into(),
            ));
        }
        self.state
            .edit_sketch_owner(document, "Break Link", |part| {
                part.edit_sketches(|sketches, _, _| {
                    break_links_in_sketch(sketches, sketch, &targets)
                })
            })
    }

    /// Replace the associative projection source of a projected 2D sketch entity in one undoable
    /// step.
    ///
    /// # Errors
    /// Refuses when no sketch is open or the underlying sketch mutation fails.
    ///
    /// # Example
    /// ```
    /// use oblikovati_sketch::SketchEntityId;
    /// use oblikovati_workspace::{MemoryDocumentFiles, Workspace};
    /// let mut ws = Workspace::new(MemoryDocumentFiles::default());
    /// assert!(ws.replace_sketch_projection_source(SketchEntityId(1), "Y Axis").is_err());
    /// ```
    pub fn replace_sketch_projection_source(
        &mut self,
        entity: SketchEntityId,
        source_ref: &str,
    ) -> Result<bool, WorkspaceError> {
        let (document, sketch) = self.open_sketch().ok_or_else(|| {
            WorkspaceError::Invalid("Replace Reference: expected an open 2D sketch".into())
        })?;
        self.state
            .edit_sketch_owner(document, "Replace Reference", |part| {
                part.edit_sketches(|sketches, _, _| {
                    sketches
                        .replace_geometry_projection_source_ref(sketch, entity, source_ref)
                        .map_err(|e| oblikovati_foundation::DomainError::Validation {
                            subject: "Replace Reference".into(),
                            expected: e.to_string(),
                        })
                })
            })
    }

    /// Replace the associative projection source of a projected 2D sketch entity by raw entity ID.
    ///
    /// # Errors
    /// Refuses when no sketch is open or the underlying sketch mutation fails.
    ///
    /// # Example
    /// ```
    /// use oblikovati_workspace::{MemoryDocumentFiles, Workspace};
    /// let mut ws = Workspace::new(MemoryDocumentFiles::default());
    /// assert!(ws.replace_sketch_projection_source_id(1, "Y Axis").is_err());
    /// ```
    pub fn replace_sketch_projection_source_id(
        &mut self,
        entity_id: u64,
        source_ref: &str,
    ) -> Result<bool, WorkspaceError> {
        self.replace_sketch_projection_source(SketchEntityId(entity_id), source_ref)
    }

    /// Selected sketch entities plus the endpoint/center point IDs owned by any selected curves.
    ///
    /// # Example
    /// ```
    /// use oblikovati_workspace::{MemoryDocumentFiles, Workspace};
    /// let ws = Workspace::new(MemoryDocumentFiles::default());
    /// assert!(ws.selected_sketch_entities_with_anchors().is_empty());
    /// ```
    pub fn selected_sketch_entities_with_anchors(&self) -> Vec<u64> {
        let mut ids = self.selected_sketch_entities();
        let Some(sketch) = self.edited_geometry() else {
            return ids;
        };
        let extra: Vec<u64> = ids
            .iter()
            .flat_map(|&id| entity_anchor_ids(sketch, SketchEntityId(id)))
            .collect();
        for id in extra {
            if !ids.contains(&id) {
                ids.push(id);
            }
        }
        ids
    }

    /// Highest entity ID of a standalone point in the open 2D sketch, if any.
    ///
    /// # Example
    /// ```
    /// use oblikovati_workspace::{MemoryDocumentFiles, Workspace};
    /// assert_eq!(Workspace::new(MemoryDocumentFiles::default()).newest_sketch_point_id(), None);
    /// ```
    pub fn newest_sketch_point_id(&self) -> Option<u64> {
        let sketch = self.edited_geometry()?;
        sketch
            .points()
            .iter()
            .filter(|point| {
                sketch
                    .entity_kind(point.id)
                    .is_ok_and(|kind| kind == SKETCH_ENTITY_POINT)
            })
            .map(|point| point.id.0)
            .max()
    }
}

fn entity_anchor_ids(sketch: &Sketch2D, eid: SketchEntityId) -> Vec<u64> {
    if let Ok(line) = sketch.line(eid) {
        return line.endpoints.iter().map(|p| p.0).collect();
    }
    if let Ok(arc) = sketch.arc(eid) {
        return vec![arc.center.0, arc.start.0, arc.end.0];
    }
    if let Ok(circle) = sketch.circle(eid) {
        return vec![circle.center.0];
    }
    Vec::new()
}

fn break_links_in_sketch(
    sketches: &mut oblikovati_sketch::DocumentSketches,
    sketch: oblikovati_sketch::DocumentSketchId,
    targets: &[SketchEntityId],
) -> Result<usize, oblikovati_foundation::DomainError> {
    let mut count = 0usize;
    for entity in targets {
        if sketches
            .break_geometry_projection_link(sketch, *entity)
            .map_err(|e| oblikovati_foundation::DomainError::Validation {
                subject: "Break Link".into(),
                expected: e.to_string(),
            })?
        {
            count += 1;
        }
    }
    Ok(count)
}

fn curve_centers(sketch: &Sketch2D) -> Vec<SketchEntityId> {
    let circles = sketch.circles().iter().map(|circle| circle.center);
    let arcs = sketch.arcs().iter().map(|arc| arc.center);
    let ellipses = sketch.ellipses().iter().map(|ellipse| ellipse.center());
    circles.chain(arcs).chain(ellipses).collect()
}
