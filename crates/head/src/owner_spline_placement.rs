// SPDX-License-Identifier: GPL-2.0-only
//! Interactive placement for 2D Spline Interpolation (clicks, double-click, endpoint drag, Enter, green check).
use super::super::*;
use crate::{HeadWindow, placement_input::SketchPlacementState};
use oblikovati_api::types::SPLINE_FIT_SMOOTH;
use oblikovati_model::sketch::{SketchPointInput, SketchPrimitiveCreation, SketchSplineKind};
use oblikovati_viewport::{
    ViewportButton, ViewportEvent, ViewportInput, ViewportKey, ViewportPhysicalKey,
    ViewportSketchPreview,
};

const DOUBLE_CLICK_REACH: i32 = 4;
const DRAG_MIN_PIXELS: f64 = 6.0;

pub(in crate::owner) fn is_spline_tool(tool: crate::SketchPlacementTool) -> bool {
    matches!(
        tool,
        crate::SketchPlacementTool::SplineInterpolation
            | crate::SketchPlacementTool::SplineControlVertex
    )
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
    pub(in crate::owner) fn process_spline_placement_event(
        &mut self,
        tool: &mut SketchPlacementState,
        event: ViewportEvent,
        window: &dyn HeadWindow,
    ) -> bool {
        if tool.spline.error_message.is_some() {
            if is_escape(event) {
                self.dismiss_spline_placement_error(tool);
                return false;
            }
            return false;
        }
        match event {
            ViewportEvent::Input(ViewportInput::Key {
                key: ViewportKey::Cancel,
                pressed: true,
            })
            | ViewportEvent::Input(ViewportInput::PhysicalKey {
                key: ViewportPhysicalKey::Escape,
                pressed: true,
                ..
            }) => {
                self.command_notice = Some(DesktopCommandNotice::Ready);
                return true;
            }
            ViewportEvent::Input(ViewportInput::PhysicalKey {
                key: ViewportPhysicalKey::Enter,
                pressed: true,
                ..
            }) => {
                self.spline_enter(tool);
                return false;
            }
            ViewportEvent::Input(ViewportInput::Motion { position, .. }) => {
                tool.cursor_pixel = Some(position);
                if let Ok(Some(point)) = window.sketch_point(position, tool.plane) {
                    tool.set_cursor_point(Some(point));
                }
                self.refresh_spline_preview(tool);
                return false;
            }
            ViewportEvent::Input(ViewportInput::Button {
                button: ViewportButton::Left,
                pressed: true,
                position,
                modifiers,
            }) if !modifiers.alt && !modifiers.super_key => {
                tool.cursor_pixel = Some(position);
                let vertex = self
                    .vertex_under_pointer(tool, window, position)
                    .ok()
                    .flatten()
                    .filter(|(_, id)| self.is_curve_endpoint(tool.document, tool.sketch, *id))
                    .map(|(pos, id)| (id, pos));
                tool.spline.drag_press = Some((position, vertex));
                return false;
            }
            ViewportEvent::Input(ViewportInput::Button {
                button: ViewportButton::Left,
                pressed: false,
                position,
                ..
            }) => {
                let Some((press_px, press_vertex)) = tool.spline.drag_press.take() else {
                    return false;
                };
                self.spline_release(tool, window, press_px, press_vertex, position);
                return false;
            }
            _ => {}
        }
        false
    }

    fn spline_release(
        &mut self,
        tool: &mut SketchPlacementState,
        window: &dyn HeadWindow,
        press_px: [i32; 2],
        press_vertex: Option<(oblikovati_model::sketch::SketchEntityId, [f64; 2])>,
        release_px: [i32; 2],
    ) {
        let drag_dist =
            ((release_px[0] - press_px[0]) as f64).hypot((release_px[1] - press_px[1]) as f64);
        // Endpoint drag: press near an existing endpoint and release away from it.
        if tool.spline.positions.is_empty()
            && drag_dist >= DRAG_MIN_PIXELS
            && let Some((vertex_id, vertex_pos)) = press_vertex
        {
            tool.spline
                .push_point(SketchPointInput::Owned(vertex_id), vertex_pos);
            tool.spline.last_click_pixel = None;
            self.refresh_spline_preview(tool);
            self.placement_notice(tool.tool.prompt(tool.spline.positions.len()));
            return;
        }
        // Double-click at the same pixel as the previous click commits the spline.
        if let Some(prev_px) = tool.spline.last_click_pixel
            && (release_px[0] - prev_px[0]).abs() <= DOUBLE_CLICK_REACH
            && (release_px[1] - prev_px[1]).abs() <= DOUBLE_CLICK_REACH
            && tool.spline.can_accept()
        {
            self.commit_spline_and_restart(tool);
            return;
        }
        let Ok(Some(world_pt)) = window.sketch_point(release_px, tool.plane) else {
            return;
        };
        // Snap to existing vertex unless closing back onto our own first point (which stays open).
        let (input, pos) = if let Some((id, vpos)) = press_vertex {
            let matches_first = tool
                .spline
                .positions
                .first()
                .is_some_and(|first| (first[0] - vpos[0]).hypot(first[1] - vpos[1]) <= 1e-6);
            if matches_first {
                (SketchPointInput::New(vpos), vpos)
            } else {
                (SketchPointInput::Owned(id), vpos)
            }
        } else {
            (SketchPointInput::New(world_pt), world_pt)
        };
        // Avoid adding a duplicate consecutive point at the exact same location.
        if let Some(last) = tool.spline.positions.last()
            && (last[0] - pos[0]).hypot(last[1] - pos[1]) <= 1e-9
        {
            if tool.spline.can_accept() {
                self.commit_spline_and_restart(tool);
            }
            return;
        }
        tool.spline.push_point(input, pos);
        tool.spline.last_click_pixel = Some(release_px);
        tool.set_cursor_point(Some(pos));
        self.refresh_spline_preview(tool);
        self.placement_notice(tool.tool.prompt(tool.spline.positions.len()));
    }

    fn is_curve_endpoint(
        &self,
        document: u64,
        sketch: oblikovati_model::document_sketch::DocumentSketchId,
        point_id: oblikovati_model::sketch::SketchEntityId,
    ) -> bool {
        let Ok(session) = self.files.workspace().session(document) else {
            return false;
        };
        let Ok(placed) = session.snapshot().sketches.get(sketch) else {
            return false;
        };
        let g = placed.geometry();
        g.lines().iter().any(|l| l.endpoints.contains(&point_id))
            || g.arcs()
                .iter()
                .any(|a| a.start == point_id || a.end == point_id)
            || g.splines().iter().any(|s| s.points().contains(&point_id))
    }

    fn spline_enter(&mut self, tool: &mut SketchPlacementState) {
        if !tool.spline.can_accept() {
            tool.spline.error_message =
                Some("At least two points must be defined to create a spline.".to_owned());
            return;
        }
        self.commit_spline_and_restart(tool);
    }

    pub(in crate::owner) fn accept_spline_placement_from_gui(&mut self) -> Result<bool, String> {
        let Some(crate::sketch_tool::SketchToolState::Placement(mut tool)) =
            self.sketch_tool.take()
        else {
            return Ok(false);
        };
        if !matches!(
            tool.tool,
            crate::SketchPlacementTool::SplineInterpolation
                | crate::SketchPlacementTool::SplineControlVertex
        ) || !tool.spline.can_accept()
        {
            self.sketch_tool = Some(crate::sketch_tool::SketchToolState::Placement(tool));
            return Ok(false);
        }
        let result = self.commit_spline_points(&tool);
        match result {
            Ok(()) => {
                self.command_notice = Some(DesktopCommandNotice::Ready);
                Ok(true)
            }
            Err(cause) => {
                tool.spline.error_message = Some(cause);
                self.sketch_tool = Some(crate::sketch_tool::SketchToolState::Placement(tool));
                Ok(true)
            }
        }
    }

    pub(in crate::owner) fn dismiss_spline_error_from_gui(&mut self) -> Result<bool, String> {
        let Some(crate::sketch_tool::SketchToolState::Placement(tool)) = self.sketch_tool.as_mut()
        else {
            return Ok(false);
        };
        tool.spline.clear();
        tool.resolved_preview = None;
        let prompt = tool.tool.prompt(0);
        self.placement_notice(prompt);
        Ok(true)
    }

    fn dismiss_spline_placement_error(&mut self, tool: &mut SketchPlacementState) {
        tool.spline.clear();
        tool.resolved_preview = None;
        self.placement_notice(tool.tool.prompt(0));
    }

    fn commit_spline_and_restart(&mut self, tool: &mut SketchPlacementState) {
        match self.commit_spline_points(tool) {
            Ok(()) => {
                if let Ok(session) = self.files.workspace().session(tool.document) {
                    tool.generation = session.generation();
                }
                tool.spline.clear();
                tool.resolved_preview = None;
                self.placement_notice(tool.tool.prompt(0));
            }
            Err(cause) => {
                self.command_notice = Some(DesktopCommandNotice::PlacementFailed { cause });
            }
        }
    }

    fn commit_spline_points(&mut self, tool: &SketchPlacementState) -> Result<(), String> {
        let kind = if tool.tool == crate::SketchPlacementTool::SplineControlVertex {
            SketchSplineKind::Control
        } else {
            SketchSplineKind::Fit {
                method: SPLINE_FIT_SMOOTH,
            }
        };
        let creation = SketchPrimitiveCreation::Spline {
            points: tool.spline.points.clone(),
            kind,
            closed: false,
            construction: tool.formats.construction,
        };
        self.files
            .commands(tool.document)
            .map_err(|cause| cause.to_string())?
            .create_sketch_primitive(tool.sketch, &creation)
            .map_err(|cause| cause.to_string())?;
        Ok(())
    }

    fn refresh_spline_preview(&self, tool: &mut SketchPlacementState) {
        let mut pts = tool.spline.positions.clone();
        if let Some(cursor) = tool.pointer_position()
            && pts
                .last()
                .is_none_or(|last| (last[0] - cursor[0]).hypot(last[1] - cursor[1]) > 1e-6)
        {
            pts.push(cursor);
        }
        if pts.len() < 2 {
            tool.resolved_preview = None;
            return;
        }
        let kind = if tool.tool == crate::SketchPlacementTool::SplineControlVertex {
            SketchSplineKind::Control
        } else {
            SketchSplineKind::Fit {
                method: SPLINE_FIT_SMOOTH,
            }
        };
        tool.resolved_preview =
            build_open_spline_preview(tool.plane, &pts, kind, tool.formats.construction);
    }

    pub(in crate::owner) fn gui_spline_placement_overlay(
        &self,
    ) -> Option<oblikovati_gui::GuiSplinePlacementOverlay> {
        let tool = self.placement_state()?;
        if !matches!(
            tool.tool,
            crate::SketchPlacementTool::SplineInterpolation
                | crate::SketchPlacementTool::SplineControlVertex
        ) {
            return None;
        }
        Some(oblikovati_gui::GuiSplinePlacementOverlay {
            can_accept: tool.spline.can_accept() && tool.spline.error_message.is_none(),
            anchor_pixel: tool.spline.last_click_pixel.or(tool.cursor_pixel),
            error_message: tool.spline.error_message.clone(),
        })
    }
}

