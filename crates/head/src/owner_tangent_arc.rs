// SPDX-License-Identifier: GPL-2.0-only
//! Interactive Tangent Arc placement: picks an existing line or arc endpoint and commits a joined arc.
use super::*;
use crate::{
    HeadWindow,
    placement_input::{SketchPlacementState, TangentArcSource},
};
use oblikovati_model::{
    history::{
        SketchCurveTangentArcCreation, curve_endpoint_tangent, tangent_circle_from_direction,
    },
    sketch::SketchEntityId,
};

const ACQUIRE_ENDPOINT_PIXELS: f64 = 12.;

impl<
    O: TransactionObserver,
    W: WorkspaceObserver,
    F: DocumentFiles,
    G: GuidSource,
    R: DocumentObserverFactory<Observer = O> + HeadInvalidation,
    S: DispatchWakeup,
> DesktopOwner<O, W, F, G, R, S>
{
    pub(super) fn tangent_arc_cursor(
        &mut self,
        tool: &mut SketchPlacementState,
        window: &dyn HeadWindow,
        pixel: [i32; 2],
        place: bool,
    ) -> bool {
        tool.cursor_pixel = Some(pixel);
        let outcome = if tool.tangent_awaits_start() {
            self.tangent_arc_pick_start(tool, window, pixel, place)
        } else {
            self.tangent_arc_pick_end(tool, window, pixel, place)
        };
        match outcome {
            Ok(()) => {
                self.placement_notice(tool.field_prompt());
                false
            }
            Err(cause) => {
                tool.abandon_press();
                self.command_notice = Some(DesktopCommandNotice::PlacementFailed { cause });
                false
            }
        }
    }

    fn tangent_arc_pick_start(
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
        if let Some(source) = self.curve_endpoint_under_pointer(tool, window, pixel)? {
            tool.begin_tangent_arc(source)?;
        }
        Ok(())
    }

    fn tangent_arc_pick_end(
        &mut self,
        tool: &mut SketchPlacementState,
        window: &dyn HeadWindow,
        pixel: [i32; 2],
        place: bool,
    ) -> Result<(), String> {
        let Some(source) = tool.tangent_source() else {
            return Ok(());
        };
        let snapped = self.tangent_end_vertex_under_pointer(tool, window, pixel, source)?;
        let point = snapped
            .map(|(position, _)| position)
            .or(window.sketch_point(pixel, tool.plane)?);
        tool.set_cursor_point(point);
        let Some(end) = point else {
            tool.clear_tangent_preview();
            return Ok(());
        };
        let end_vertex = snapped.map(|(_, id)| id);
        if end_vertex == Some(source.vertex) || end == source.position {
            if place {
                tool.mark_repeated_click();
            } else {
                tool.clear_tangent_preview();
            }
            return Ok(());
        }
        tool.clear_repeated_click();
        let Ok(circle) = tangent_circle_from_direction(source.position, source.along, end) else {
            tool.clear_tangent_preview();
            return Ok(());
        };
        tool.set_tangent_preview(source.position, end, circle);
        if !place {
            return Ok(());
        }
        let report = self
            .files
            .commands(tool.document)
            .map_err(|cause| cause.to_string())?
            .create_curve_tangent_arc(
                tool.sketch,
                &SketchCurveTangentArcCreation {
                    curve: source.curve,
                    vertex: source.vertex,
                    end,
                    end_vertex,
                },
            )
            .map_err(|cause| cause.to_string())?;
        self.sketch_memory
            .recent_constraints
            .push((tool.sketch, report.constraint));
        let generation = self
            .files
            .workspace()
            .session(tool.document)
            .map_err(|cause| cause.to_string())?
            .generation();
        tool.restart(generation);
        Ok(())
    }

    fn tangent_end_vertex_under_pointer(
        &self,
        tool: &SketchPlacementState,
        window: &dyn HeadWindow,
        pixel: [i32; 2],
        source: TangentArcSource,
    ) -> Result<Option<([f64; 2], SketchEntityId)>, String> {
        let session = self
            .files
            .workspace()
            .session(tool.document)
            .map_err(|cause| cause.to_string())?;
        let geometry = session
            .snapshot()
            .sketches
            .get(tool.sketch)
            .map_err(|cause| cause.to_string())?
            .geometry();
        let excluded = other_curve_endpoint(geometry, source.curve, source.vertex);
        let mut nearest = None;
        let mut reach = ACQUIRE_ENDPOINT_PIXELS;
        for point in geometry.points() {
            if Some(point.id) == excluded {
                continue;
            }
            let Ok(at) = window.sketch_pixel(tool.plane, point.position) else {
                continue;
            };
            let distance = super::sketch_picking::screen_distance(at, pixel);
            if distance <= reach {
                reach = distance;
                nearest = Some((point.position, point.id));
            }
        }
        Ok(nearest)
    }

    fn curve_endpoint_under_pointer(
        &self,
        tool: &SketchPlacementState,
        window: &dyn HeadWindow,
        pixel: [i32; 2],
    ) -> Result<Option<TangentArcSource>, String> {
        let session = self
            .files
            .workspace()
            .session(tool.document)
            .map_err(|cause| cause.to_string())?;
        let geometry = session
            .snapshot()
            .sketches
            .get(tool.sketch)
            .map_err(|cause| cause.to_string())?
            .geometry();
        let mut best: Option<(f64, TangentArcSource)> = None;
        let mut consider = |curve: SketchEntityId, vertex: SketchEntityId| {
            let Ok(point) = geometry.point(vertex) else {
                return;
            };
            let Ok(at) = window.sketch_pixel(tool.plane, point.position) else {
                return;
            };
            let distance = super::sketch_picking::screen_distance(at, pixel);
            let limit = best.map_or(ACQUIRE_ENDPOINT_PIXELS, |(d, _)| d);
            if distance > limit {
                return;
            }
            let Ok(along) = curve_endpoint_tangent(geometry, curve, vertex) else {
                return;
            };
            best = Some((
                distance,
                TangentArcSource {
                    curve,
                    vertex,
                    position: point.position,
                    along,
                },
            ));
        };
        for line in geometry.lines() {
            for endpoint in line.endpoints {
                consider(line.id, endpoint);
            }
        }
        for arc in geometry.arcs() {
            consider(arc.id, arc.start);
            consider(arc.id, arc.end);
        }
        Ok(best.map(|(_, source)| source))
    }
}

fn other_curve_endpoint(
    geometry: &oblikovati_model::sketch::Sketch2D,
    curve: SketchEntityId,
    vertex: SketchEntityId,
) -> Option<SketchEntityId> {
    if let Ok(line) = geometry.line(curve) {
        let [a, b] = line.endpoints;
        return Some(if a == vertex { b } else { a });
    }
    if let Ok(arc) = geometry.arc(curve) {
        return Some(if arc.start == vertex {
            arc.end
        } else {
            arc.start
        });
    }
    None
}
