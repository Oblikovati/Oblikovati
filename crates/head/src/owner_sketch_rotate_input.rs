// SPDX-License-Identifier: GPL-2.0-only
//! Viewport picking, center snapping, Precise Input, and triad routing for 2D Sketch Rotate.
use super::super::super::*;
use super::{RotateStage, SketchRotateState};
use crate::{HeadSketchEdit, HeadWindow, sketch_tool::SketchToolState};
use oblikovati_gui::GuiPrecisePoint;
use oblikovati_viewport::ViewportEvent;

fn is_cancel(event: ViewportEvent) -> bool {
    crate::owner::owner_shared::is_cancel_key(event)
}

fn rotate_pointer(event: ViewportEvent) -> Option<([i32; 2], bool)> {
    crate::owner::owner_shared::sketch_pointer_event(event)
}

impl_desktop_owner! {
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
        let Some(entity) = self.pick_sketch_entity_any(tool.edit, pixel, window)? else {
            return Ok(false);
        };
        let single = self.sketch_memory.rotate_optimize_single;
        if self.apply_transform_entity_selection(tool.edit, &mut tool.entities, entity, single)? {
            tool.stage = RotateStage::Center;
            self.placement_notice("Rotate: Select center point".into());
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
        self.snap_sketch_point_px(edit, pixel, window, 64, None)
    }

    pub(in crate::owner) fn rotate_precise_target(
        &self,
    ) -> Option<(HeadSketchEdit, Option<[f64; 2]>)> {
        let SketchToolState::Rotate(tool) = self.sketch_tool.as_ref()? else {
            return None;
        };
        self.active_sketch_precise_target(
            tool.edit,
            tool.generation,
            tool.pointer,
            matches!(
                tool.stage,
                RotateStage::Center | RotateStage::PendingPreciseCenter(_)
            ),
        )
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
        let fallback = match tool.stage {
            RotateStage::Geometry => "Rotate: Select geometry",
            RotateStage::Center | RotateStage::PendingPreciseCenter(_) => {
                "Rotate: Select center point"
            }
            RotateStage::ConfirmConstraintRemoval(_) => "Rotate: Remove constraints?",
            RotateStage::Angle(_) => "Rotate: Enter angle",
            RotateStage::ConstrainedRejection => "Rotate could not be completed",
        };
        self.advance_sketch_triad_event(tool.edit, event, window, fallback)
    }
}
