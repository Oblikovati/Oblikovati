// SPDX-License-Identifier: GPL-2.0-only
//! 2D interpolation spline selection queries and undoable edits for the viewport menu (#4430).

use crate::{types::WorkspaceError, workspace::Workspace};
use oblikovati_api::types::SplineFitMethod;
use oblikovati_command_core::{SketchOverlaySampler, SketchRenderPlane};
use oblikovati_foundation::{DomainError, RecipeIdAllocator};
use oblikovati_sketch::{
    DocumentSketchId, DocumentSketches, Sketch2D, SketchEntityId, SketchKernelService,
};
use oblikovati_storage::DocumentFiles;
use std::sync::Arc;

impl<F: DocumentFiles> Workspace<F> {
    /// Selected 2D interpolation spline `(entity_id, closed, fit_method)`, if one is selected.
    ///
    /// # Example
    /// ```
    /// use oblikovati_workspace::{MemoryDocumentFiles, Workspace};
    /// assert_eq!(Workspace::new(MemoryDocumentFiles::default()).selected_fit_spline_state(), None);
    /// ```
    pub fn selected_fit_spline_state(&self) -> Option<(u64, bool, SplineFitMethod)> {
        let sketch = self.edited_geometry()?;
        self.selected_sketch_entities().into_iter().find_map(|id| {
            let (closed, method) = sketch.fit_spline_info(SketchEntityId(id))?;
            Some((id, closed, method))
        })
    }

    /// Selected fit point or handle of a 2D interpolation spline `(spline_id, fit_index, active_handle_mode)`.
    ///
    /// The mode is `Standard`, `Curvature` or `Flat`, and `None` for a point without a handle.
    ///
    /// # Example
    /// ```
    /// use oblikovati_workspace::{MemoryDocumentFiles, Workspace};
    /// assert_eq!(Workspace::new(MemoryDocumentFiles::default()).selected_fit_point_handle_state(), None);
    /// ```
    pub fn selected_fit_point_handle_state(&self) -> Option<(u64, usize, Option<&'static str>)> {
        if self.selected_fit_spline_state().is_some() {
            return None;
        }
        let sketch = self.edited_geometry()?;
        let handles = self.selected_spline_parts().into_iter();
        let handles = handles.filter_map(|(spline, index)| {
            let fit_points = sketch.spline(spline).ok()?.points();
            fit_points.get(index).map(|point| point.0)
        });
        let points = self.selected_sketch_entities().into_iter();
        points.chain(handles).find_map(|id| {
            let (spline_id, fit_index, mode) = sketch.fit_point_handle_info(SketchEntityId(id))?;
            Some((spline_id.0, fit_index, mode.map(|mode| mode.name())))
        })
    }

    /// Toggle the open/closed state of the selected 2D interpolation spline as one undo step.
    ///
    /// # Errors
    /// Refuses when no open sketch or no interpolation spline is selected.
    ///
    /// # Example
    /// ```
    /// use oblikovati_workspace::{MemoryDocumentFiles, Workspace};
    /// assert!(Workspace::new(MemoryDocumentFiles::default()).toggle_selected_spline_closed().is_err());
    /// ```
    pub fn toggle_selected_spline_closed(&mut self) -> Result<bool, WorkspaceError> {
        let (spline_id, closed, _) = self.selected_fit_spline_state().ok_or_else(|| {
            WorkspaceError::Invalid("Close Spline: select an interpolation spline first".into())
        })?;
        let next = !closed;
        self.edit_open_spline("Close Spline", |sketches, sketch, _| {
            let mut geom = clone_sketch(sketches, sketch)?;
            geom.set_spline_closed(SketchEntityId(spline_id), next)
                .map_err(domain_err("Close Spline"))?;
            replace_sketch(sketches, sketch, geom)
        })?;
        Ok(next)
    }

    /// Change the fit method of the selected 2D interpolation spline as one undo step.
    ///
    /// # Errors
    /// Refuses when no open sketch or no interpolation spline is selected.
    ///
    /// # Example
    /// ```
    /// use oblikovati_api::types::SPLINE_FIT_SWEET;
    /// use oblikovati_workspace::{MemoryDocumentFiles, Workspace};
    /// assert!(Workspace::new(MemoryDocumentFiles::default()).set_selected_spline_fit_method(SPLINE_FIT_SWEET).is_err());
    /// ```
    pub fn set_selected_spline_fit_method(
        &mut self,
        method: SplineFitMethod,
    ) -> Result<(), WorkspaceError> {
        let (spline_id, _, _) = self.selected_fit_spline_state().ok_or_else(|| {
            WorkspaceError::Invalid("Fit Method: select an interpolation spline first".into())
        })?;
        self.edit_open_spline("Spline Fit Method", |sketches, sketch, _| {
            let mut geom = clone_sketch(sketches, sketch)?;
            geom.set_spline_fit_method(SketchEntityId(spline_id), method)
                .map_err(domain_err("Fit Method"))?;
            replace_sketch(sketches, sketch, geom)
        })
    }

