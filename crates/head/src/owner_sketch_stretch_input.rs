// SPDX-License-Identifier: GPL-2.0-only
//! Viewport picking, base/target snapping, and Precise Input for 2D Sketch Stretch.
use super::super::super::*;
use super::{SketchStretchState, StretchStage};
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

fn stretch_pointer(event: ViewportEvent) -> Option<([i32; 2], bool)> {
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
    pub(in crate::owner) fn process_sketch_stretch(
        &mut self,
        mut tool: Box<SketchStretchState>,
        event: ViewportEvent,
        window: &dyn HeadWindow,
    ) -> bool {
        if self.sketch_memory.triad_pick.is_some() {
            let result = self.stretch_triad_event(&mut tool, event, window);
            if let Err(cause) = result {
                self.command_notice = Some(DesktopCommandNotice::AuthoringFailed { cause });
            }
            self.sketch_tool = Some(SketchToolState::Stretch(tool));
            return true;
        }
        if is_cancel(event) {
            let clear = self.clear_geometric_picks(tool.edit);
            self.command_notice = Some(match clear {
                Ok(()) => DesktopCommandNotice::Ready,
                Err(cause) => DesktopCommandNotice::AuthoringFailed { cause },
            });
            return true;
        }
        if matches!(
            tool.stage,
            StretchStage::ConfirmDimRelax(_) | StretchStage::ConfirmGeomRemove(_)
        ) {
            self.sketch_tool = Some(SketchToolState::Stretch(tool));
            return false;
        }
        let outcome = self.stretch_event(&mut tool, event, window);
        let changed = !matches!(outcome, Ok(false));
        if let Err(cause) = outcome {
            self.command_notice = Some(DesktopCommandNotice::AuthoringFailed { cause });
        }
        self.sketch_tool = Some(SketchToolState::Stretch(tool));
        changed
    }

    fn stretch_event(
        &mut self,
        tool: &mut SketchStretchState,
        event: ViewportEvent,
        window: &dyn HeadWindow,
    ) -> Result<bool, String> {
        if window.navigation_active() {
            return Ok(false);
        }
        let Some((position, click)) = stretch_pointer(event) else {
            return Ok(false);
        };
        match tool.stage {
            StretchStage::Geometry if click => self.stretch_select(tool, position, window),
            StretchStage::BasePoint => self.stretch_base_pick(tool, position, click, window),
            StretchStage::Target(base) => {
                self.stretch_target_pick(tool, base, position, click, window)
            }
            _ => Ok(false),
        }
    }

    fn stretch_select(
        &mut self,
        tool: &mut SketchStretchState,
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
        let single = self.sketch_memory.stretch_optimize_single;
        let mode = if single {
            SelectionClickMode::Replace
        } else {
            SelectionClickMode::Toggle
        };
        self.store_sketch_click(tool.edit, Some(hit.entity), mode)?;
        if single {
            tool.entities.clear();
            tool.entities.push(hit.entity);
            tool.stage = StretchStage::BasePoint;
            self.placement_notice("Stretch: Select base point".into());
        } else if let Some(index) = tool.entities.iter().position(|id| *id == hit.entity) {
            tool.entities.remove(index);
        } else {
            tool.entities.push(hit.entity);
        }
        Ok(true)
    }

    fn stretch_base_pick(
        &mut self,
        tool: &mut SketchStretchState,
        pixel: [i32; 2],
        click: bool,
        window: &dyn HeadWindow,
    ) -> Result<bool, String> {
        let Some(base) = self.snap_stretch_point(tool.edit, pixel, None, window)? else {
            return Ok(false);
        };
        tool.pointer = Some(base);
        if !click {
            return Ok(true);
        }
        self.enter_stretch_base(tool, base);
        Ok(true)
    }

    fn stretch_target_pick(
        &mut self,
        tool: &mut SketchStretchState,
        base: [f64; 2],
        pixel: [i32; 2],
        click: bool,
        window: &dyn HeadWindow,
    ) -> Result<bool, String> {
        let Some(point) = self.snap_stretch_point(tool.edit, pixel, Some(base), window)? else {
            return Ok(false);
        };
        tool.pointer = Some(point);
        self.stretch_to_point(tool, base, point, click)
    }

    fn snap_stretch_point(
        &self,
        edit: HeadSketchEdit,
        pixel: [i32; 2],
        exclude: Option<[f64; 2]>,
        window: &dyn HeadWindow,
    ) -> Result<Option<[f64; 2]>, String> {
        let Some(raw) = window.sketch_point(pixel, edit.plane)? else {
            return Ok(None);
        };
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
        for pos in geometry
            .points()
            .iter()
            .map(|p| p.position)
            .chain(std::iter::once([0.0, 0.0]))
        {
            if exclude.is_some_and(|ex| (pos[0] - ex[0]).hypot(pos[1] - ex[1]) < 1e-6) {
                continue;
            }
            if let Ok(projected) = window.sketch_pixel(edit.plane, pos) {
                let dx = i64::from(projected[0]) - i64::from(pixel[0]);
                let dy = i64::from(projected[1]) - i64::from(pixel[1]);
                let dist_sq = dx * dx + dy * dy;
                if dist_sq <= 64 && best.is_none_or(|(bd, _)| dist_sq < bd) {
                    best = Some((dist_sq, pos));
                }
            }
        }
        Ok(Some(best.map_or(raw, |(_, pos)| pos)))
    }

    pub(in crate::owner) fn stretch_precise_target(
        &self,
    ) -> Option<(HeadSketchEdit, Option<[f64; 2]>)> {
        let Some(SketchToolState::Stretch(tool)) = &self.sketch_tool else {
            return None;
        };
        if !matches!(
            tool.stage,
            StretchStage::BasePoint | StretchStage::Target(_)
        ) || !self.sketch_context_valid(tool.edit.document, tool.edit.sketch, tool.generation)
        {
            return None;
        }
        Some((tool.edit, tool.pointer))
    }

    pub(in crate::owner) fn precise_stretch_point(
        &mut self,
        tool: &mut SketchStretchState,
        point: &GuiPrecisePoint,
    ) -> Result<(), String> {
        if !self.sketch_context_valid(tool.edit.document, tool.edit.sketch, tool.generation) {
            return Err(format!(
                "precise stretch {point:?}: expected an unchanged sketch"
            ));
        }
        let position = self.precise_position(tool.edit.document, point)?;
        match tool.stage {
            StretchStage::BasePoint => self.enter_stretch_base(tool, position),
            StretchStage::Target(base) => {
                self.stretch_to_point(tool, base, position, true)?;
            }
            _ => {
                return Err(format!(
                    "precise stretch {point:?}: expected BasePoint or Target stage"
                ));
            }
        }
        Ok(())
    }

    fn stretch_triad_event(
        &mut self,
        tool: &mut SketchStretchState,
        event: ViewportEvent,
        window: &dyn HeadWindow,
    ) -> Result<(), String> {
        use super::super::super::owner_precise_input::TriadPick;
        if is_cancel(event) {
            self.sketch_memory.triad_pick = None;
        } else if let Some((pixel, true)) = stretch_pointer(event) {
            self.sketch_memory.triad_pick = match self.sketch_memory.triad_pick {
                Some(TriadPick::Source) => Some(TriadPick::Target),
                Some(TriadPick::Target) => {
                    self.sketch_memory.triad =
                        self.snap_stretch_point(tool.edit, pixel, None, window)?;
                    tool.stage = StretchStage::BasePoint;
                    tool.preview = None;
                    None
                }
                None => None,
            };
        }
        let prompt = match (self.sketch_memory.triad_pick, tool.stage) {
            (Some(TriadPick::Source), _) => "Select the triad's origin",
            (Some(TriadPick::Target), _) => "Select the triad's new position",
            (None, StretchStage::Geometry) => "Stretch: Select geometry",
            (None, StretchStage::BasePoint) => "Stretch: Select base point",
            (None, StretchStage::ConfirmDimRelax(_)) => "Stretch: Relax dimensions?",
            (None, StretchStage::ConfirmGeomRemove(_)) => "Stretch: Remove constraints?",
            (None, StretchStage::Target(_)) => "Stretch: Select end point",
        };
        self.placement_notice(prompt.into());
        Ok(())
    }
}
