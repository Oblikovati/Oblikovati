// SPDX-License-Identifier: GPL-2.0-only
//! Viewport picking, center snapping, Precise Input, and triad routing for 2D Sketch Rotate.
use super::super::super::*;
use super::{RotateStage, SketchRotateState};
use crate::{HeadSketchEdit, HeadWindow, sketch_tool::SketchToolState};
use oblikovati_gui::GuiPrecisePoint;
use oblikovati_session::selection::SelectionClickMode;
use oblikovati_viewport::{
    ViewportButton, ViewportEvent, ViewportInput, ViewportKey, ViewportPhysicalKey,
};

fn is_cancel(event: ViewportEvent) -> bool {
    matches!(
        event,
        ViewportEvent::Input(ViewportInput::Key {
            key: ViewportKey::Cancel,
            pressed: true,
        }) | ViewportEvent::Input(ViewportInput::PhysicalKey {
            key: ViewportPhysicalKey::Escape,
            pressed: true,
            ..
        })
    )
}

fn rotate_pointer(event: ViewportEvent) -> Option<([i32; 2], bool)> {
    match event {
        ViewportEvent::Input(ViewportInput::Motion { position, .. }) => Some((position, false)),
        ViewportEvent::Input(ViewportInput::Button {
            button: ViewportButton::Left,
            pressed: true,
            position,
            modifiers,
        }) if !modifiers.alt && !modifiers.super_key => Some((position, true)),
        _ => None,
    }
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
    pub(in crate::owner) fn process_sketch_rotate(
        &mut self,
        mut tool: Box<SketchRotateState>,
        event: ViewportEvent,
        window: &dyn HeadWindow,
    ) -> bool {
        if self.sketch_memory.triad_pick.is_some() {
            let result = self.rotate_triad_event(&tool, event, window);
            if let Err(cause) = result {
                self.command_notice = Some(DesktopCommandNotice::AuthoringFailed { cause });
            }
            self.sketch_tool = Some(SketchToolState::Rotate(tool));
            return true;
        }
        if is_cancel(event) && matches!(tool.stage, RotateStage::ConstrainedRejection) {
            self.sketch_tool = Some(SketchToolState::Rotate(tool));
            if let Err(cause) = self.cancel_rotate_rejection() {
                self.command_notice = Some(DesktopCommandNotice::AuthoringFailed { cause });
            }
            return true;
        }
        if is_cancel(event) {
            self.command_notice = Some(match self.clear_geometric_picks(tool.edit) {
                Ok(()) => DesktopCommandNotice::Ready,
                Err(cause) => DesktopCommandNotice::AuthoringFailed { cause },
            });
            return true;
        }
        if matches!(tool.stage, RotateStage::ConfirmConstraintRemoval(_)) {
            self.sketch_tool = Some(SketchToolState::Rotate(tool));
            return false;
        }
        let outcome = self.rotate_event(&mut tool, event, window);
        let changed = !matches!(outcome, Ok(false));
        if let Err(cause) = outcome {
            self.command_notice = Some(DesktopCommandNotice::AuthoringFailed { cause });
        }
        self.sketch_tool = Some(SketchToolState::Rotate(tool));
        changed
    }

    fn rotate_event(
        &mut self,
        tool: &mut SketchRotateState,
        event: ViewportEvent,
        window: &dyn HeadWindow,
    ) -> Result<bool, String> {
        if window.navigation_active() {
            return Ok(false);
        }
        let Some((position, click)) = rotate_pointer(event) else {
            return Ok(false);
        };
        if tool.picking_dimension && click {
            tool.picking_dimension = false;
            return Ok(true);
        }
        match tool.stage {
            RotateStage::Geometry if click => self.rotate_select(tool, position, window),
            RotateStage::Center | RotateStage::PendingPreciseCenter(_) => {
                self.rotate_center_pick(tool, position, click, window)
            }
            _ => Ok(false),
        }
    }

    fn rotate_select(
        &mut self,
        tool: &mut SketchRotateState,
        pixel: [i32; 2],
        window: &dyn HeadWindow,
    ) -> Result<bool, String> {
        let Some(hit) = self.resolve_sketch_hit(
            tool.edit,
            pixel,
            window,
            crate::owner::sketch_picking::SketchPickFilter::Any,
        )?
        else {
            return Ok(false);
        };
        let single = self.sketch_memory.rotate_optimize_single;
        let mode = if single {
            SelectionClickMode::Replace
        } else {
            SelectionClickMode::Toggle
        };
        self.store_sketch_click(tool.edit, Some(hit.entity), mode)?;
        if single {
            tool.entities.clear();
            tool.entities.push(hit.entity);
            tool.stage = RotateStage::Center;
            self.placement_notice("Rotate: Select center point".into());
        } else if let Some(index) = tool.entities.iter().position(|id| *id == hit.entity) {
            tool.entities.remove(index);
        } else {
            tool.entities.push(hit.entity);
        }
        Ok(true)
    }

    fn rotate_center_pick(
        &mut self,
        tool: &mut SketchRotateState,
        pixel: [i32; 2],
        click: bool,
        window: &dyn HeadWindow,
    ) -> Result<bool, String> {
        let Some(point) = self.snap_rotate_center(tool.edit, pixel, window)? else {
            return Ok(false);
        };
        tool.pointer = Some(point);
        if !click {
            return Ok(true);
        }
        self.enter_rotate_center(tool, point, false);
        Ok(true)
    }

    fn snap_rotate_center(
        &self,
        edit: HeadSketchEdit,
        pixel: [i32; 2],
        window: &dyn HeadWindow,
    ) -> Result<Option<[f64; 2]>, String> {
        const SNAP_PX_SQ: i64 = 64;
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
        let mut best: Option<(i64, [f64; 2])> = None;
        for position in geometry
            .points()
            .iter()
            .map(|p| p.position)
            .chain(std::iter::once([0.0, 0.0]))
        {
            if let Ok(projected) = window.sketch_pixel(edit.plane, position) {
                let dx = i64::from(projected[0]) - i64::from(pixel[0]);
                let dy = i64::from(projected[1]) - i64::from(pixel[1]);
                let dist_sq = dx * dx + dy * dy;
                if dist_sq <= SNAP_PX_SQ && best.is_none_or(|(d, _)| dist_sq < d) {
                    best = Some((dist_sq, position));
                }
            }
        }
        if let Some((_, snapped)) = best {
            return Ok(Some(snapped));
        }
        window.sketch_point(pixel, edit.plane)
    }

    pub(in crate::owner) fn rotate_precise_target(
        &self,
    ) -> Option<(HeadSketchEdit, Option<[f64; 2]>)> {
        let Some(SketchToolState::Rotate(tool)) = &self.sketch_tool else {
            return None;
        };
        if !matches!(
            tool.stage,
            RotateStage::Center | RotateStage::PendingPreciseCenter(_)
        ) || !self.sketch_context_valid(tool.edit.document, tool.edit.sketch, tool.generation)
        {
            return None;
        }
        Some((tool.edit, tool.pointer))
    }

    pub(in crate::owner) fn precise_rotate_point(
        &mut self,
        tool: &mut SketchRotateState,
        point: &GuiPrecisePoint,
    ) -> Result<(), String> {
        if !self.sketch_context_valid(tool.edit.document, tool.edit.sketch, tool.generation) {
            return Err(format!(
                "precise rotate {point:?}: expected an unchanged sketch"
            ));
        }
        let position = self.precise_position(tool.edit.document, point)?;
        match tool.stage {
            RotateStage::Center | RotateStage::PendingPreciseCenter(_) => {
                self.enter_rotate_center(tool, position, true);
                Ok(())
            }
            _ => Err(format!("precise rotate {point:?}: expected center stage")),
        }
    }

    fn rotate_triad_event(
        &mut self,
        tool: &SketchRotateState,
        event: ViewportEvent,
        window: &dyn HeadWindow,
    ) -> Result<(), String> {
        use crate::owner::owner_precise_input::TriadPick;
        if is_cancel(event) {
            self.sketch_memory.triad_pick = None;
        } else if let Some((pixel, true)) = rotate_pointer(event) {
            self.sketch_memory.triad_pick = match self.sketch_memory.triad_pick {
                Some(TriadPick::Source) => Some(TriadPick::Target),
                Some(TriadPick::Target) => {
                    self.sketch_memory.triad = window.sketch_point(pixel, tool.edit.plane)?;
                    None
                }
                None => None,
            };
        }
        let prompt = match (self.sketch_memory.triad_pick, tool.stage) {
            (Some(TriadPick::Source), _) => "Select the triad's origin",
            (Some(TriadPick::Target), _) => "Select the triad's new position",
            (None, RotateStage::Geometry) => "Rotate: Select geometry",
            (None, RotateStage::Center | RotateStage::PendingPreciseCenter(_)) => {
                "Rotate: Select center point"
            }
            (None, RotateStage::ConfirmConstraintRemoval(_)) => "Rotate: Remove constraints?",
            (None, RotateStage::Angle(_)) => "Rotate: Enter angle",
            (None, RotateStage::ConstrainedRejection) => "Rotate could not be completed",
        };
        self.placement_notice(prompt.into());
        Ok(())
    }
}