    /// The tension of the selected 2D interpolation spline, from 0 to 100; `None` without one.
    ///
    /// # Example
    /// ```
    /// use oblikovati_workspace::{MemoryDocumentFiles, Workspace};
    /// assert_eq!(Workspace::new(MemoryDocumentFiles::default()).selected_spline_tension(), None);
    /// ```
    pub fn selected_spline_tension(&self) -> Option<u8> {
        let (spline, _, _) = self.selected_fit_spline_state()?;
        let spline = self.edited_geometry()?.spline(SketchEntityId(spline));
        Some(spline.ok()?.tension())
    }

    /// Change the tension of the selected 2D interpolation spline as one undo step. The tension
    /// that the spline has already makes no step.
    ///
    /// # Errors
    /// Refuses a tension above 100, and when no interpolation spline of an open sketch is selected.
    ///
    /// # Example
    /// ```
    /// use oblikovati_workspace::{MemoryDocumentFiles, Workspace};
    /// assert!(Workspace::new(MemoryDocumentFiles::default()).set_selected_spline_tension(50).is_err());
    /// ```
    pub fn set_selected_spline_tension(&mut self, tension: u8) -> Result<(), WorkspaceError> {
        let selected = self.selected_fit_spline_state();
        let (spline_id, _, _) = selected.ok_or_else(|| {
            WorkspaceError::Invalid("Spline Tension: select an interpolation spline first".into())
        })?;
        if self.selected_spline_tension() == Some(tension) {
            return Ok(());
        }
        self.edit_open_spline("Spline Tension", |sketches, sketch, _| {
            let mut geom = clone_sketch(sketches, sketch)?;
            geom.set_spline_tension(SketchEntityId(spline_id), tension)
                .map_err(domain_err("Spline Tension"))?;
            replace_sketch(sketches, sketch, geom)
        })
    }

    /// The strokes of the selected 2D interpolation spline and of its curve with this tension;
    /// `None` when no such spline is selected.
    ///
    /// # Example
    /// ```
    /// use oblikovati_command_core::SketchRenderPlane;
    /// use oblikovati_workspace::{MemoryDocumentFiles, Workspace};
    /// let ws = Workspace::new(MemoryDocumentFiles::default());
    /// assert!(ws.preview_spline_tension(50, SketchRenderPlane::XY).is_none());
    /// ```
    pub fn preview_spline_tension(
        &self,
        tension: u8,
        plane: SketchRenderPlane,
    ) -> Option<Arc<dyn SketchOverlaySampler>> {
        let (spline, _, _) = self.selected_fit_spline_state()?;
        let sketch = (self.edited_geometry()?, plane);
        let spline = SketchEntityId(spline);
        SketchKernelService::preview_spline_tension(sketch, spline, tension).ok()
    }

    /// Convert the selected 2D interpolation spline to a CV spline as one undo step.
    ///
    /// # Errors
    /// Refuses when no open sketch or no interpolation spline is selected.
    ///
    /// # Example
    /// ```
    /// use oblikovati_workspace::{MemoryDocumentFiles, Workspace};
    /// assert!(Workspace::new(MemoryDocumentFiles::default()).convert_selected_spline_to_cv().is_err());
    /// ```
    pub fn convert_selected_spline_to_cv(&mut self) -> Result<(), WorkspaceError> {
        let (spline_id, _, _) = self.selected_fit_spline_state().ok_or_else(|| {
            WorkspaceError::Invalid(
                "Convert to CV Spline: select an interpolation spline first".into(),
            )
        })?;
        self.edit_open_spline("Convert to CV Spline", |sketches, sketch, _| {
            let mut geom = clone_sketch(sketches, sketch)?;
            geom.convert_spline_to_cv(SketchEntityId(spline_id))
                .map_err(domain_err("Convert to CV Spline"))?;
            replace_sketch(sketches, sketch, geom)
        })
    }

    /// Selected 2D control-vertex spline `(spline_id, polygon_visible)`, if a CV spline, one of its
    /// control vertices, or a segment of its polygon is selected.
    ///
    /// # Example
    /// ```
    /// use oblikovati_workspace::{MemoryDocumentFiles, Workspace};
    /// assert_eq!(Workspace::new(MemoryDocumentFiles::default()).selected_cv_spline_state(), None);
    /// ```
    pub fn selected_cv_spline_state(&self) -> Option<(u64, bool)> {
        let sketch = self.edited_geometry()?;
        let segments = self.selected_spline_parts().into_iter();
        let entities = self.selected_sketch_entities().into_iter();
        let mut items = entities
            .map(SketchEntityId)
            .chain(segments.map(|(spline, _)| spline));
        items.find_map(|id| {
            let (spline_id, visible) = sketch.cv_spline_info(id)?;
            Some((spline_id.0, visible))
        })
    }

