// SPDX-License-Identifier: GPL-2.0-only
//! Interactive Tangent Circle placement: picks three distinct support lines and commits a circle.
use super::sketch_picking::SketchPickFilter;
use super::*;
use crate::{HeadWindow, placement_input::SketchPlacementState};
use oblikovati_model::history::SketchTangentCircleCreation;

impl<
    O: TransactionObserver,
    W: WorkspaceObserver,
    F: DocumentFiles,
    G: GuidSource,
    R: DocumentObserverFactory<Observer = O> + HeadInvalidation,
    S: DispatchWakeup,
> DesktopOwner<O, W, F, G, R, S>
{
    pub(super) fn tangent_circle_cursor(
        &mut self,
        tool: &mut SketchPlacementState,
        window: &dyn HeadWindow,
        pixel: [i32; 2],
        place: bool,
    ) -> bool {
        tool.cursor_pixel = Some(pixel);
        let outcome = self.tangent_circle_pick(tool, window, pixel, place);
        match outcome {
            Ok(()) => {
                self.placement_notice(tool.prompt());
                false
            }
            Err(cause) => {
                tool.abandon_press();
                self.command_notice = Some(DesktopCommandNotice::PlacementFailed { cause });
                false
            }
        }
    }

    fn tangent_circle_pick(
        &mut self,
        tool: &mut SketchPlacementState,
        window: &dyn HeadWindow,
        pixel: [i32; 2],
        place: bool,
    ) -> Result<(), String> {
        let point = window.sketch_point(pixel, tool.plane)?;
        tool.set_cursor_point(point);
        if !place {
            return Ok(());
        }
        let Some(edit) = self.active_sketch_edit() else {
            return Ok(());
        };
        let Some(hit) = self.resolve_sketch_hit(edit, pixel, window, SketchPickFilter::Lines)?
        else {
            return Ok(());
        };
        if tool.tangent_circle_contains(hit.entity) {
            return Ok(());
        }
        let Some((lines, picks)) = tool.push_tangent_circle_pick(hit.entity, hit.position) else {
            return Ok(());
        };
        let report = self
            .files
            .commands(tool.document)
            .map_err(|cause| cause.to_string())?
            .create_tangent_circle(
                tool.sketch,
                &SketchTangentCircleCreation {
                    lines,
                    picks,
                    construction: tool.formats.construction,
                },
            )
            .map_err(|cause| cause.to_string())?;
        for constraint in report.constraints {
            self.sketch_memory
                .recent_constraints
                .push((tool.sketch, constraint));
        }
        let generation = self
            .files
            .workspace()
            .session(tool.document)
            .map_err(|cause| cause.to_string())?
            .generation();
        tool.restart(generation);
        Ok(())
    }
}
