// SPDX-License-Identifier: GPL-2.0-only
//! Control-vertex spline editing, polygon visibility, Close Loop dialog, and polygon picking.
#[path = "owner_sketch_spline_cv_helpers.rs"]
mod cv_helpers;
use super::super::super::*;
use super::SketchInsertPointState;
use crate::{HeadSketchEdit, HeadWindow, sketch_tool::SketchToolState};
pub(in crate::owner) use cv_helpers::{
    build_viewport_sketch_selection, cv_point_owner, is_hidden_cv_interior_vertex,
    ordered_context_curves, populate_cv_context, resolve_cv_polygon_or_filter_hidden,
};
use oblikovati_gui::{GuiSplineAction, GuiSplineCvState};
use oblikovati_model::{history::SketchSplinePropertyEdit, sketch::SketchEntityId};
use oblikovati_session::selection::{SelectionClickMode, SketchPickTarget};
use oblikovati_viewport::{
    ViewportButton, ViewportEvent, ViewportInput, ViewportKey, ViewportPhysicalKey,
};

/// Active Close Loop selection tool after acknowledging the Close Loop instruction dialog.
pub(crate) struct SketchCloseLoopState {
    pub edit: HeadSketchEdit,
    pub generation: u64,
    #[allow(dead_code)]
    pub spline: SketchEntityId,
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
    pub(super) fn cv_spline_command(&mut self, action: GuiSplineAction) -> Result<bool, String> {
        match action {
            GuiSplineAction::ConvertToInterpolation { context } => {
                self.spline_convert_to_interpolation(context)
            }
            GuiSplineAction::StartInsertVertex { context } => {
                self.spline_start_insert_vertex(context)
            }
            GuiSplineAction::TogglePolygonVisibility { context } => {
                self.spline_toggle_polygon_visibility(context)
            }
            GuiSplineAction::OpenCloseLoop { context } => self.spline_open_close_loop(context),
            GuiSplineAction::SetCloseLoopPreference(pref) => {
                self.sketch_memory.close_loop_pref = pref;
                if let Some((_, _, ref mut current)) = self.sketch_memory.close_loop_dialog {
                    *current = pref;
                }
                Ok(true)
            }
            GuiSplineAction::AcceptCloseLoopDialog => self.spline_accept_close_loop_dialog(),
            GuiSplineAction::CancelCloseLoopDialog => {
                self.sketch_memory.close_loop_dialog = None;
                self.command_notice = Some(DesktopCommandNotice::Ready);
                Ok(true)
            }
            GuiSplineAction::TogglePlacementAutoproject => {
                self.sketch_memory.spline_autoproject = !self.sketch_memory.spline_autoproject;
                Ok(true)
            }
            GuiSplineAction::FinishInsertVertex | GuiSplineAction::CancelInsertVertex => {
                if matches!(
                    self.sketch_tool,
                    Some(SketchToolState::InsertSplinePoint(_))
                ) {
                    self.sketch_tool = None;
                    self.command_notice = Some(DesktopCommandNotice::Ready);
                    return Ok(true);
                }
                Ok(false)
            }
            GuiSplineAction::SelectPolygonPickCandidate {
                parent,
                segment_index,
            } => {
                let Some(edit) = self.active_sketch_edit() else {
                    return Ok(false);
                };
                self.store_sketch_target(
                    edit,
                    Some(SketchPickTarget::SplineControlPolygon {
                        parent,
                        segment_index,
                    }),
                    SelectionClickMode::Replace,
                )?;
                self.publish_selection_count(edit)?;
                self.sketch_memory.context = None;
                Ok(true)
            }
            GuiSplineAction::OpenProperties { context } => {
                if self.checked_cv_spline_context(context).is_some() {
                    self.sketch_memory.spline_properties_open = true;
                    self.sketch_memory.context = None;
                    return Ok(true);
                }
                Ok(false)
            }
            GuiSplineAction::CloseProperties => {
                self.sketch_memory.spline_properties_open = false;
                self.command_notice = Some(DesktopCommandNotice::Ready);
                Ok(true)
            }
            _ => Ok(false),
        }
    }

    pub(in crate::owner) fn gui_spline_cv_state(&self) -> GuiSplineCvState {
        let close_loop_dialog = self
            .sketch_memory
            .close_loop_dialog
            .as_ref()
            .filter(|(edit, _, _)| self.active_sketch_edit() == Some(*edit))
            .map(|(_, _, pref)| *pref);
        let (insert_vertex_active, insert_vertex_chooser_visible) = match &self.sketch_tool {
            Some(SketchToolState::InsertSplinePoint(tool)) if tool.is_control_vertex => {
                (true, tool.chooser_visible)
            }
            _ => (false, false),
        };
        GuiSplineCvState {
            close_loop_dialog,
            insert_vertex_active,
            insert_vertex_chooser_visible,
            placement_autoproject: self.sketch_memory.spline_autoproject,
            properties_open: self.sketch_memory.spline_properties_open,
        }
    }

    fn checked_cv_spline_context(&self, token: u64) -> Option<(HeadSketchEdit, SketchEntityId)> {
        let target = self
            .sketch_memory
            .context
            .as_ref()
            .filter(|target| target.token == token)?;
        if !self.sketch_context_valid(target.document, target.sketch, target.generation) {
            return None;
        }
        let edit = self.active_sketch_edit()?;
        let spline = target
            .curve
            .or_else(|| target.cv_polygon.map(|(parent, _)| parent))
            .or_else(|| {
                let pt = target.point?;
                let session = self.files.workspace().session(edit.document).ok()?;
                let geom = session
                    .snapshot()
                    .sketches
                    .get(edit.sketch)
                    .ok()?
                    .geometry();
                cv_point_owner(geom, pt).map(|(parent, _)| parent)
            })?;
        Some((edit, spline))
    }

