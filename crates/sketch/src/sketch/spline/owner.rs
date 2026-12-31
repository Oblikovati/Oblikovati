// SPDX-License-Identifier: GPL-2.0-only
use super::{
    SketchOffsetSpline2D, SketchSpline2D, SketchSplineHandle2D, SketchSplineHandleMode,
    SketchSplineKind, require_spline_definition, require_spline_intent,
};
use crate::sketch::{Sketch2D, SketchEntityId, SketchError};
use oblikovati_api::types::SplineFitMethod;
impl Sketch2D {
    /// Adopt a parent after resolving every shared point; example: `sketch.add_spline(parent)?`.
    pub fn add_spline(&mut self, spline: SketchSpline2D) -> Result<(), SketchError> {
        self.require_new_entity(spline.id())?;
        require_spline_definition(spline.id(), spline.points(), spline.kind())?;
        for point in spline.points() {
            self.point(*point)?;
        }
        self.entity_order.push(spline.id());
        self.splines.push(spline);
        Ok(())
    }

    /// Adopt an offset only against an owned parent spline; example: `sketch.add_offset_spline(offset)?`.
    pub fn add_offset_spline(&mut self, offset: SketchOffsetSpline2D) -> Result<(), SketchError> {
        self.require_new_entity(offset.id())?;
        SketchOffsetSpline2D::new(offset.id(), offset.parent(), offset.distance())?;
        self.spline(offset.parent())?;
        self.entity_order.push(offset.id());
        self.offset_splines.push(offset);
        Ok(())
    }
    /// Adopt one handle after its parent and end point have been resolved; example: `sketch.add_spline_handle(handle)?`.
    pub fn add_spline_handle(&mut self, handle: SketchSplineHandle2D) -> Result<(), SketchError> {
        self.validate_spline_handle_target(handle)?;
        if self
            .spline_handles
            .iter()
            .any(|s| s.parent() == handle.parent() && s.fit_index() == handle.fit_index())
        {
            return Err(SketchError::Definition(format!(
                "spline handle {handle:?}: expected one handle per fit point"
            )));
        }
        self.spline_handles.push(handle);
        Ok(())
    }

    fn validate_spline_handle_target(
        &self,
        handle: SketchSplineHandle2D,
    ) -> Result<(), SketchError> {
        let parent = self.spline(handle.parent())?;
        if !matches!(parent.kind(), SketchSplineKind::Fit { .. })
            || handle.fit_index() >= parent.points().len()
        {
            return Err(SketchError::Definition(format!(
                "spline handle {handle:?}: expected an in-range fit-parent point"
            )));
        }
        self.point(handle.end())?;
        if !self.defining_points.contains(&handle.end()) {
            return Err(SketchError::Definition(format!(
                "spline handle {handle:?}: expected a hidden owned end point"
            )));
        }
        Ok(())
    }
    /// Resolve one active handle by parent and fit-point index; example: `sketch.spline_handle(parent, 1)?`.
    pub fn spline_handle(
        &self,
        parent: SketchEntityId,
        fit_index: usize,
    ) -> Result<SketchSplineHandle2D, SketchError> {
        self
            .spline_handles
            .iter()
            .copied()
            .find(|handle| handle.parent() == parent && handle.fit_index() == fit_index)
            .ok_or_else(|| SketchError::Definition(format!("spline handle parent {parent:?} fit point {fit_index}: expected an active handle")))
    }
    /// Resolve the exact parent identity; example: `sketch.spline(parent_id)?`.
    pub fn spline(&self, id: SketchEntityId) -> Result<&SketchSpline2D, SketchError> {
        self.splines
            .iter()
            .find(|spline| spline.id() == id)
            .ok_or_else(|| {
                SketchError::Definition(format!(
                    "sketch spline {id:?}: expected an owned parent spline"
                ))
            })
    }
    /// Resolve an offset without geometric proximity; example: `sketch.offset_spline(id)?`.
    pub fn offset_spline(&self, id: SketchEntityId) -> Result<&SketchOffsetSpline2D, SketchError> {
        self.offset_splines
            .iter()
            .find(|offset| offset.id() == id)
            .ok_or_else(|| {
                SketchError::Definition(format!(
                    "sketch offset spline {id:?}: expected an owned offset spline"
                ))
            })
    }
    /// Inspect parents in insertion order; example: `sketch.splines()`.
    pub fn splines(&self) -> &[SketchSpline2D] {
        &self.splines
    }
    /// Inspect derived offsets in insertion order; example: `sketch.offset_splines()`.
    pub fn offset_splines(&self) -> &[SketchOffsetSpline2D] {
        &self.offset_splines
    }
    /// Inspect active handles in insertion order; example: `sketch.spline_handles()`.
    pub fn spline_handles(&self) -> &[SketchSplineHandle2D] {
        &self.spline_handles
    }

