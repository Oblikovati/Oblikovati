// SPDX-License-Identifier: GPL-2.0-only
//! Fit-point handle editing commands (Activate, Curvature, Flat, Reset, Delete Constraints).
use super::super::super::*;
use super::helpers::{handle_constraint_ids, natural_handle_endpoint};
use crate::work_sketch::HeadSketchWork;
use oblikovati_model::{
    history::{SketchSplineHandleEdit, SketchSplinePropertyEdit},
    sketch::{SketchEntityId, SketchSplineHandleMode},
};
use oblikovati_session::selection::{SelectionClickMode, SketchPickTarget};

impl<
    O: TransactionObserver,
    W: WorkspaceObserver,
    F: DocumentFiles,
    G: GuidSource,
    R: DocumentObserverFactory<Observer = O> + HeadInvalidation,
    S: DispatchWakeup,
> DesktopOwner<O, W, F, G, R, S>
{
    pub(super) fn spline_toggle_handle(&mut self, token: u64) -> Result<bool, String> {
        let Some((edit, parent, fit_index)) = self.checked_point_context(token) else {
            return Ok(false);
        };
        let endpoint = {
            let session = self
                .files
                .workspace()
                .session(edit.document)
                .map_err(|e| e.to_string())?;
            let geometry = session
                .snapshot()
                .sketches
                .get(edit.sketch)
                .map_err(|e| e.to_string())?
                .geometry();
            if geometry.spline_handle(parent, fit_index).is_ok() {
                None
            } else {
                Some(natural_handle_endpoint(geometry, parent, fit_index)?)
            }
        };
        self.files
            .commands(edit.document)
            .map_err(|e| e.to_string())?
            .edit_spline_handle(
                edit.sketch,
                SketchSplineHandleEdit {
                    parent,
                    fit_index,
                    endpoint,
                },
            )
            .map_err(|e| e.to_string())?;
        self.sketch_memory.context = None;
        Ok(true)
    }

    pub(super) fn spline_set_handle_mode(
        &mut self,
        token: u64,
        mode: SketchSplineHandleMode,
    ) -> Result<bool, String> {
        let Some((edit, parent, fit_index)) = self.checked_point_context(token) else {
            return Ok(false);
        };
        let needs_activate = {
            let session = self
                .files
                .workspace()
                .session(edit.document)
                .map_err(|e| e.to_string())?;
            let geometry = session
                .snapshot()
                .sketches
                .get(edit.sketch)
                .map_err(|e| e.to_string())?
                .geometry();
            geometry
                .spline_handle(parent, fit_index)
                .is_err()
                .then(|| natural_handle_endpoint(geometry, parent, fit_index))
                .transpose()?
        };
        if let Some(endpoint) = needs_activate {
            self.files
                .commands(edit.document)
                .map_err(|e| e.to_string())?
                .edit_spline_handle(
                    edit.sketch,
                    SketchSplineHandleEdit {
                        parent,
                        fit_index,
                        endpoint: Some(endpoint),
                    },
                )
                .map_err(|e| e.to_string())?;
        }
        self.apply_spline_edit(
            edit,
            "Spline Handle Mode",
            SketchSplinePropertyEdit::SetHandleMode {
                parent,
                fit_index,
                mode,
            },
        )
    }

    pub(super) fn spline_reset_handle(&mut self, token: u64) -> Result<bool, String> {
        let Some((edit, parent, fit_index)) = self.checked_point_context(token) else {
            return Ok(false);
        };
        let endpoint = {
            let session = self
                .files
                .workspace()
                .session(edit.document)
                .map_err(|e| e.to_string())?;
            let geometry = session
                .snapshot()
                .sketches
                .get(edit.sketch)
                .map_err(|e| e.to_string())?
                .geometry();
            natural_handle_endpoint(geometry, parent, fit_index)?
        };
        self.apply_spline_edit(
            edit,
            "Reset Handle",
            SketchSplinePropertyEdit::ResetHandle {
                parent,
                fit_index,
                endpoint,
                mode: SketchSplineHandleMode::Curvature,
            },
        )
    }

    pub(super) fn spline_delete_handle_constraints(&mut self, token: u64) -> Result<bool, String> {
        let Some((edit, parent, fit_index)) = self.checked_point_context(token) else {
            return Ok(false);
        };
        let ids: Vec<_> = {
            let session = self
                .files
                .workspace()
                .session(edit.document)
                .map_err(|e| e.to_string())?;
            let geometry = session
                .snapshot()
                .sketches
                .get(edit.sketch)
                .map_err(|e| e.to_string())?
                .geometry();
            handle_constraint_ids(geometry, parent, fit_index)
        };
        for id in ids {
            let _ = self.delete_sketch_relation_from_gui(id.0);
        }
        self.sketch_memory.context = None;
        Ok(true)
    }

    pub(super) fn spline_select_pick_candidate(
        &mut self,
        entity: Option<SketchEntityId>,
        handle: Option<(SketchEntityId, usize)>,
    ) -> Result<bool, String> {
        let Some(edit) = self.active_sketch_edit() else {
            return Ok(false);
        };
        let target = if let Some((parent, fit_index)) = handle {
            Some(SketchPickTarget::SplineHandle { parent, fit_index })
        } else {
            entity.map(SketchPickTarget::Entity)
        };
        self.store_sketch_target(edit, target, SelectionClickMode::Replace)?;
        self.publish_selection_count(edit)?;
        Ok(true)
    }
}