    fn spline_convert_to_interpolation(&mut self, token: u64) -> Result<bool, String> {
        let Some((edit, spline)) = self.checked_cv_spline_context(token) else {
            return Ok(false);
        };
        self.files
            .commands(edit.document)
            .map_err(|e| e.to_string())?
            .edit_sketch_spline(
                edit.sketch,
                "Convert to Interpolation",
                SketchSplinePropertyEdit::ConvertToInterpolation { spline },
            )
            .map_err(|e| e.to_string())?;
        self.sketch_memory.context = None;
        self.command_notice = Some(DesktopCommandNotice::Ready);
        Ok(true)
    }

    fn spline_start_insert_vertex(&mut self, token: u64) -> Result<bool, String> {
        let Some((edit, spline)) = self.checked_cv_spline_context(token) else {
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
                is_control_vertex: true,
                chooser_visible: false,
            },
        )));
        self.placement_notice("Select position on spline for more control".to_owned());
        Ok(true)
    }

    fn spline_toggle_polygon_visibility(&mut self, token: u64) -> Result<bool, String> {
        let Some((edit, spline)) = self.checked_cv_spline_context(token) else {
            return Ok(false);
        };
        let key = (edit.sketch, spline);
        if let Some(pos) = self
            .sketch_memory
            .hidden_spline_polygons
            .iter()
            .position(|entry| *entry == key)
        {
            self.sketch_memory.hidden_spline_polygons.remove(pos);
        } else {
            self.sketch_memory.hidden_spline_polygons.push(key);
            // If an interior vertex or polygon segment of this spline was selected, clear it.
            let _ = self.store_sketch_target(edit, None, SelectionClickMode::Replace);
        }
        self.sketch_memory.context = None;
        self.command_notice = Some(DesktopCommandNotice::Ready);
        Ok(true)
    }

    fn spline_open_close_loop(&mut self, token: u64) -> Result<bool, String> {
        let Some((edit, spline)) = self.checked_cv_spline_context(token) else {
            return Ok(false);
        };
        let pref = self.sketch_memory.close_loop_pref;
        self.sketch_memory.close_loop_dialog = Some((edit, spline, pref));
        self.sketch_memory.context = None;
        Ok(true)
    }

    fn spline_accept_close_loop_dialog(&mut self) -> Result<bool, String> {
        let Some((edit, spline, _)) = self.sketch_memory.close_loop_dialog.take() else {
            return Ok(false);
        };
        let generation = self
            .files
            .workspace()
            .session(edit.document)
            .map_err(|e| e.to_string())?
            .generation();
        self.sketch_tool = Some(SketchToolState::SplineCloseLoop(Box::new(
            SketchCloseLoopState {
                edit,
                generation,
                spline,
            },
        )));
        self.placement_notice("Select sketch geometry to close the loop".to_owned());
        Ok(true)
    }

    pub(in crate::owner) fn process_spline_close_loop_event(
        &mut self,
        tool: Box<SketchCloseLoopState>,
        event: ViewportEvent,
        _window: &dyn HeadWindow,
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
        self.sketch_tool = Some(SketchToolState::SplineCloseLoop(tool));
        self.placement_notice("Select sketch geometry to close the loop".to_owned());
        false
    }

    pub(super) fn process_cv_insert_vertex_event(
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
            if tool.chooser_visible {
                tool.chooser_visible = false;
                self.sketch_tool = Some(SketchToolState::InsertSplinePoint(tool));
                self.placement_notice("Select position on spline for more control".to_owned());
                return true;
            }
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
            if self.click_hits_spline(tool.edit, tool.spline, position, window)
                && let Ok(index) = self.best_insert_index(tool.edit, tool.spline, pt)
                && let Ok(mut cmds) = self.files.commands(tool.edit.document)
                && cmds
                    .edit_sketch_spline(
                        tool.edit.sketch,
                        "Insert Control Vertex",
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
                tool.chooser_visible = true;
            }
            self.placement_notice("Select position on spline for more control".to_owned());
        }
        self.sketch_tool = Some(SketchToolState::InsertSplinePoint(tool));
        true
    }

    fn click_hits_spline(
        &self,
        edit: HeadSketchEdit,
        spline_id: SketchEntityId,
        pixel: [i32; 2],
        window: &dyn HeadWindow,
    ) -> bool {
        let Ok(session) = self.files.workspace().session(edit.document) else {
            return false;
        };
        let Ok(placed) = session.snapshot().sketches.get(edit.sketch) else {
            return false;
        };
        let geometry = placed.geometry();
        let Ok(sampled) = oblikovati_martensite::planar_curve::sketch::sample_sketch_entity(
            geometry,
            spline_id,
            oblikovati_martensite::planar_curve::sketch::SketchSamplingOptionsV1 {
                working_scale: 1.0,
                deflection: 0.0005,
                maximum_curve_points: 512,
            },
        ) else {
            return false;
        };
        let oblikovati_martensite::planar_curve::sketch::SketchDisplayPrimitive::Curve(pts) =
            sampled.primitive
        else {
            return false;
        };
        let Ok(pixels) = window.sketch_pixels(edit.plane, &pts) else {
            return false;
        };
        pixels
            .windows(2)
            .any(|seg| super::helpers::screen_segment_distance(pixel, seg[0], seg[1]) <= 24.0)
    }
}
