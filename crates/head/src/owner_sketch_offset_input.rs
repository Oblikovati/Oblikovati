// SPDX-License-Identifier: GPL-2.0-only
//! Event handling, point snapping, numeric distance parsing, and commit for 2D Sketch Offset.
use super::super::sketch_picking::{SketchPickFilter, ordinary_click, screen_distance};
use super::super::*;
use super::sketch_offset::{
    OffsetStage, SELECT_CURVE_PROMPT, SELECT_MORE_PROMPT, SELECT_POSITION_PROMPT, SketchOffsetState,
};
use crate::{HeadWindow, sketch_tool::SketchToolState};
use oblikovati_model::sketch::SketchEntityId;
use oblikovati_session::{
    SketchOffsetOptions,
    selection::{SelectionClickMode, SketchPickTarget},
    sketch_offset_math::{
        can_append_to_offset_chain, offset_chain_for_seed, pointer_offset_distance,
    },
};
use oblikovati_viewport::{ViewportEvent, ViewportInput, ViewportKey, ViewportPhysicalKey};

const SNAP_REACH_PX: f64 = 12.0;

/// Parse a user-typed offset distance into centimeters; returns `None` for non-positive or invalid text.
pub(super) fn parse_offset_distance_cm(raw: &str) -> Option<f64> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return None;
    }
    let lower = trimmed.to_ascii_lowercase();
    let (number_str, scale_to_cm) = if let Some(rest) = lower.strip_suffix("mm") {
        (rest.trim(), 0.1)
    } else if let Some(rest) = lower.strip_suffix("cm") {
        (rest.trim(), 1.0)
    } else if let Some(rest) = lower.strip_suffix("in") {
        (rest.trim(), 2.54)
    } else if let Some(rest) = lower.strip_suffix('m') {
        (rest.trim(), 100.0)
    } else {
        (trimmed, 0.1)
    };
    let value: f64 = number_str.parse().ok()?;
    if !value.is_finite() || value <= 0.0 {
        return None;
    }
    Some(value * scale_to_cm)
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
    pub(in crate::owner) fn process_sketch_offset(
        &mut self,
        mut tool: Box<SketchOffsetState>,
        event: ViewportEvent,
        window: &dyn HeadWindow,
    ) -> bool {
        if is_cancel_event(&event) {
            if tool.stage == OffsetStage::Positioning
                && tool.hud_focused
                && tool.typed_distance.is_some()
                && !tool.typed_submitted
            {
                tool.typed_distance = None;
                tool.typed_invalid = false;
                tool.typed_submitted = false;
                let _ = self.refresh_offset_preview(&mut tool);
                self.placement_notice(SELECT_POSITION_PROMPT.into());
                self.sketch_tool = Some(SketchToolState::Offset(tool));
                return true;
            }
            self.sketch_alias.clear();
            let _ = self.clear_geometric_picks(tool.edit);
            self.command_notice = Some(DesktopCommandNotice::Ready);
            return true;
        }
        let outcome = match tool.stage {
            OffsetStage::Selecting => self.handle_offset_selecting(&mut tool, event, window),
            OffsetStage::Positioning => self.handle_offset_positioning(&mut tool, event, window),
        };
        self.sketch_tool = Some(SketchToolState::Offset(tool));
        outcome.unwrap_or_else(|cause| {
            self.command_notice = Some(DesktopCommandNotice::AuthoringFailed { cause });
            true
        })
    }

    fn handle_offset_selecting(
        &mut self,
        tool: &mut SketchOffsetState,
        event: ViewportEvent,
        window: &dyn HeadWindow,
    ) -> Result<bool, String> {
        let Some((pixel, _)) = ordinary_click(event).filter(|_| !window.navigation_active()) else {
            return Ok(false);
        };
        let Some(hit) =
            self.resolve_sketch_hit(tool.edit, pixel, window, SketchPickFilter::Curves)?
        else {
            return Ok(false);
        };
        let loop_select = self.sketch_memory.offset_loop_select;
        let next_selection = {
            let session = self
                .files
                .workspace()
                .session(tool.edit.document)
                .map_err(|cause| cause.to_string())?;
            let geometry = session
                .snapshot()
                .sketches
                .get(tool.edit.sketch)
                .map_err(|cause| cause.to_string())?
                .geometry();
            if loop_select {
                let chain = offset_chain_for_seed(geometry, hit.entity, true);
                if chain.is_empty() {
                    return Ok(false);
                }
                (chain, true)
            } else {
                if !can_append_to_offset_chain(geometry, &tool.selected_curves, hit.entity) {
                    return Ok(true);
                }
                let mut chain = tool.selected_curves.clone();
                chain.push(hit.entity);
                (chain, false)
            }
        };
        tool.selected_curves = next_selection.0;
        self.highlight_offset_curves(tool.edit, &tool.selected_curves)?;
        tool.pointer_pixel = Some(pixel);
        if next_selection.1 {
            tool.stage = OffsetStage::Positioning;
            tool.hud_focused = true;
            tool.typed_distance = None;
            tool.typed_invalid = false;
            tool.typed_submitted = false;
            tool.side_point = None;
            self.refresh_offset_preview(tool)?;
            self.placement_notice(SELECT_POSITION_PROMPT.into());
        } else {
            self.placement_notice(SELECT_MORE_PROMPT.into());
        }
        Ok(true)
    }

    fn handle_offset_positioning(
        &mut self,
        tool: &mut SketchOffsetState,
        event: ViewportEvent,
        window: &dyn HeadWindow,
    ) -> Result<bool, String> {
        match event {
            ViewportEvent::Input(ViewportInput::Motion { position, .. })
                if !window.navigation_active() =>
            {
                let Some(point) = self.snap_offset_point(tool, position, window)? else {
                    return Ok(false);
                };
                tool.pointer_pixel = Some(position);
                tool.side_point = Some(point);
                self.refresh_offset_preview(tool)?;
                Ok(true)
            }
            ViewportEvent::Input(ViewportInput::Text(ch)) if tool.hud_focused => {
                if !ch.is_control() {
                    tool.typed_distance.get_or_insert_with(String::new).push(ch);
                    tool.typed_submitted = false;
                    self.refresh_offset_preview(tool)?;
                    return Ok(true);
                }
                Ok(false)
            }
            ViewportEvent::Input(ViewportInput::PhysicalKey {
                key: ViewportPhysicalKey::Backspace,
                pressed: true,
                ..
            }) if tool.hud_focused => {
                if let Some(typed) = tool.typed_distance.as_mut() {
                    typed.pop();
                    tool.typed_submitted = false;
                    if typed.is_empty() {
                        tool.typed_distance = None;
                    }
                    self.refresh_offset_preview(tool)?;
                    return Ok(true);
                }
                Ok(false)
            }
            ViewportEvent::Input(ViewportInput::PhysicalKey {
                key: ViewportPhysicalKey::Enter,
                pressed: true,
                ..
            }) if tool.hud_focused => self.commit_offset_from_state(tool),
            _ => {
                let Some((pixel, _)) =
                    ordinary_click(event).filter(|_| !window.navigation_active())
                else {
                    return Ok(false);
                };
                let Some(point) = self.snap_offset_point(tool, pixel, window)? else {
                    return Ok(false);
                };
                tool.pointer_pixel = Some(pixel);
                tool.side_point = Some(point);
                self.refresh_offset_preview(tool)?;
                self.commit_offset_from_state(tool)
            }
        }
    }

    fn commit_offset_from_state(&mut self, tool: &mut SketchOffsetState) -> Result<bool, String> {
        let side_point = match tool.side_point {
            Some(pt) => pt,
            None => {
                self.refresh_offset_preview(tool)?;
                match tool.side_point {
                    Some(pt) => pt,
                    None => return Ok(true),
                }
            }
        };
        let distance_cm = if let Some(typed) = &tool.typed_distance {
            tool.typed_submitted = true;
            let Some(parsed) = parse_offset_distance_cm(typed) else {
                tool.typed_invalid = true;
                tool.preview = None;
                self.placement_notice(SELECT_POSITION_PROMPT.into());
                return Ok(true);
            };
            tool.typed_invalid = false;
            parsed
        } else {
            let session = self
                .files
                .workspace()
                .session(tool.edit.document)
                .map_err(|cause| cause.to_string())?;
            let geometry = session
                .snapshot()
                .sketches
                .get(tool.edit.sketch)
                .map_err(|cause| cause.to_string())?
                .geometry();
            match pointer_offset_distance(geometry, &tool.selected_curves, side_point) {
                Some(d) if d > 1e-6 => d,
                _ => return Ok(true),
            }
        };
        let options = SketchOffsetOptions {
            constrain_offset: self.sketch_memory.offset_constrain_offset,
        };
        let outcome = self
            .files
            .commands(tool.edit.document)
            .map_err(|cause| cause.to_string())?
            .offset_sketch_curves(
                tool.edit.sketch,
                &tool.selected_curves,
                distance_cm,
                side_point,
                options,
            )
            .map_err(|cause| cause.to_string())?;
        if outcome.is_none() {
            tool.preview = None;
            self.placement_notice(SELECT_POSITION_PROMPT.into());
            return Ok(true);
        }
        self.clear_geometric_picks(tool.edit)?;
        tool.selected_curves.clear();
        tool.stage = OffsetStage::Selecting;
        tool.typed_distance = None;
        tool.typed_invalid = false;
        tool.side_point = None;
        tool.pointer_distance_cm = None;
        tool.hud_focused = true;
        tool.preview = None;
        tool.generation = self.capture_sketch_tool_context()?.1;
        self.placement_notice(SELECT_CURVE_PROMPT.into());
        Ok(true)
    }

    fn snap_offset_point(
        &self,
        tool: &SketchOffsetState,
        pixel: [i32; 2],
        window: &dyn HeadWindow,
    ) -> Result<Option<[f64; 2]>, String> {
        let session = self
            .files
            .workspace()
            .session(tool.edit.document)
            .map_err(|cause| cause.to_string())?;
        let geometry = session
            .snapshot()
            .sketches
            .get(tool.edit.sketch)
            .map_err(|cause| cause.to_string())?
            .geometry();
        let mut best: Option<(f64, [f64; 2])> = None;
        for pt in geometry.points() {
            if let Ok(px) = window.sketch_pixel(tool.edit.plane, pt.position) {
                let d = screen_distance(px, pixel);
                if d <= SNAP_REACH_PX && best.is_none_or(|(best_d, _)| d < best_d) {
                    best = Some((d, pt.position));
                }
            }
        }
        if let Some((_, pos)) = best {
            return Ok(Some(pos));
        }
        window.sketch_point(pixel, tool.edit.plane)
    }

    fn highlight_offset_curves(
        &mut self,
        edit: crate::HeadSketchEdit,
        curves: &[SketchEntityId],
    ) -> Result<(), String> {
        self.clear_geometric_picks(edit)?;
        for (i, &id) in curves.iter().enumerate() {
            let mode = if i == 0 {
                SelectionClickMode::Replace
            } else {
                SelectionClickMode::Toggle
            };
            self.store_sketch_target(edit, Some(SketchPickTarget::Entity(id)), mode)?;
        }
        Ok(())
    }
}

fn is_cancel_event(event: &ViewportEvent) -> bool {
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
