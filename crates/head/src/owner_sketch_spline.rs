// SPDX-License-Identifier: GPL-2.0-only
//! Interpolation-spline editing commands: closure, fit method, tension, handles, and Insert Point.
#[path = "owner_sketch_spline_handles.rs"]
mod handles;
#[path = "owner_sketch_spline_helpers.rs"]
mod helpers;
use super::super::*;
use crate::{HeadSketchEdit, HeadWindow, sketch_tool::SketchToolState};
pub(in crate::owner) use helpers::{
    fit_point_owner, hit_active_spline_handle, resolve_context_direct_pick, spline_context_for,
};
use oblikovati_gui::{GuiSplineAction, GuiSplineTensionDialog};
use oblikovati_model::{
    history::SketchSplinePropertyEdit,
    sketch::{SketchEntityId, SketchSplineHandleMode},
};
use oblikovati_session::selection::{SelectionClickMode, SketchPickTarget};
use oblikovati_viewport::{
    ViewportButton, ViewportEvent, ViewportInput, ViewportKey, ViewportPhysicalKey,
    ViewportSketchPreview,
};

/// Active repeating Insert Point tool for one interpolation spline.
pub(crate) struct SketchInsertPointState {
    pub edit: HeadSketchEdit,
    pub generation: u64,
    pub spline: SketchEntityId,
}

/// Active transient Spline Tension dialog state stored in `SketchCommandMemory`.
#[derive(Clone)]
pub(in crate::owner) struct SplineTensionDraft {
    pub edit: HeadSketchEdit,
    pub generation: u64,
    pub spline: SketchEntityId,
    pub view: GuiSplineTensionDialog,
    pub preview: Option<ViewportSketchPreview>,
}

impl<
    O: TransactionObserver,
    W: WorkspaceObserver,
    F: DocumentFiles,
    G: GuidSource,
    R: DocumentObserverFactory<Observer = O> + HeadInvalidation,
    S: DispatchWakeup,
