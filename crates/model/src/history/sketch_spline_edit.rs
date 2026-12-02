// SPDX-License-Identifier: GPL-2.0-only
//! Atomic history edits for fit-spline closure, fit method, tension, insertion, and handle modes.
#[path = "sketch_bridge_curve.rs"]
mod sketch_bridge_curve;
#[path = "sketch_project_geometry.rs"]
mod sketch_project_geometry;
#[path = "sketch_project_geometry_sync.rs"]
mod sketch_project_geometry_sync;
use super::{DocumentSnapshot, RecipeReservations, SketchSplineHandleEditError};
use crate::{
    document_sketch::DocumentSketchId,
    sketch::{SketchEntityId, SketchError, SketchSplineHandleMode, SketchSplineKind},
};
use oblikovati_api::types::SplineFitMethod;

/// One atomic spline property or fit-point edit.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum SketchSplinePropertyEdit {
    SetClosed {
        spline: SketchEntityId,
        closed: bool,
    },
    SetFitMethod {
        spline: SketchEntityId,
        method: SplineFitMethod,
    },
    SetTension {
        spline: SketchEntityId,
        tension: u8,
    },
    ConvertToControl {
        spline: SketchEntityId,
    },
    ConvertToInterpolation {
        spline: SketchEntityId,
    },
    InsertFitPoint {
        spline: SketchEntityId,
        index: usize,
        position: [f64; 2],
    },
    SetHandleMode {
        parent: SketchEntityId,
        fit_index: usize,
        mode: SketchSplineHandleMode,
    },
    ResetHandle {
        parent: SketchEntityId,
        fit_index: usize,
        endpoint: [f64; 2],
        mode: SketchSplineHandleMode,
    },
}

impl DocumentSnapshot {
    /// Apply one spline property or fit-point edit atomically.
    /// Returns the newly allocated point ID for `InsertFitPoint`, or `None` otherwise.
    pub fn edit_sketch_spline(
        &mut self,
        sketch: DocumentSketchId,
        edit: SketchSplinePropertyEdit,
        ids: &mut RecipeReservations<'_>,
    ) -> Result<Option<SketchEntityId>, SketchSplineHandleEditError> {
        let mut geometry = self.sketches.get(sketch)?.geometry().clone();
        let inserted = apply_spline_edit(&mut geometry, edit, ids)?;
        self.sketches.replace_geometry(sketch, geometry)?;
        Ok(inserted)
    }
}

fn apply_spline_edit(
    geometry: &mut crate::sketch::Sketch2D,
    edit: SketchSplinePropertyEdit,
    ids: &mut RecipeReservations<'_>,
) -> Result<Option<SketchEntityId>, SketchSplineHandleEditError> {
    match edit {
        SketchSplinePropertyEdit::SetClosed { spline, closed } => {
            geometry.spline_mut(spline)?.set_closed(closed);
            Ok(None)
        }
        SketchSplinePropertyEdit::SetFitMethod { spline, method } => {
            geometry
                .spline_mut(spline)?
                .set_kind(SketchSplineKind::Fit { method })?;
            Ok(None)
        }
        SketchSplinePropertyEdit::SetTension { spline, tension } => {
            geometry.spline_mut(spline)?.set_tension(tension)?;
            Ok(None)
        }
        SketchSplinePropertyEdit::ConvertToControl { spline } => {
            geometry
                .spline_mut(spline)?
                .set_kind(SketchSplineKind::Control)?;
            Ok(None)
        }
        SketchSplinePropertyEdit::ConvertToInterpolation { spline } => {
            geometry
                .spline_mut(spline)?
                .set_kind(SketchSplineKind::Fit {
                    method: oblikovati_api::types::SPLINE_FIT_SMOOTH,
                })?;
            Ok(None)
        }
        SketchSplinePropertyEdit::InsertFitPoint {
            spline,
            index,
            position,
        } => {
            if !position.iter().all(|v| v.is_finite()) {
                return Err(SketchError::Definition(format!(
                    "insert fit point {position:?}: expected finite coordinates"
                ))
                .into());
            }
            let point_id = ids.allocate_sketch_entity()?;
            geometry.add_defining_point(point_id, position)?;
            geometry.insert_spline_fit_point(spline, index, point_id)?;
            Ok(Some(point_id))
        }
        SketchSplinePropertyEdit::SetHandleMode {
            parent,
            fit_index,
            mode,
        } => {
            geometry
                .spline_handle_mut(parent, fit_index)?
                .set_mode(mode);
            Ok(None)
        }
        SketchSplinePropertyEdit::ResetHandle {
            parent,
            fit_index,
            endpoint,
            mode,
        } => {
            let end = geometry.spline_handle(parent, fit_index)?.end();
            geometry.set_position(end, endpoint)?;
            geometry
                .spline_handle_mut(parent, fit_index)?
                .set_mode(mode);
            Ok(None)
        }
    }
}
