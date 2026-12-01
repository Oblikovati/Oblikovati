// SPDX-License-Identifier: GPL-2.0-only
//! Viewport pick routing for the 2D Sketch Rectangular Pattern dialog.
use super::super::*;
use crate::HeadWindow;
use crate::owner::sketch_picking::SketchPickFilter;
use oblikovati_gui::{GuiSketchPatternPick, GuiSketchPatternPickMode, GuiSketchPatternPickPayload};
use oblikovati_model::history::SketchRectangularPatternRequest;
use oblikovati_model::sketch::{Sketch2D, SketchEntityId, detect_boundary_region};
use oblikovati_viewport::{ViewportButton, ViewportEvent, ViewportInput};

#[derive(Clone, Debug, Default)]
pub(in crate::owner) struct SketchPatternOwnerUi {
    pub pick_mode: Option<GuiSketchPatternPickMode>,
    pub pick: Option<GuiSketchPatternPick>,
    pub pick_seq: u64,
    pub preview_request: Option<SketchRectangularPatternRequest>,
}

impl SketchPatternOwnerUi {
    pub(in crate::owner) fn emit(&mut self, payload: GuiSketchPatternPickPayload) {
        self.pick_seq = self.pick_seq.saturating_add(1);
        self.pick = Some(GuiSketchPatternPick {
            sequence: self.pick_seq,
            payload,
        });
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
    pub(in crate::owner) fn set_sketch_pattern_pick_mode(
        &mut self,
        mode: Option<GuiSketchPatternPickMode>,
    ) -> Result<bool, String> {
        let changed = self.pattern_ui.pick_mode != mode;
        self.pattern_ui.pick_mode = mode;
        Ok(changed)
    }

    pub(in crate::owner) fn process_sketch_pattern_pick(
        &mut self,
        event: ViewportEvent,
        window: &dyn HeadWindow,
    ) -> bool {
        let Some(mode) = self.pattern_ui.pick_mode.clone() else {
            return false;
        };
        if window.navigation_active() {
            return false;
        }
        let ViewportEvent::Input(ViewportInput::Button {
            button,
            pressed: true,
            position,
            ..
        }) = event
        else {
            return false;
        };
        if button == ViewportButton::Right {
            if matches!(mode, GuiSketchPatternPickMode::Boundary) {
                self.pattern_ui
                    .emit(GuiSketchPatternPickPayload::BoundaryContextMenu([
                        position[0] as f32,
                        position[1] as f32,
                    ]));
                return true;
            }
            return false;
        }
        if button != ViewportButton::Left {
            return false;
        }
        let Ok((edit, _)) = self.capture_sketch_tool_context() else {
            return false;
        };
        let Ok(session) = self.files.workspace().session(edit.document) else {
            return false;
        };
        let Ok(placed) = session.snapshot().sketches.get(edit.sketch) else {
            return false;
        };
        let geometry = placed.geometry().clone();
        match mode {
            GuiSketchPatternPickMode::Geometry => {
                if let Ok(Some(hit)) =
                    self.resolve_sketch_hit(edit, position, window, SketchPickFilter::Curves)
                {
                    self.pattern_ui
                        .emit(GuiSketchPatternPickPayload::Geometry(hit.entity));
                    return true;
                }
                false
            }
            GuiSketchPatternPickMode::Direction1 => {
                self.pick_pattern_direction(&geometry, edit, position, window, true)
            }
            GuiSketchPatternPickMode::Direction2 => {
                self.pick_pattern_direction(&geometry, edit, position, window, false)
            }
            GuiSketchPatternPickMode::Boundary => {
                if let Ok(Some(hit)) =
                    self.resolve_sketch_hit(edit, position, window, SketchPickFilter::Curves)
                    && let Some(region) = detect_boundary_region(&geometry, hit.entity)
                {
                    self.pattern_ui
                        .emit(GuiSketchPatternPickPayload::Boundary(region));
                }
                true
            }
            GuiSketchPatternPickMode::OccurrenceBasePoint { seed } => {
                self.pick_pattern_base_point(&geometry, &seed, edit, position, window)
            }
            GuiSketchPatternPickMode::Suppress { seed, offsets } => {
                self.pick_pattern_suppress(&geometry, &seed, &offsets, edit, position, window)
            }
        }
    }

    fn pick_pattern_direction(
        &mut self,
        geometry: &Sketch2D,
        edit: crate::HeadSketchEdit,
        pixel: [i32; 2],
        window: &dyn HeadWindow,
        first: bool,
    ) -> bool {
        let Ok(Some(hit)) = self.resolve_sketch_hit(edit, pixel, window, SketchPickFilter::Curves)
        else {
            return false;
        };
        let Ok(line) = geometry.line(hit.entity) else {
            return false;
        };
        let (Ok(a), Ok(b)) = (
            geometry.point(line.endpoints[0]),
            geometry.point(line.endpoints[1]),
        ) else {
            return false;
        };
        let dx = b.position[0] - a.position[0];
        let dy = b.position[1] - a.position[1];
        let len = dx.hypot(dy);
        if !len.is_finite() || len <= 1e-12 {
            return false;
        }
        let direction = [dx / len, dy / len];
        let payload = if first {
            GuiSketchPatternPickPayload::Direction1 {
                entity: hit.entity,
                direction,
            }
        } else {
            GuiSketchPatternPickPayload::Direction2 {
                entity: hit.entity,
                direction,
            }
        };
        self.pattern_ui.emit(payload);
        true
    }

    fn pick_pattern_base_point(
        &mut self,
        geometry: &Sketch2D,
        seed: &[SketchEntityId],
        edit: crate::HeadSketchEdit,
        pixel: [i32; 2],
        window: &dyn HeadWindow,
    ) -> bool {
        let Ok(Some(click_pt)) = window.sketch_point(pixel, edit.plane) else {
            return true;
        };
        let mut seed_points = Vec::new();
        for &id in seed {
            if let Ok(circle) = geometry.circle(id)
                && let Ok(center) = geometry.point(circle.center)
            {
                seed_points.push((circle.center, center.position));
            } else if let Ok(line) = geometry.line(id) {
                for ep in line.endpoints {
                    if let Ok(pt) = geometry.point(ep) {
                        seed_points.push((ep, pt.position));
                    }
                }
            } else if let Ok(pt) = geometry.point(id) {
                seed_points.push((id, pt.position));
            }
        }
        let _ = click_pt;
        let mut best: Option<(f64, SketchEntityId, [f64; 2])> = None;
        for (pid, pos) in seed_points {
            let Ok(px) = window.sketch_pixel(edit.plane, pos) else {
                continue;
            };
            let dist_px = ((px[0] - pixel[0]) as f64).hypot((px[1] - pixel[1]) as f64);
            if dist_px <= 10.0 && best.as_ref().is_none_or(|(b, _, _)| dist_px < *b) {
                best = Some((dist_px, pid, pos));
            }
        }
        if let Some((_, entity, position)) = best {
            self.pattern_ui
                .emit(GuiSketchPatternPickPayload::OccurrenceBasePoint { entity, position });
        }
        true
    }

    fn pick_pattern_suppress(
        &mut self,
        geometry: &Sketch2D,
        seed: &[SketchEntityId],
        offsets: &[([u32; 2], [f64; 2])],
        edit: crate::HeadSketchEdit,
        pixel: [i32; 2],
        window: &dyn HeadWindow,
    ) -> bool {
        let Ok(Some(click_pt)) = window.sketch_point(pixel, edit.plane) else {
            return true;
        };
        let Some(seed_center) = seed_reference_center(geometry, seed) else {
            return true;
        };
        let mut best: Option<(f64, [u32; 2])> = None;
        for &(index, offset) in offsets {
            let center = [seed_center[0] + offset[0], seed_center[1] + offset[1]];
            let dist = (center[0] - click_pt[0]).hypot(center[1] - click_pt[1]);
            if best.as_ref().is_none_or(|(b, _)| dist < *b) {
                best = Some((dist, index));
            }
        }
        if let Some((_, index)) = best {
            self.pattern_ui
                .emit(GuiSketchPatternPickPayload::Suppress(index));
        }
        true
    }
}

fn seed_reference_center(geometry: &Sketch2D, seed: &[SketchEntityId]) -> Option<[f64; 2]> {
    for &id in seed {
        if let Ok(circle) = geometry.circle(id)
            && let Ok(center) = geometry.point(circle.center)
        {
            return Some(center.position);
        }
        if let Ok(line) = geometry.line(id)
            && let (Ok(a), Ok(b)) = (
                geometry.point(line.endpoints[0]),
                geometry.point(line.endpoints[1]),
            )
        {
            return Some([
                0.5 * (a.position[0] + b.position[0]),
                0.5 * (a.position[1] + b.position[1]),
            ]);
        }
    }
    None
}