> DesktopOwner<O, W, F, G, R, S>
{
    pub(in crate::owner) fn sketch_spline_command(
        &mut self,
        action: GuiSplineAction,
    ) -> Result<bool, String> {
        match action {
            GuiSplineAction::AcceptPlacement => self.accept_spline_placement_from_gui(),
            GuiSplineAction::DismissPlacementError => self.dismiss_spline_error_from_gui(),
            GuiSplineAction::ToggleClosed { context } => self.spline_toggle_closed(context),
            GuiSplineAction::SetFitMethod { context, method } => {
                self.spline_set_fit_method(context, method)
            }
            GuiSplineAction::OpenTension { context } => self.spline_open_tension(context),
            GuiSplineAction::PreviewTension { dialog, value } => {
                self.spline_preview_tension(dialog, value)
            }
            GuiSplineAction::DefaultTension { dialog } => self.spline_default_tension(dialog),
            GuiSplineAction::AcceptTension { dialog } => self.spline_accept_tension(dialog),
            GuiSplineAction::CancelTension { dialog } => self.spline_cancel_tension(dialog),
            GuiSplineAction::StartInsertPoint { context } => {
                self.spline_start_insert_point(context)
            }
            GuiSplineAction::ConvertToCv { context } => self.spline_convert_to_cv(context),
            GuiSplineAction::ToggleHandle { context } => self.spline_toggle_handle(context),
            GuiSplineAction::SetHandleCurvature { context } => {
                self.spline_set_handle_mode(context, SketchSplineHandleMode::Curvature)
            }
            GuiSplineAction::SetHandleFlat { context } => {
                self.spline_set_handle_mode(context, SketchSplineHandleMode::Flat)
            }
            GuiSplineAction::ResetHandle { context } => self.spline_reset_handle(context),
            GuiSplineAction::DeleteHandleConstraints { context } => {
                self.spline_delete_handle_constraints(context)
            }
            GuiSplineAction::SelectPickCandidate { entity, handle } => {
                self.spline_select_pick_candidate(entity, handle)
            }
        }
    }

    pub(in crate::owner) fn gui_spline_tension(&self) -> Option<GuiSplineTensionDialog> {
        let edit = self.active_sketch_edit()?;
        let session = self.files.workspace().session(edit.document).ok()?;
        self.sketch_memory
            .spline_tension
            .as_ref()
            .filter(|draft| draft.edit == edit && draft.generation == session.generation())
            .map(|draft| draft.view)
    }

    pub(in crate::owner) fn spline_tension_preview(&self) -> Option<&ViewportSketchPreview> {
        let edit = self.active_sketch_edit()?;
        let session = self.files.workspace().session(edit.document).ok()?;
        self.sketch_memory
            .spline_tension
            .as_ref()
            .filter(|draft| draft.edit == edit && draft.generation == session.generation())
            .and_then(|draft| draft.preview.as_ref())
    }

    pub(in crate::owner) fn build_sketch_preview(&self) -> Option<ViewportSketchPreview> {
        if let Some((edit, generation, preview)) = &self.pattern_preview
            && self.sketch_tool.is_none()
            && self.sketch_context_valid(edit.document, edit.sketch, *generation)
        {
            return Some(preview.clone());
        }
        if let Some((edit, generation, preview)) = match &self.sketch_tool {
            Some(SketchToolState::Move(tool)) => Some((tool.edit, tool.generation, &tool.preview)),
            Some(SketchToolState::Copy(tool)) => Some((tool.edit, tool.generation, &tool.preview)),
            Some(SketchToolState::Rotate(tool)) => {
                Some((tool.edit, tool.generation, &tool.preview))
            }
            Some(SketchToolState::Scale(tool)) => Some((tool.edit, tool.generation, &tool.preview)),
            Some(SketchToolState::Stretch(tool)) => {
                Some((tool.edit, tool.generation, &tool.preview))
            }
            _ => None,
        } {
            let available = self.sketch_context_valid(edit.document, edit.sketch, generation)
                && self
                    .files
                    .workspace()
                    .session(edit.document)
                    .is_ok_and(|session| !session.in_transaction());
            return available.then(|| preview.clone()).flatten();
        }
        if let Some(SketchToolState::Block(tool)) = &self.sketch_tool {
            return self
                .sketch_context_valid(tool.edit.document, tool.edit.sketch, tool.generation)
                .then(|| tool.preview.clone())
                .flatten();
        }
        if let Some(SketchToolState::Text(tool)) = &self.sketch_tool {
            return self.sketch_text_preview(tool);
        }
        if let Some(preview) = self.spline_tension_preview() {
            return Some(preview.clone());
        }
        if let Some(tool) = self.placement_state()
            && tool.tool == crate::SketchPlacementTool::SplineInterpolation
        {
            return tool.resolved_preview.clone();
        }
        let recipe = self.placement_preview()?.clone();
        let tool = self.placement_state()?;
        if matches!(
            tool.tool,
            crate::SketchPlacementTool::Line | crate::SketchPlacementTool::Point
        ) || tool.fields_engaged()
        {
            return tool.resolved_preview.clone();
        }
        let session = self.files.workspace().session(tool.document).ok()?;
        Some(ViewportSketchPreview::Recipe {
            solve_options: session.sketch_solve_options(),
            plane: tool.plane,
            recipe,
        })
    }

    fn checked_spline_context(&self, token: u64) -> Option<(HeadSketchEdit, SketchEntityId)> {
        let target = self
            .sketch_memory
            .context
            .as_ref()
            .filter(|target| target.token == token)?;
        if !self.sketch_context_valid(target.document, target.sketch, target.generation) {
            return None;
        }
        Some((self.active_sketch_edit()?, target.curve?))
    }

    fn checked_point_context(&self, token: u64) -> Option<(HeadSketchEdit, SketchEntityId, usize)> {
        let target = self
            .sketch_memory
            .context
            .as_ref()
            .filter(|target| target.token == token)?;
        if !self.sketch_context_valid(target.document, target.sketch, target.generation) {
            return None;
        }
        let (parent, fit_index) = target.spline_point?;
        Some((self.active_sketch_edit()?, parent, fit_index))
    }

    fn spline_toggle_closed(&mut self, token: u64) -> Result<bool, String> {
        let Some((edit, spline)) = self.checked_spline_context(token) else {
            return Ok(false);
        };
        let closed = !self
            .files
            .workspace()
            .session(edit.document)
            .map_err(|e| e.to_string())?
            .snapshot()
            .sketches
            .get(edit.sketch)
            .map_err(|e| e.to_string())?
            .geometry()
            .spline(spline)
            .map_err(|e| e.to_string())?
            .closed();
        self.apply_spline_edit(
            edit,
            "Close Spline",
            SketchSplinePropertyEdit::SetClosed { spline, closed },
        )
    }

    fn spline_set_fit_method(
        &mut self,
        token: u64,
        method: oblikovati_api::types::SplineFitMethod,
    ) -> Result<bool, String> {
        let Some((edit, spline)) = self.checked_spline_context(token) else {
            return Ok(false);
        };
        self.apply_spline_edit(
            edit,
            "Spline Fit Method",
            SketchSplinePropertyEdit::SetFitMethod { spline, method },
        )
    }

    fn spline_convert_to_cv(&mut self, token: u64) -> Result<bool, String> {
        let Some((edit, spline)) = self.checked_spline_context(token) else {
            return Ok(false);
        };
        self.apply_spline_edit(
            edit,
            "Convert to CV Spline",
            SketchSplinePropertyEdit::ConvertToControl { spline },
        )
    }

    fn apply_spline_edit(
        &mut self,
        edit: HeadSketchEdit,
        label: &str,
        op: SketchSplinePropertyEdit,
    ) -> Result<bool, String> {
        self.files
            .commands(edit.document)
            .map_err(|e| e.to_string())?
            .edit_sketch_spline(edit.sketch, label, op)
            .map_err(|e| e.to_string())?;
        self.sketch_memory.context = None;
        self.command_notice = Some(DesktopCommandNotice::Ready);
        Ok(true)
    }

    fn spline_open_tension(&mut self, token: u64) -> Result<bool, String> {
        let Some((edit, spline)) = self.checked_spline_context(token) else {
            return Ok(false);
        };
        let (generation, applied) = {
            let session = self
                .files
                .workspace()
                .session(edit.document)
                .map_err(|e| e.to_string())?;
            let tension = session
                .snapshot()
                .sketches
                .get(edit.sketch)
                .map_err(|e| e.to_string())?
                .geometry()
                .spline(spline)
                .map_err(|e| e.to_string())?
                .tension();
            (session.generation(), tension)
        };
        self.sketch_memory.context_serial = self
            .sketch_memory
            .context_serial
            .checked_add(1)
            .ok_or_else(|| "tension token overflow".to_owned())?;
        let dialog_token = self.sketch_memory.context_serial;
        self.sketch_memory.spline_tension = Some(SplineTensionDraft {
            edit,
            generation,
            spline,
            view: GuiSplineTensionDialog {
                token: dialog_token,
                applied,
                preview: applied,
            },
            preview: None,
        });
        self.sketch_memory.context = None;
        Ok(true)
    }

    fn spline_preview_tension(&mut self, dialog: u64, value: u8) -> Result<bool, String> {
        let Some((edit, spline_id)) = self
            .sketch_memory
            .spline_tension
            .as_ref()
            .filter(|draft| draft.view.token == dialog)
            .map(|draft| (draft.edit, draft.spline))
        else {
            return Ok(false);
        };
        let preview = {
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
            helpers::tension_preview(geometry, edit.plane, spline_id, value)?
        };
        if let Some(draft) = self.sketch_memory.spline_tension.as_mut() {
            draft.view.preview = value;
            draft.preview = Some(preview);
        }
        Ok(true)
    }

    fn spline_default_tension(&mut self, dialog: u64) -> Result<bool, String> {
        Ok(self
            .sketch_memory
            .spline_tension
            .as_ref()
            .is_some_and(|draft| draft.view.token == dialog))
    }

    fn spline_accept_tension(&mut self, dialog: u64) -> Result<bool, String> {
        let Some(draft) = self
            .sketch_memory
            .spline_tension
            .take()
            .filter(|draft| draft.view.token == dialog)
        else {
            return Ok(false);
        };
        self.files
            .commands(draft.edit.document)
            .map_err(|e| e.to_string())?
            .edit_sketch_spline(
                draft.edit.sketch,
                "Spline Tension",
                SketchSplinePropertyEdit::SetTension {
                    spline: draft.spline,
                    tension: draft.view.preview,
                },
            )
            .map_err(|e| e.to_string())?;
        let _ = self.store_sketch_target(
            draft.edit,
            Some(SketchPickTarget::Entity(draft.spline)),
            SelectionClickMode::Replace,
        );
        self.command_notice = Some(DesktopCommandNotice::Ready);
        Ok(true)
    }

    fn spline_cancel_tension(&mut self, dialog: u64) -> Result<bool, String> {
        let matched = self
            .sketch_memory
            .spline_tension
            .as_ref()
            .is_some_and(|draft| draft.view.token == dialog);
        if matched {
            self.sketch_memory.spline_tension = None;
            self.command_notice = Some(DesktopCommandNotice::Ready);
        }
        Ok(matched)
    }

    fn spline_start_insert_point(&mut self, token: u64) -> Result<bool, String> {
        let Some((edit, spline)) = self.checked_spline_context(token) else {
            return Ok(false);
        };
        let generation = self
            .files
            .workspace()
            .session(edit.document)
            .map_err(|e| e.to_string())?
            .generation();
        self.sketch_memory.context = None;
        self.sketch_tool = Some(SketchToolState::InsertSplinePoint(Box::new(
            SketchInsertPointState {
                edit,
                generation,
                spline,
            },
        )));
        self.placement_notice("Select point to insert".to_owned());
        Ok(true)
    }

    pub(in crate::owner) fn process_insert_point_event(
        &mut self,
        mut tool: Box<SketchInsertPointState>,
        event: ViewportEvent,
        window: &dyn HeadWindow,
    ) -> bool {
        if matches!(
            event,
            ViewportEvent::Input(ViewportInput::Key {
                key: ViewportKey::Cancel,
                pressed: true,
            }) | ViewportEvent::Input(ViewportInput::PhysicalKey {
                key: ViewportPhysicalKey::Escape,
                pressed: true,
                ..
            })
        ) {
            self.command_notice = Some(DesktopCommandNotice::Ready);
            return true;
        }
        if let ViewportEvent::Input(ViewportInput::Button {
            button: ViewportButton::Left,
            pressed: true,
            position,
            modifiers,
        }) = event
            && !modifiers.alt
            && !modifiers.super_key
            && let Ok(Some(pt)) = window.sketch_point(position, tool.edit.plane)
        {
            if let Ok(index) = self.best_insert_index(tool.edit, tool.spline, pt)
                && let Ok(mut cmds) = self.files.commands(tool.edit.document)
                && cmds
                    .edit_sketch_spline(
                        tool.edit.sketch,
                        "Insert Fit Point",
                        SketchSplinePropertyEdit::InsertFitPoint {
                            spline: tool.spline,
                            index,
                            position: pt,
                        },
                    )
                    .is_ok()
                && let Ok(session) = self.files.workspace().session(tool.edit.document)
            {
                tool.generation = session.generation();
            }
            self.placement_notice("Select point to insert".to_owned());
        }
        self.sketch_tool = Some(SketchToolState::InsertSplinePoint(tool));
        true
    }

    fn best_insert_index(
        &self,
        edit: HeadSketchEdit,
        spline_id: SketchEntityId,
        pt: [f64; 2],
    ) -> Result<usize, String> {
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
        let spline = geometry.spline(spline_id).map_err(|e| e.to_string())?;
        let coords: Vec<[f64; 2]> = spline
            .points()
            .iter()
            .filter_map(|&id| geometry.point(id).ok().map(|p| p.position))
            .collect();
        if coords.len() < 2 {
            return Ok(1);
        }
        let seg_count = if spline.closed() {
            coords.len()
        } else {
            coords.len() - 1
        };
        let mut best = (f64::INFINITY, 1usize);
        for i in 0..seg_count {
            let d = helpers::point_segment_dist(pt, coords[i], coords[(i + 1) % coords.len()]);
            if d < best.0 {
                best = (d, i + 1);
            }
        }
        Ok(best.1.min(coords.len()))
    }
}
