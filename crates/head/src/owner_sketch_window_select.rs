// SPDX-License-Identifier: GPL-2.0-only
//! Active 2D sketch Ctrl+A select-all and window-box selection.
use super::super::*;
use crate::{HeadSketchEdit, HeadWindow};
use oblikovati_model::sketch::{Sketch2D, SketchEntityId};
use oblikovati_session::selection::{SelectionClickMode, SketchPickTarget};
use oblikovati_viewport::{ViewportButton, ViewportEvent, ViewportInput, ViewportPhysicalKey};

const DRAG_THRESHOLD_PX: i32 = 4;

/// Active left-button drag state for 2D sketch window selection.
#[derive(Clone, Copy, Debug)]
pub(in crate::owner) struct SketchWindowSelectState {
    pub edit: HeadSketchEdit,
    pub start_pixel: [i32; 2],
    pub current_pixel: [i32; 2],
    pub dragging: bool,
    pub mode: SelectionClickMode,
}

impl SketchWindowSelectState {
    pub(in crate::owner) fn new(
        edit: HeadSketchEdit,
        start_pixel: [i32; 2],
        mode: SelectionClickMode,
    ) -> Self {
        Self {
            edit,
            start_pixel,
            current_pixel: start_pixel,
            dragging: false,
            mode,
        }
    }