    /// True when a point of the open sketch is selected, and no curve and no part of a spline.
    ///
    /// # Example
    /// ```
    /// use oblikovati_workspace::{MemoryDocumentFiles, Workspace};
    /// assert!(!Workspace::new(MemoryDocumentFiles::default()).only_points_are_selected());
    /// ```
    pub fn only_points_are_selected(&self) -> bool {
        let [points, curves] = self.selected_points_and_curves();
        points > 0 && curves == 0 && self.selected_spline_parts().is_empty()
    }

    /// Toggle control-polygon visibility on the selected 2D CV spline as one undo step.
    ///
    /// # Errors
    /// Refuses when no open sketch or no control-vertex spline is selected.
    ///
    /// # Example
    /// ```
    /// use oblikovati_workspace::{MemoryDocumentFiles, Workspace};
    /// assert!(Workspace::new(MemoryDocumentFiles::default()).toggle_selected_cv_spline_polygon_visibility().is_err());
    /// ```
    pub fn toggle_selected_cv_spline_polygon_visibility(&mut self) -> Result<bool, WorkspaceError> {
        let (spline_id, visible) = self.selected_cv_spline_state().ok_or_else(|| {
            WorkspaceError::Invalid(
                "Polygon Visibility: select a control-vertex spline first".into(),
            )
        })?;
        let next = !visible;
        self.edit_open_spline("Polygon Visibility", |sketches, sketch, _| {
            let mut geom = clone_sketch(sketches, sketch)?;
            geom.set_spline_polygon_visible(SketchEntityId(spline_id), next)
                .map_err(domain_err("Polygon Visibility"))?;
            replace_sketch(sketches, sketch, geom)
        })?;
        self.deselect_hidden_control_vertices();
        Ok(next)
    }

    /// The user cannot see that an item without a marker is selected.
    fn deselect_hidden_control_vertices(&mut self) {
        let sketch = self.edited_geometry();
        let hidden = sketch.map(Sketch2D::hidden_control_vertices);
        let hidden = hidden.unwrap_or_default();
        let mut selected = self.selected_sketch_entities();
        selected.retain(|id| hidden.contains(&SketchEntityId(*id)));
        for vertex in selected {
            self.select_sketch_entity(vertex, true);
        }
    }

    /// Convert the selected 2D control-vertex spline to an interpolation spline as one undo step.
    ///
    /// # Errors
    /// Refuses when no open sketch or no control-vertex spline is selected.
    ///
    /// # Example
    /// ```
    /// use oblikovati_workspace::{MemoryDocumentFiles, Workspace};
    /// assert!(Workspace::new(MemoryDocumentFiles::default()).convert_selected_spline_to_interpolation().is_err());
    /// ```
    pub fn convert_selected_spline_to_interpolation(&mut self) -> Result<(), WorkspaceError> {
        let (spline_id, _) = self.selected_cv_spline_state().ok_or_else(|| {
            WorkspaceError::Invalid(
                "Convert to Interpolation: select a control-vertex spline first".into(),
            )
        })?;
        self.edit_open_spline("Convert to Interpolation", |sketches, sketch, _| {
            let mut geom = clone_sketch(sketches, sketch)?;
            geom.convert_spline_to_interpolation(SketchEntityId(spline_id))
                .map_err(domain_err("Convert to Interpolation"))?;
            replace_sketch(sketches, sketch, geom)
        })
    }

    /// Activate or deactivate the tangent handle on the selected 2D spline fit point.
    ///
    /// # Errors
    /// Refuses when no open sketch or no interpolation spline fit point is selected.
    ///
    /// # Example
    /// ```
    /// use oblikovati_workspace::{MemoryDocumentFiles, Workspace};
    /// assert!(Workspace::new(MemoryDocumentFiles::default()).toggle_selected_spline_handle().is_err());
    /// ```
    pub fn toggle_selected_spline_handle(&mut self) -> Result<bool, WorkspaceError> {
        let (spline_id, fit_index, active) =
            self.selected_fit_point_handle_state().ok_or_else(|| {
                WorkspaceError::Invalid("Activate Handle: select a spline fit point first".into())
            })?;
        let activate = active.is_none();
        self.edit_open_spline("Activate Handle", |sketches, sketch, allocator| {
            let mut geom = clone_sketch(sketches, sketch)?;
            toggle_handle_in_geom(
                &mut geom,
                allocator,
                SketchEntityId(spline_id),
                fit_index,
                activate,
            )?;
            replace_sketch(sketches, sketch, geom)
        })?;
        Ok(activate)
    }