    pub(super) fn spline_mut(
        &mut self,
        id: SketchEntityId,
    ) -> Result<&mut SketchSpline2D, SketchError> {
        self.splines
            .iter_mut()
            .find(|spline| spline.id == id)
            .ok_or_else(|| {
                SketchError::Definition(format!(
                    "sketch spline {id:?}: expected an owned parent spline"
                ))
            })
    }

    /// Update the open/closed state of an existing 2D spline; example: `sketch.set_spline_closed(id, true)?`.
    pub fn set_spline_closed(
        &mut self,
        id: SketchEntityId,
        closed: bool,
    ) -> Result<bool, SketchError> {
        let spline = self.spline_mut(id)?;
        let changed = spline.closed != closed;
        spline.closed = closed;
        Ok(changed)
    }

    /// Update the fit method of an interpolation 2D spline; example: `sketch.set_spline_fit_method(id, SPLINE_FIT_SWEET)?`.
    pub fn set_spline_fit_method(
        &mut self,
        id: SketchEntityId,
        method: SplineFitMethod,
    ) -> Result<bool, SketchError> {
        let count = self.spline(id)?.points.len();
        let kind = SketchSplineKind::Fit { method };
        require_spline_intent(count, kind)?;
        let spline = self.spline_mut(id)?;
        if !matches!(spline.kind, SketchSplineKind::Fit { .. }) {
            return Err(SketchError::Definition(format!(
                "sketch spline {id:?}: expected an interpolation spline for fit method"
            )));
        }
        let changed = spline.kind != kind;
        spline.kind = kind;
        Ok(changed)
    }

    /// Set the tension of an interpolation 2D spline, from 0 to 100; example: `sketch.set_spline_tension(id, 50)?`.
    pub fn set_spline_tension(
        &mut self,
        id: SketchEntityId,
        tension: u8,
    ) -> Result<bool, SketchError> {
        let spline = self.spline_mut(id)?;
        if tension > 100 || spline.kind == SketchSplineKind::Control {
            return Err(SketchError::Definition(format!(
                "sketch spline {id:?} tension {tension}: expected an interpolation spline and a tension from 0 to 100"
            )));
        }
        let changed = spline.tension != tension;
        spline.tension = tension;
        Ok(changed)
    }

    /// Convert an interpolation 2D spline to a control-vertex spline; example: `sketch.convert_spline_to_cv(id)?`.
    pub fn convert_spline_to_cv(&mut self, id: SketchEntityId) -> Result<bool, SketchError> {
        let spline = self.spline_mut(id)?;
        let changed = spline.kind != SketchSplineKind::Control;
        spline.kind = SketchSplineKind::Control;
        self.spline_handles.retain(|handle| handle.parent() != id);
        Ok(changed)
    }

    /// Convert a control-vertex 2D spline to an interpolation spline; example: `sketch.convert_spline_to_interpolation(id)?`.
    pub fn convert_spline_to_interpolation(
        &mut self,
        id: SketchEntityId,
    ) -> Result<bool, SketchError> {
        let target = SketchSplineKind::Fit {
            method: oblikovati_api::types::SPLINE_FIT_SMOOTH,
        };
        let spline = self.spline_mut(id)?;
        let changed = spline.kind != target;
        spline.kind = target;
        Ok(changed)
    }

    /// Set whether a control-vertex 2D spline's control polygon is visible; example: `sketch.set_spline_polygon_visible(id, false)?`.
    pub fn set_spline_polygon_visible(
        &mut self,
        id: SketchEntityId,
        visible: bool,
    ) -> Result<bool, SketchError> {
        let spline = self.spline_mut(id)?;
        if spline.kind != SketchSplineKind::Control {
            return Err(SketchError::Definition(format!(
                "sketch spline {id:?}: expected a control-vertex spline for polygon visibility"
            )));
        }
        let changed = spline.polygon_visible != visible;
        spline.polygon_visible = visible;
        Ok(changed)
    }

