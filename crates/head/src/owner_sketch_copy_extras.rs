// SPDX-License-Identifier: GPL-2.0-only
//! Precise input, triad handling, and sketch clipboard paste for sketch Copy.
use super::super::super::*;
use super::{CopyStage, SketchCopyState, copy_pointer, is_cancel};
use crate::{HeadSketchEdit, HeadWindow, sketch_tool::SketchToolState};
use oblikovati_api::client::Client;
use oblikovati_gui::GuiPrecisePoint;
use oblikovati_model::{document_sketch::DocumentSketchId, sketch::SketchEntityId};
use oblikovati_viewport::{ViewportEvent, ViewportInput, ViewportPhysicalKey};

#[derive(Clone, Debug)]
pub(in crate::owner) struct SketchClipboardPayload {
    pub document: u64,
    pub sketch: DocumentSketchId,
    pub entities: Vec<SketchEntityId>,
    pub base: [f64; 2],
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
    pub(super) fn copy_selection_center(
        &self,
        edit: HeadSketchEdit,
        entities: &[SketchEntityId],
    ) -> Option<[f64; 2]> {
        let session = self.files.workspace().session(edit.document).ok()?;
        let geometry = session
            .snapshot()
            .sketches
            .get(edit.sketch)
            .ok()?
            .geometry();
        let first = *entities.first()?;
        if let Ok(circle) = geometry.circle(first) {
            return Some(geometry.point(circle.center).ok()?.position);
        }
        if let Ok(ellipse) = geometry.ellipse(first) {
            return Some(geometry.point(ellipse.center()).ok()?.position);
        }
        if let Ok(arc) = geometry.arc(first) {
            return Some(geometry.point(arc.center).ok()?.position);
        }
        if let Ok(point) = geometry.point(first) {
            return Some(point.position);
        }
        if let Ok(line) = geometry.line(first) {
            let start = geometry.point(line.endpoints[0]).ok()?.position;
            let end = geometry.point(line.endpoints[1]).ok()?.position;
            return Some([(start[0] + end[0]) * 0.5, (start[1] + end[1]) * 0.5]);
        }
        None
    }

    pub(in crate::owner) fn copy_precise_target(
        &self,
    ) -> Option<(HeadSketchEdit, Option<[f64; 2]>)> {
        let Some(SketchToolState::Copy(tool)) = &self.sketch_tool else {
            return None;
        };
        if matches!(tool.stage, CopyStage::Geometry)
            || !self.sketch_context_valid(tool.edit.document, tool.edit.sketch, tool.generation)
        {
            return None;
        }
        Some((tool.edit, tool.pointer))
    }

    pub(in crate::owner) fn transform_precise_target(
        &self,
    ) -> Option<(HeadSketchEdit, Option<[f64; 2]>)> {
        if let Some(SketchToolState::Polygon(tool)) = self.sketch_tool.as_ref() {
            return Some((tool.edit, tool.cursor));
        }
        self.move_precise_target()
            .or_else(|| self.copy_precise_target())
            .or_else(|| self.rotate_precise_target())
            .or_else(|| self.scale_precise_target())
            .or_else(|| self.stretch_precise_target())
    }

    pub(in crate::owner) fn precise_transform_point(
        &mut self,
        tool: SketchToolState,
        point: &oblikovati_gui::GuiPrecisePoint,
    ) -> (SketchToolState, Result<(), String>) {
        match tool {
            SketchToolState::Move(mut t) => {
                let r = self.precise_move_point(&mut t, point);
                (SketchToolState::Move(t), r)
            }
            SketchToolState::Copy(mut t) => {
                let r = self.precise_copy_point(&mut t, point);
                (SketchToolState::Copy(t), r)
            }
            SketchToolState::Rotate(mut t) => {
                let r = self.precise_rotate_point(&mut t, point);
                (SketchToolState::Rotate(t), r)
            }
            SketchToolState::Scale(mut t) => {
                let r = self.precise_scale_point(&mut t, point);
                (SketchToolState::Scale(t), r)
            }
            SketchToolState::Stretch(mut t) => {
                let r = self.precise_stretch_point(&mut t, point);
                (SketchToolState::Stretch(t), r)
            }
            other => (
                other,
                Err(format!("precise point {point:?}: expected a point tool")),
            ),
        }
    }

    pub(in crate::owner) fn reset_precise_triad(&mut self) {
        self.sketch_memory.triad = None;
        if let Some(SketchToolState::Copy(tool)) = self.sketch_tool.as_mut() {
            tool.pointer = None;
        }
        if let Some(SketchToolState::Stretch(tool)) = self.sketch_tool.as_mut() {
            tool.pointer = None;
        }
    }