    /// Set the handle curvature mode (`Standard`, `Curvature` or `Flat`) on the
    /// selected 2D spline fit point, activating the handle if needed.
    ///
    /// # Errors
    /// Refuses another mode, and when no open sketch or no interpolation spline fit point is selected.
    ///
    /// # Example
    /// ```
    /// use oblikovati_workspace::{MemoryDocumentFiles, Workspace};
    /// assert!(Workspace::new(MemoryDocumentFiles::default()).set_selected_spline_handle_mode("Flat").is_err());
    /// ```
    pub fn set_selected_spline_handle_mode(&mut self, mode: &str) -> Result<(), WorkspaceError> {
        let (spline_id, fit_index, active) =
            self.selected_fit_point_handle_state().ok_or_else(|| {
                WorkspaceError::Invalid("Spline Handle: select a spline fit point first".into())
            })?;
        self.edit_open_spline("Spline Handle Mode", |sketches, sketch, allocator| {
            let mut geom = clone_sketch(sketches, sketch)?;
            let parent = SketchEntityId(spline_id);
            if active.is_none() {
                toggle_handle_in_geom(&mut geom, allocator, parent, fit_index, true)?;
            }
            let mode = mode.parse().map_err(domain_err("Spline Handle"))?;
            geom.set_spline_handle_mode(parent, fit_index, mode)
                .map_err(domain_err("Spline Handle"))?;
            replace_sketch(sketches, sketch, geom)
        })
    }

    /// Put the handle of the selected 2D spline fit point back to the free curve as one undo step.
    ///
    /// # Errors
    /// Refuses when no open sketch or no fit point with an active handle is selected.
    ///
    /// # Example
    /// ```
    /// use oblikovati_workspace::{MemoryDocumentFiles, Workspace};
    /// assert!(Workspace::new(MemoryDocumentFiles::default()).reset_selected_spline_handle().is_err());
    /// ```
    pub fn reset_selected_spline_handle(&mut self) -> Result<(), WorkspaceError> {
        let selected = self.selected_fit_point_handle_state();
        let (spline_id, fit_index, _) = selected.ok_or_else(|| {
            WorkspaceError::Invalid("Reset Handle: select a spline fit point first".into())
        })?;
        self.edit_open_spline("Reset Handle", |sketches, sketch, _| {
            let mut geom = clone_sketch(sketches, sketch)?;
            geom.reset_spline_handle(SketchEntityId(spline_id), fit_index)
                .map_err(domain_err("Reset Handle"))?;
            replace_sketch(sketches, sketch, geom)
        })
    }

    fn edit_open_spline<E>(&mut self, label: &str, edit: E) -> Result<(), WorkspaceError>
    where
        E: FnOnce(
            &mut DocumentSketches,
            DocumentSketchId,
            &mut RecipeIdAllocator,
        ) -> Result<(), DomainError>,
    {
        let (document, sketch) = self.open_sketch().ok_or_else(|| {
            WorkspaceError::Invalid(format!("{label}: expected an open 2D sketch"))
        })?;
        self.state.edit_sketch_owner(document, label, |part| {
            part.edit_sketches(|sketches, allocator, _| edit(sketches, sketch, allocator))
        })
    }
}

fn toggle_handle_in_geom(
    geom: &mut Sketch2D,
    allocator: &mut RecipeIdAllocator,
    parent: SketchEntityId,
    fit_index: usize,
    activate: bool,
) -> Result<(), DomainError> {
    if !activate {
        geom.remove_spline_handle(parent, fit_index)
            .map_err(domain_err("Activate Handle"))?;
        return Ok(());
    }
    let end_id = SketchEntityId(allocator.allocate().map_err(|e| DomainError::Validation {
        subject: "Activate Handle".into(),
        expected: e.to_string(),
    })?);
    geom.activate_spline_handle_at(parent, fit_index, end_id)
        .map_err(domain_err("Activate Handle"))
}

fn clone_sketch(
    sketches: &DocumentSketches,
    sketch: DocumentSketchId,
) -> Result<Sketch2D, DomainError> {
    Ok(sketches
        .get(sketch)
        .map_err(domain_err("Spline"))?
        .geometry()
        .clone())
}

fn replace_sketch(
    sketches: &mut DocumentSketches,
    sketch: DocumentSketchId,
    geom: Sketch2D,
) -> Result<(), DomainError> {
    sketches
        .replace_geometry(sketch, geom)
        .map_err(domain_err("Spline"))
}

fn domain_err(subject: &'static str) -> impl FnOnce(oblikovati_sketch::SketchError) -> DomainError {
    move |e| DomainError::Validation {
        subject: subject.into(),
        expected: e.to_string(),
    }
}