fn build_open_spline_preview(
    plane: oblikovati_model::sketch::SketchPlane,
    points: &[[f64; 2]],
    kind: SketchSplineKind,
    construction: bool,
) -> Option<ViewportSketchPreview> {
    use oblikovati_model::sketch::{Sketch2D, SketchEntityId, SketchSpline2D};
    let mut temp = Sketch2D::default();
    let mut ids = Vec::with_capacity(points.len());
    for (idx, &pos) in points.iter().enumerate() {
        let id = SketchEntityId((idx + 1) as u64);
        temp.add_point(id, pos).ok()?;
        ids.push(id);
    }
    let mut next_id = (points.len() + 1) as u64;
    let spline_id = SketchEntityId(next_id);
    next_id += 1;
    let spline = SketchSpline2D::new(spline_id, ids.clone(), false, kind).ok()?;
    temp.add_spline(spline).ok()?;
    let _ = temp.set_curve_construction(&[spline_id], construction);
    let mut members = vec![spline_id];
    if kind == SketchSplineKind::Control {
        for pair in ids.windows(2) {
            let seg_id = SketchEntityId(next_id);
            next_id += 1;
            if temp.add_line(seg_id, [pair[0], pair[1]]).is_ok() {
                let _ = temp.set_curve_construction(&[seg_id], true);
                members.push(seg_id);
            }
        }
        members.extend(ids);
    }
    Some(ViewportSketchPreview::Resolved {
        plane,
        geometry: Box::new(temp),
        members,
    })
}

fn is_escape(event: ViewportEvent) -> bool {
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