    fn moved_past_threshold(&self, pixel: [i32; 2]) -> bool {
        (pixel[0] - self.start_pixel[0])
            .abs()
            .max((pixel[1] - self.start_pixel[1]).abs())
            >= DRAG_THRESHOLD_PX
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
    pub(in crate::owner) fn begin_sketch_window_select(
        &mut self,
        edit: HeadSketchEdit,
        position: [i32; 2],
        mode: SelectionClickMode,
    ) {
        self.sketch_memory.window_select = Some(SketchWindowSelectState::new(edit, position, mode));
    }

    pub(super) fn sketch_select_all_key(&mut self, event: ViewportEvent) -> Result<bool, String> {
        let ViewportEvent::Input(ViewportInput::PhysicalKey {
            key: ViewportPhysicalKey::A,
            pressed: true,
            modifiers,
            ..
        }) = event
        else {
            return Ok(false);
        };
        if !modifiers.control || modifiers.shift || modifiers.alt || modifiers.super_key {
            return Ok(false);
        }
        let Some(edit) = self.active_sketch_edit() else {
            return Ok(false);
        };
        let entities = {
            let session = self
                .files
                .workspace()
                .session(edit.document)
                .map_err(|cause| cause.to_string())?;
            let snapshot = session.snapshot();
            let sketch = snapshot
                .sketches
                .get(edit.sketch)
                .map_err(|cause| cause.to_string())?;
            all_selectable_entities(sketch.geometry())
        };
        self.apply_sketch_entity_set(edit, &entities, SelectionClickMode::Replace)?;
        Ok(true)
    }

    pub(super) fn process_sketch_window_select(
        &mut self,
        event: ViewportEvent,
        window: &dyn HeadWindow,
    ) -> Result<bool, String> {
        match event {
            ViewportEvent::Input(ViewportInput::Motion { position, .. }) => {
                let active = self.active_sketch_edit();
                if let Some(drag) = self.sketch_memory.window_select.as_mut() {
                    if active != Some(drag.edit) || window.navigation_active() {
                        self.sketch_memory.window_select = None;
                        return Ok(false);
                    }
                    drag.current_pixel = position;
                    if drag.moved_past_threshold(position) {
                        drag.dragging = true;
                        return Ok(true);
                    }
                }
                Ok(false)
            }
            ViewportEvent::Input(ViewportInput::Button {
                button: ViewportButton::Left,
                pressed: false,
                position,
                ..
            }) => {
                let Some(mut drag) = self.sketch_memory.window_select.take() else {
                    return Ok(false);
                };
                drag.current_pixel = position;
                let was_drag = drag.dragging || drag.moved_past_threshold(position);
                if !was_drag
                    || self.active_sketch_edit() != Some(drag.edit)
                    || window.navigation_active()
                {
                    return Ok(false);
                }
                let rect = [
                    drag.start_pixel[0].min(position[0]),
                    drag.start_pixel[1].min(position[1]),
                    drag.start_pixel[0].max(position[0]),
                    drag.start_pixel[1].max(position[1]),
                ];
                let enclosed = self.entities_inside_window(drag.edit, rect, window)?;
                self.apply_sketch_entity_set(drag.edit, &enclosed, drag.mode)?;
                Ok(true)
            }
            _ => Ok(false),
        }
    }

    fn entities_inside_window(
        &self,
        edit: HeadSketchEdit,
        rect: [i32; 4],
        window: &dyn HeadWindow,
    ) -> Result<Vec<SketchEntityId>, String> {
        let session = self
            .files
            .workspace()
            .session(edit.document)
            .map_err(|cause| cause.to_string())?;
        let snapshot = session.snapshot();
        let sketch = snapshot
            .sketches
            .get(edit.sketch)
            .map_err(|cause| cause.to_string())?;
        if !sketch.visible() {
            return Ok(Vec::new());
        }
        let geometry = sketch.geometry();
        let mut enclosed = Vec::new();
        for entity in all_selectable_entities(geometry) {
            let samples = entity_sample_points(geometry, entity);
            if samples.is_empty() {
                continue;
            }
            let all_inside = samples.iter().all(|&pt| {
                window
                    .sketch_pixel(edit.plane, pt)
                    .ok()
                    .is_some_and(|px| point_in_rect(px, rect))
            });
            if all_inside {
                enclosed.push(entity);
            }
        }
        Ok(enclosed)
    }

    fn apply_sketch_entity_set(
        &mut self,
        edit: HeadSketchEdit,
        entities: &[SketchEntityId],
        mode: SelectionClickMode,
    ) -> Result<(), String> {
        let existing: Vec<SketchEntityId> = if mode == SelectionClickMode::Toggle {
            self.files
                .workspace()
                .session(edit.document)
                .map_err(|cause| cause.to_string())?
                .selected_sketch_picks(edit.sketch)
                .into_iter()
                .filter_map(|pick| match pick.target() {
                    SketchPickTarget::Entity(id) => Some(id),
                    _ => None,
                })
                .collect()
        } else {
            self.store_sketch_target(edit, None, SelectionClickMode::Replace)?;
            Vec::new()
        };
        for &entity in entities {
            if mode == SelectionClickMode::Toggle && existing.contains(&entity) {
                continue;
            }
            self.store_sketch_target(
                edit,
                Some(SketchPickTarget::Entity(entity)),
                SelectionClickMode::Toggle,
            )?;
        }
        self.publish_selection_count(edit)?;
        Ok(())
    }
}

fn point_in_rect(px: [i32; 2], rect: [i32; 4]) -> bool {
    px[0] >= rect[0] && px[0] <= rect[2] && px[1] >= rect[1] && px[1] <= rect[3]
}

fn all_selectable_entities(geometry: &Sketch2D) -> Vec<SketchEntityId> {
    let mut ids = Vec::new();
    ids.extend(geometry.lines().iter().map(|line| line.id));
    ids.extend(geometry.arcs().iter().map(|arc| arc.id));
    ids.extend(geometry.circles().iter().map(|circle| circle.id));
    ids.extend(geometry.ellipses().iter().map(|ellipse| ellipse.id()));
    ids.extend(geometry.splines().iter().map(|spline| spline.id()));
    ids.extend(geometry.equation_curves().iter().map(|curve| curve.id));
    ids
}

fn entity_sample_points(geometry: &Sketch2D, entity: SketchEntityId) -> Vec<[f64; 2]> {
    if let Some(line) = geometry.lines().iter().find(|line| line.id == entity) {
        let Ok(a) = geometry.point(line.endpoints[0]) else {
            return Vec::new();
        };
        let Ok(b) = geometry.point(line.endpoints[1]) else {
            return Vec::new();
        };
        return vec![a.position, b.position];
    }
    if let Some(circle) = geometry.circles().iter().find(|circle| circle.id == entity) {
        let Ok(center) = geometry.point(circle.center) else {
            return Vec::new();
        };
        let [cx, cy] = center.position;
        let r = circle.radius;
        return (0..8)
            .map(|i| {
                let angle = f64::from(i) * std::f64::consts::FRAC_PI_4;
                [cx + r * angle.cos(), cy + r * angle.sin()]
            })
            .collect();
    }
    if let Some(arc) = geometry.arcs().iter().find(|arc| arc.id == entity) {
        let (Ok(center), Ok(start), Ok(end)) = (
            geometry.point(arc.center),
            geometry.point(arc.start),
            geometry.point(arc.end),
        ) else {
            return Vec::new();
        };
        let [cx, cy] = center.position;
        let r = (start.position[0] - cx).hypot(start.position[1] - cy);
        let a0 = (start.position[1] - cy).atan2(start.position[0] - cx);
        let a1 = (end.position[1] - cy).atan2(end.position[0] - cx);
        let mut sweep = a1 - a0;
        if sweep <= 0.0 {
            sweep += std::f64::consts::TAU;
        }
        let steps = 8;
        return (0..=steps)
            .map(|i| {
                let angle = a0 + sweep * (f64::from(i) / f64::from(steps));
                [cx + r * angle.cos(), cy + r * angle.sin()]
            })
            .collect();
    }
    if let Some(ellipse) = geometry.ellipses().iter().find(|e| e.id() == entity) {
        let Ok(center) = geometry.point(ellipse.center()) else {
            return Vec::new();
        };
        let [cx, cy] = center.position;
        let [cos_r, sin_r] = ellipse.major_axis();
        let [major_radius, minor_radius] = ellipse.radii();
        return (0..8)
            .map(|i| {
                let t = f64::from(i) * std::f64::consts::FRAC_PI_4;
                let lx = major_radius * t.cos();
                let ly = minor_radius * t.sin();
                [cx + lx * cos_r - ly * sin_r, cy + lx * sin_r + ly * cos_r]
            })
            .collect();
    }
    if let Some(spline) = geometry.splines().iter().find(|s| s.id() == entity) {
        return spline
            .points()
            .iter()
            .filter_map(|&pid| geometry.point(pid).ok().map(|p| p.position))
            .collect();
    }
    if let Some(curve) = geometry.equation_curves().iter().find(|c| c.id == entity) {
        return curve.samples.clone();
    }
    Vec::new()
}