    /// Return `(spline_id, polygon_visible)` when `id` is a control-vertex 2D spline or one of its
    /// defining control vertices.
    ///
    /// # Example
    /// ```
    /// use oblikovati_sketch::{Sketch2D, SketchEntityId};
    /// assert_eq!(Sketch2D::default().cv_spline_info(SketchEntityId(1)), None);
    /// ```
    pub fn cv_spline_info(&self, id: SketchEntityId) -> Option<(SketchEntityId, bool)> {
        if let Ok(spline) = self.spline(id) {
            return (spline.kind() == SketchSplineKind::Control)
                .then_some((spline.id(), spline.polygon_visible()));
        }
        self.splines.iter().find_map(|spline| {
            (spline.kind() == SketchSplineKind::Control && spline.points().contains(&id))
                .then_some((spline.id(), spline.polygon_visible()))
        })
    }

    /// Deactivate an active handle at `(parent, fit_index)`; example: `sketch.remove_spline_handle(parent, 1)?`.
    pub fn remove_spline_handle(
        &mut self,
        parent: SketchEntityId,
        fit_index: usize,
    ) -> Result<bool, SketchError> {
        let _ = self.spline(parent)?;
        let Ok(handle) = self.spline_handle(parent, fit_index) else {
            return Ok(false);
        };
        self.spline_handles.retain(|other| *other != handle);
        self.remove_handle_relations(handle.end());
        Ok(true)
    }

    /// Update the curvature mode of an active handle.
    ///
    /// # Example
    /// ```
    /// use oblikovati_sketch::{Sketch2D, SketchEntityId};
    /// let flat = "Flat".parse().unwrap();
    /// // The sketch has no spline 1, thus no handle.
    /// assert!(Sketch2D::default().set_spline_handle_mode(SketchEntityId(1), 0, flat).is_err());
    /// ```
    pub fn set_spline_handle_mode(
        &mut self,
        parent: SketchEntityId,
        fit_index: usize,
        mode: SketchSplineHandleMode,
    ) -> Result<bool, SketchError> {
        let handle = self
            .spline_handles
            .iter_mut()
            .find(|h| h.parent() == parent && h.fit_index() == fit_index)
            .ok_or_else(|| {
                SketchError::Definition(format!(
                    "spline handle parent {parent:?} fit point {fit_index}: expected an active handle"
                ))
            })?;
        let changed = handle.mode() != mode;
        handle.set_mode(mode);
        Ok(changed)
    }

    /// Return `(closed, fit_method)` when `id` is an interpolation 2D spline.
    ///
    /// # Example
    /// ```
    /// use oblikovati_sketch::{Sketch2D, SketchEntityId};
    /// assert_eq!(Sketch2D::default().fit_spline_info(SketchEntityId(1)), None);
    /// ```
    pub fn fit_spline_info(&self, id: SketchEntityId) -> Option<(bool, SplineFitMethod)> {
        let spline = self.spline(id).ok()?;
        match spline.kind() {
            SketchSplineKind::Fit { method } => Some((spline.closed(), method)),
            SketchSplineKind::Control => None,
        }
    }

    /// Return `(spline_id, fit_index, mode)` when `point` is a fit point of an interpolation
    /// spline. The mode is `None` when the point has no active handle.
    ///
    /// # Example
    /// ```
    /// use oblikovati_sketch::{Sketch2D, SketchEntityId};
    /// assert_eq!(Sketch2D::default().fit_point_handle_info(SketchEntityId(1)), None);
    /// ```
    pub fn fit_point_handle_info(
        &self,
        point: SketchEntityId,
    ) -> Option<(SketchEntityId, usize, Option<SketchSplineHandleMode>)> {
        for spline in &self.splines {
            if !matches!(spline.kind(), SketchSplineKind::Fit { .. }) {
                continue;
            }
            if let Some(index) = spline.points().iter().position(|&p| p == point) {
                let handle = self.spline_handle(spline.id(), index).ok();
                let mode = handle.map(SketchSplineHandle2D::mode);
                return Some((spline.id(), index, mode));
            }
        }
        None
    }
}
