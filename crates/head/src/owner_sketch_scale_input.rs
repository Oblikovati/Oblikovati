// SPDX-License-Identifier: GPL-2.0-only
//! Viewport picking, base-point snapping, Measure-for-factor, and Precise Input for 2D Sketch Scale.
use super::super::super::*;
use super::{ScaleStage, SketchScaleState};
use crate::{HeadSketchEdit, HeadWindow, sketch_tool::SketchToolState};
use oblikovati_gui::GuiPrecisePoint;
use oblikovati_martensite::planar_curve::sketch::measure_sketch_curve;
use oblikovati_model::quantity::Dimension;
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

fn scale_pointer(event: ViewportEvent) -> Option<([i32; 2], bool)> {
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
    pub(in crate::owner) fn process_sketch_scale(
        &mut self,
        mut tool: Box<SketchScaleState>,
        event: ViewportEvent,
        window: &dyn HeadWindow,
    ) -> bool {
        if self.sketch_memory.triad_pick.is_some() {
            let result = self.scale_triad_event(&tool, event, window);
            if let Err(cause) = result {
                self.command_notice = Some(DesktopCommandNotice::AuthoringFailed { cause });
            }
            self.sketch_tool = Some(SketchToolState::Scale(tool));
            return true;
        }
        if is_cancel(event) && matches!(tool.stage, ScaleStage::ConstrainedRejection) {
            self.sketch_tool = Some(SketchToolState::Scale(tool));
            if let Err(cause) = self.cancel_scale_rejection() {
                self.command_notice = Some(DesktopCommandNotice::AuthoringFailed { cause });
            }
            return true;
        }
        if is_cancel(event) {
            let keep_feature_prompt = tool.picking_dimension;
            let clear = self.clear_geometric_picks(tool.edit);
            if keep_feature_prompt {
                self.placement_notice("Select a feature, then select a dimension".into());
            } else {
                self.command_notice = Some(match clear {
                    Ok(()) => DesktopCommandNotice::Ready,
                    Err(cause) => DesktopCommandNotice::AuthoringFailed { cause },
                });
            }
            return true;
        }
        if matches!(
            tool.stage,
            ScaleStage::ConfirmDimRelax(_) | ScaleStage::ConfirmGeomRemove(_)
        ) {
            self.sketch_tool = Some(SketchToolState::Scale(tool));
            return false;
        }
        let outcome = self.scale_event(&mut tool, event, window);
        let changed = !matches!(outcome, Ok(false));
        if let Err(cause) = outcome {
            self.command_notice = Some(DesktopCommandNotice::AuthoringFailed { cause });
        }
        self.sketch_tool = Some(SketchToolState::Scale(tool));
        changed
    }

    fn scale_event(
        &mut self,
        tool: &mut SketchScaleState,
        event: ViewportEvent,
        window: &dyn HeadWindow,
    ) -> Result<bool, String> {
        if window.navigation_active() {
            return Ok(false);
        }
        let Some((position, click)) = scale_pointer(event) else {
            return Ok(false);
        };
        if tool.measuring_factor && click {
            return self.scale_measure_pick(tool, position, window);
        }
        if tool.picking_dimension && click {
            return Ok(true);
        }
        match tool.stage {
            ScaleStage::Geometry if click => self.scale_select(tool, position, window),
            ScaleStage::BasePoint => self.scale_base_pick(tool, position, click, window),
            _ => Ok(false),
        }
    }

    fn scale_measure_pick(
        &mut self,
        tool: &mut SketchScaleState,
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
        let session = self
            .files
            .workspace()
            .session(tool.edit.document)
            .map_err(|e| e.to_string())?;
        let snapshot = session.snapshot();
        let geometry = snapshot
            .sketches
            .get(tool.edit.sketch)
            .map_err(|e| e.to_string())?
            .geometry();
        let measured = measure_sketch_curve(geometry, hit.entity).map_err(|e| e.to_string())?;
        let units = snapshot.parameters.units();
        let unit = units.preferred_name(Dimension::Length);
        let display_len = units.to_preferred(oblikovati_model::quantity::Quantity::new(
            measured.length,
            Dimension::Length,
        ));
        let formatted = format!("{display_len:.3} {unit}");
        let (value, invalid, tooltip) =
            super::constraints::evaluate_scale_factor(&snapshot.parameters, &formatted);
        tool.measuring_factor = false;
        tool.factor_text = formatted;
        tool.factor_revision = tool.factor_revision.wrapping_add(1);
        tool.factor_value = value;
        tool.factor_invalid = invalid;
        tool.factor_tooltip = tooltip;
        Ok(true)
    }

    fn scale_select(
        &mut self,
        tool: &mut SketchScaleState,
        pixel: [i32; 2],
        window: &dyn HeadWindow,
    ) -> Result<bool, String> {
        let entity = if let Some(hit) = self.resolve_sketch_hit(
            tool.edit,
            pixel,
            window,
            crate::owner::sketch_picking::SketchPickFilter::Any,
        )? {
            hit.entity
        } else {
            let session = self
                .files
                .workspace()
                .session(tool.edit.document)
                .map_err(|e| e.to_string())?;
            let Some((id, _, _)) =
                crate::owner::sketch_tools_gui::sketch_image::props::image_boundary_pick(
                    session.snapshot(),
                    tool.edit,
                    pixel,
                    window,
                )
            else {
                return Ok(false);
            };
            id
        };
        let single = self.sketch_memory.scale_optimize_single;
        let mode = if single {
            SelectionClickMode::Replace
        } else {
            SelectionClickMode::Toggle
        };
        self.store_sketch_click(tool.edit, Some(entity), mode)?;
        if single {
            tool.entities.clear();
            tool.entities.push(entity);
            tool.stage = ScaleStage::BasePoint;
            self.placement_notice("Scale: Select base point".into());
        } else if let Some(index) = tool.entities.iter().position(|id| *id == entity) {
            tool.entities.remove(index);
        } else {
            tool.entities.push(entity);
        }
        Ok(true)
    }

    fn scale_base_pick(
        &mut self,
        tool: &mut SketchScaleState,
        pixel: [i32; 2],
        click: bool,
        window: &dyn HeadWindow,
    ) -> Result<bool, String> {
        let Some(point) = self.snap_scale_base(tool.edit, pixel, window)? else {
            return Ok(false);
        };
        tool.pointer = Some(point);
        if !click {
            return Ok(true);
        }
        self.enter_scale_base(tool, point);
        Ok(true)
    }

    fn snap_scale_base(
        &self,
        edit: HeadSketchEdit,
        pixel: [i32; 2],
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
        let placed = session
            .snapshot()
            .sketches
            .get(edit.sketch)
            .map_err(|e| e.to_string())?;
        let geometry = placed.geometry();
        let mut best: Option<(i64, [f64; 2])> = None;
        for pos in geometry
            .points()
            .iter()
            .map(|p| p.position)
            .chain(
                placed
                    .images()
                    .iter()
                    .filter(|img| img.visible)
                    .flat_map(|img| img.corners()),
            )
            .chain(std::iter::once([0.0, 0.0]))
        {
            if let Ok(projected) = window.sketch_pixel(edit.plane, pos) {
                let dx = i64::from(projected[0]) - i64::from(pixel[0]);
                let dy = i64::from(projected[1]) - i64::from(pixel[1]);
                let dist_sq = dx * dx + dy * dy;
                if dist_sq <= 256 && best.is_none_or(|(bd, _)| dist_sq < bd) {
                    best = Some((dist_sq, pos));
                }
            }
        }
        Ok(Some(best.map_or(raw, |(_, pos)| pos)))
    }

    pub(in crate::owner) fn scale_precise_target(
        &self,
    ) -> Option<(HeadSketchEdit, Option<[f64; 2]>)> {
        let Some(SketchToolState::Scale(tool)) = &self.sketch_tool else {
            return None;
        };
        if !matches!(tool.stage, ScaleStage::BasePoint)
            || !self.sketch_context_valid(tool.edit.document, tool.edit.sketch, tool.generation)
        {
            return None;
        }
        Some((tool.edit, tool.pointer))
    }

    pub(in crate::owner) fn precise_scale_point(
        &mut self,
        tool: &mut SketchScaleState,
        point: &GuiPrecisePoint,
    ) -> Result<(), String> {
        if !self.sketch_context_valid(tool.edit.document, tool.edit.sketch, tool.generation) {
            return Err(format!(
                "precise scale {point:?}: expected an unchanged sketch"
            ));
        }
        if !matches!(tool.stage, ScaleStage::BasePoint) {
            return Err(format!(
                "precise scale {point:?}: expected base point selection"
            ));
        }
        let position = self.precise_position(tool.edit.document, point)?;
        tool.pointer = Some(position);
        self.enter_scale_base(tool, position);
        Ok(())
    }

    fn scale_triad_event(
        &mut self,
        tool: &SketchScaleState,
        event: ViewportEvent,
        window: &dyn HeadWindow,
    ) -> Result<(), String> {
        use super::super::super::owner_precise_input::TriadPick;
        if is_cancel(event) {
            self.sketch_memory.triad_pick = None;
        } else if let Some((pixel, true)) = scale_pointer(event) {
            self.sketch_memory.triad_pick = match self.sketch_memory.triad_pick {
                Some(TriadPick::Source) => Some(TriadPick::Target),
                Some(TriadPick::Target) => {
                    if let Some(pos) = self.snap_scale_base(tool.edit, pixel, window)? {
                        self.sketch_memory.triad = Some(pos);
                    }
                    None
                }
                None => None,
            };
        }
        let prompt = match self.sketch_memory.triad_pick {
            Some(TriadPick::Source) => "Select the triad's origin",
            Some(TriadPick::Target) => "Select the triad's new position",
            None => "Scale: Select base point",
        };
        self.placement_notice(prompt.into());
        Ok(())
    }
}