    pub(in crate::owner) fn precise_copy_point(
        &mut self,
        tool: &mut SketchCopyState,
        point: &GuiPrecisePoint,
    ) -> Result<(), String> {
        if !self.sketch_context_valid(tool.edit.document, tool.edit.sketch, tool.generation) {
            return Err(format!(
                "precise copy {point:?}: expected an unchanged sketch"
            ));
        }
        let position = self.precise_position(tool.edit.document, point)?;
        match tool.stage {
            CopyStage::Base => self.set_copy_base(tool, position),
            CopyStage::Target(base) => {
                self.copy_to_point(tool, base, position, true)?;
            }
            CopyStage::Geometry => {
                return Err(format!(
                    "precise copy {point:?}: expected a base or end point"
                ));
            }
        }
        Ok(())
    }

    pub(super) fn copy_triad_event(
        &mut self,
        tool: &SketchCopyState,
        event: ViewportEvent,
        window: &dyn HeadWindow,
    ) -> Result<(), String> {
        use super::super::super::owner_precise_input::TriadPick;
        if is_cancel(event) {
            self.sketch_memory.triad_pick = None;
        } else if let Some((pixel, true)) = copy_pointer(event) {
            self.sketch_memory.triad_pick = match self.sketch_memory.triad_pick {
                Some(TriadPick::Source) => Some(TriadPick::Target),
                Some(TriadPick::Target) => {
                    if let Some(hit) = self.resolve_sketch_hit(
                        tool.edit,
                        pixel,
                        window,
                        super::super::super::sketch_picking::SketchPickFilter::Any,
                    )? {
                        let session = self
                            .files
                            .workspace()
                            .session(tool.edit.document)
                            .map_err(|e| e.to_string())?;
                        let geometry = session
                            .snapshot()
                            .sketches
                            .get(tool.edit.sketch)
                            .map_err(|e| e.to_string())?
                            .geometry();
                        if let Ok(point) = geometry.point(hit.entity) {
                            self.sketch_memory.triad = Some(point.position);
                        }
                    }
                    None
                }
                None => None,
            };
        }
        let prompt = match (self.sketch_memory.triad_pick, tool.stage) {
            (Some(TriadPick::Source), _) => "Select the triad's origin",
            (Some(TriadPick::Target), _) => "Select the triad's new position",
            (None, CopyStage::Geometry) => "Copy: Select geometry",
            (None, CopyStage::Base) => "Copy: Select base point",
            (None, CopyStage::Target(_)) => "Copy: Select end point",
        };
        self.placement_notice(prompt.into());
        Ok(())
    }

    pub(in crate::owner) fn sketch_clipboard_event(
        &mut self,
        event: ViewportEvent,
        window: &dyn HeadWindow,
    ) -> Result<bool, String> {
        let Some(edit) = self.active_sketch_edit() else {
            return Ok(false);
        };
        if let ViewportEvent::Input(ViewportInput::Motion { position, .. }) = event {
            if let Some(point) = window.sketch_point(position, edit.plane)? {
                self.sketch_memory.last_pointer = Some(point);
            }
            return Ok(false);
        }
        let ViewportEvent::Input(ViewportInput::PhysicalKey {
            key: ViewportPhysicalKey::V,
            pressed: true,
            modifiers,
            ..
        }) = event
        else {
            return Ok(false);
        };
        if !modifiers.control || modifiers.alt || modifiers.super_key {
            return Ok(false);
        }
        let Some(payload) = self.sketch_memory.clipboard.clone() else {
            return Ok(false);
        };
        if payload.document != edit.document || payload.sketch != edit.sketch {
            return Ok(false);
        }
        self.require_move_transaction_clear(edit.document)?;
        let target = self
            .sketch_memory
            .last_pointer
            .unwrap_or([payload.base[0] + 1., payload.base[1]]);
        let vector = [target[0] - payload.base[0], target[1] - payload.base[1]];
        let request = self.sketch_copy_request(edit, &payload.entities, vector)?;
        Client::new(self.document_host())
            .sketch()
            .transform(&request)
            .map_err(|e| e.to_string())?;
        Ok(true)
    }

    pub(in crate::owner) fn takes_command_alias(&self) -> bool {
        if let Some(crate::sketch_tool::SketchToolState::Offset(tool)) = &self.sketch_tool {
            return tool.takes_command_alias();
        }
        self.placement_state()
            .is_some_and(|tool| tool.takes_command_alias())
    }
}
