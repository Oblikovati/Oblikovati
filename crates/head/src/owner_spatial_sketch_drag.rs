// SPDX-License-Identifier: GPL-2.0-only
//! Direct free-point pointer dragging in active 3D sketches with native resize guards.
use crate::HeadWindow;
use oblikovati_model::{
    document_sketch::DocumentSketchId,
    sketch::SketchEntityId,
    spatial_sketch::{SpatialSketch, SpatialSketchPoint},
};
use oblikovati_viewport::{
    ViewportButton, ViewportEvent, ViewportInput, ViewportKey, ViewportModifiers,
    ViewportPhysicalKey, ViewportSpatialPreview,
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct SpatialDragTarget {
    document: u64,
    sketch: DocumentSketchId,
    generation: u64,
}

pub(in crate::owner) struct SpatialPointDrag {
    target: SpatialDragTarget,
    scope: [u64; 3],
    point: SpatialSketchPoint,
    normal: [f64; 3],
    grab: [f64; 3],
    neighbors: Vec<[f64; 3]>,
}

impl SpatialPointDrag {
    fn still_current(&self, target: Option<SpatialDragTarget>, window: &dyn HeadWindow) -> bool {
        target == Some(self.target)
            && !window.navigation_active()
            && window.spatial_pointer_scope(self.target.document, self.target.generation)
                == Some(self.scope)
    }

    fn position(&self, pixel: [i32; 2], window: &dyn HeadWindow) -> Result<[f64; 3], String> {
        let hit = intersect(window.view_line(pixel)?, self.point.position, self.normal)?;
        let offset = difference(hit, self.grab);
        let position = std::array::from_fn(|axis| self.point.position[axis] + offset[axis]);
        if position.iter().any(|value| !(*value as f32).is_finite()) {
            return Err(format!(
                "3D drag position {position:?}: expected finite render coordinates"
            ));
        }
        Ok(position)
    }

    fn preview(&self, position: [f64; 3]) -> ViewportSpatialPreview {
        ViewportSpatialPreview {
            points: vec![position],
            segments: self
                .neighbors
                .iter()
                .map(|&neighbor| [neighbor, position])
                .collect(),
        }
    }
}

impl_desktop_owner! {
    pub(in crate::owner) fn spatial_direct_drag_eligible(&self) -> bool {
        self.current_spatial_target().is_some()
    }

    pub(in crate::owner) fn process_spatial_pointer(
        &mut self,
        event: Option<ViewportEvent>,
        window: &mut dyn HeadWindow,
    ) -> Result<(bool, bool), String> {
        let target = self.current_spatial_target().map(|(target, _)| target);
        let mut changed = false;
        if let Some(drag) = self.take_spatial_drag() {
            if drag.still_current(target, window) {
                let step = event.map_or(PointerStep::Other, pointer_step);
                let (visual, consumed) = self.update_spatial_drag(drag, step, window)?;
                return Ok((visual, consumed));
            }
            changed = window.set_spatial_drag_preview(None)?;
        }
        if target.is_none() {
            return Ok((window.set_spatial_drag_preview(None)? || changed, false));
        }
        let Some(PointerStep::Press(pixel)) = event.map(pointer_step) else {
            return Ok((changed, false));
        };
        if window.navigation_active() {
            return Ok((changed, false));
        }
        match self.begin_spatial_drag(pixel, window) {
            Ok(Some(drag)) => {
                self.retain_spatial_drag(drag);
                Ok((changed, true))
            }
            Ok(None) => Ok((changed, false)),
            Err(cause) => Ok((self.report_spatial_drag_error(cause), true)),
        }
    }

    pub(in crate::owner) fn drop_spatial_pointer(
        &mut self,
        window: &mut dyn HeadWindow,
    ) -> Result<bool, String> {
        self.take_spatial_drag();
        window.set_spatial_drag_preview(None)
    }

    fn current_spatial_target(&self) -> Option<(SpatialDragTarget, &SpatialSketch)> {
        let sp = &self.create_features.spatial_sketch;
        if sp.helix_dialog_open || sp.line.tool_active() {
            return None;
        }
        let document = self.files.workspace().active_document()?;
        let sketch_id = self.active_spatial_sketch_for(document)?;
        let session = self.files.workspace().session(document).ok()?;
        let generation = session.generation();
        let sketch = session.snapshot().sketches.spatial(sketch_id)?;
        Some((
            SpatialDragTarget {
                document,
                sketch: sketch_id,
                generation,
            },
            sketch,
        ))
    }

    fn take_spatial_drag(&mut self) -> Option<SpatialPointDrag> {
        self.create_features.spatial_sketch.drag.take()
    }

    fn retain_spatial_drag(&mut self, drag: SpatialPointDrag) {
        self.create_features.spatial_sketch.drag = Some(drag);
    }

    fn begin_spatial_drag(
        &self,
        pixel: [i32; 2],
        window: &dyn HeadWindow,
    ) -> Result<Option<SpatialPointDrag>, String> {
        let Some((target, sketch)) = self.current_spatial_target() else {
            return Ok(None);
        };
        let Some(scope) = window.spatial_pointer_scope(target.document, target.generation) else {
            return Ok(None);
        };
        let pickable: Vec<SpatialSketchPoint> = sketch
            .points()
            .iter()
            .copied()
            .filter(|pt| !sketch.is_hidden_spline_interior_vertex(pt.id))
            .collect();
        let Some(point) =
            window.spatial_point_at(target.document, target.generation, &pickable, pixel)?
        else {
            return Ok(None);
        };
        if point_is_fixed(sketch, point.id) {
            return Ok(None);
        }
        let camera = window.view_camera()?;
        let normal = unit(difference(camera.target, camera.eye))?;
        let grab = intersect(window.view_line(pixel)?, point.position, normal)?;
        let neighbors = incident_neighbors(sketch, point.id);
        Ok(Some(SpatialPointDrag {
            target,
            scope,
            point,
            normal,
            grab,
            neighbors,
        }))
    }

    fn update_spatial_drag(
        &mut self,
        drag: SpatialPointDrag,
        step: PointerStep,
        window: &mut dyn HeadWindow,
    ) -> Result<(bool, bool), String> {
        match step {
            PointerStep::Motion(pixel) => self.preview_spatial_drag(drag, pixel, window),
            PointerStep::Release(pixel) => self.commit_spatial_drag(drag, pixel, window),
            PointerStep::Other => {
                self.retain_spatial_drag(drag);
                Ok((false, false))
            }
            PointerStep::Abort | PointerStep::Press(_) | PointerStep::Escape => {
                let changed = window.set_spatial_drag_preview(None)?;
                Ok((changed, step == PointerStep::Escape))
            }
        }
    }

    fn preview_spatial_drag(
        &mut self,
        drag: SpatialPointDrag,
        pixel: [i32; 2],
        window: &mut dyn HeadWindow,
    ) -> Result<(bool, bool), String> {
        let update = drag.position(pixel, window).and_then(|position| {
            let preview = (position != drag.point.position).then(|| drag.preview(position));
            let update = preview
                .as_ref()
                .map(|value| (drag.target.document, drag.target.generation, value));
            window.set_spatial_drag_preview(update)
        });
        match update {
            Ok(changed) => {
                self.retain_spatial_drag(drag);
                Ok((changed, true))
            }
            Err(cause) => {
                window.set_spatial_drag_preview(None)?;
                Ok((self.report_spatial_drag_error(cause), true))
            }
        }
    }

    fn commit_spatial_drag(
        &mut self,
        drag: SpatialPointDrag,
        pixel: [i32; 2],
        window: &mut dyn HeadWindow,
    ) -> Result<(bool, bool), String> {
        let cleared = window.set_spatial_drag_preview(None)?;
        if !self.spatial_release_scope_is_current(&drag, window)? {
            return Ok((true, true));
        }
        let position = drag.position(pixel, window);
        if !self.spatial_release_scope_is_current(&drag, window)? {
            return Ok((true, true));
        }
        let result = position.and_then(|position| self.commit_spatial_position(&drag, position));
        let changed = result.unwrap_or_else(|cause| self.report_spatial_drag_error(cause));
        Ok((cleared || changed, true))
    }

    fn spatial_release_scope_is_current(
        &self,
        drag: &SpatialPointDrag,
        window: &mut dyn HeadWindow,
    ) -> Result<bool, String> {
        // Clearing the overlay and converting the ray can each overlap a drawable resize.
        if window.synchronize_projection_extent()? {
            return Ok(false);
        }
        let target = self.current_spatial_target().map(|(target, _)| target);
        Ok(drag.still_current(target, window))
    }

    fn commit_spatial_position(
        &mut self,
        drag: &SpatialPointDrag,
        position: [f64; 3],
    ) -> Result<bool, String> {
        if position == drag.point.position {
            return Ok(false);
        }
        let current = self.current_spatial_target().map(|(target, _)| target);
        if current != Some(drag.target) {
            return Ok(false);
        }
        self.update_spatial_sketch(
            drag.target.document,
            drag.target.sketch,
            "Move 3D Point",
            |sketch, _| sketch.with_moved_point(drag.point.id, position),
        )?;
        Ok(true)
    }

    fn report_spatial_drag_error(&mut self, cause: String) -> bool {
        self.command_notice = Some(crate::DesktopCommandNotice::AuthoringFailed { cause });
        true
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum PointerStep {
    Press([i32; 2]),
    Motion([i32; 2]),
    Release([i32; 2]),
    Escape,
    Abort,
    Other,
}

fn pointer_step(event: ViewportEvent) -> PointerStep {
    let unmodified = ViewportModifiers::default();
    match event {
        ViewportEvent::Input(ViewportInput::Button {
            button: ViewportButton::Left,
            pressed,
            position,
            modifiers,
        }) if modifiers == unmodified => {
            if pressed {
                PointerStep::Press(position)
            } else {
                PointerStep::Release(position)
            }
        }
        ViewportEvent::Input(ViewportInput::Motion {
            position,
            modifiers,
        }) if modifiers == unmodified => PointerStep::Motion(position),
        ViewportEvent::Input(
            ViewportInput::Key {
                key: ViewportKey::Cancel,
                pressed: true,
            }
            | ViewportInput::PhysicalKey {
                key: ViewportPhysicalKey::Escape,
                pressed: true,
                ..
            },
        ) => PointerStep::Escape,
        ViewportEvent::Input(
            ViewportInput::Button { .. }
            | ViewportInput::Motion { .. }
            | ViewportInput::Wheel { .. }
            | ViewportInput::Key { pressed: true, .. }
            | ViewportInput::PhysicalKey { pressed: true, .. },
        )
        | ViewportEvent::Focus(false)
        | ViewportEvent::Mapped(false)
        | ViewportEvent::CloseRequested
        | ViewportEvent::Resized(_) => PointerStep::Abort,
        _ => PointerStep::Other,
    }
}

fn point_is_fixed(sketch: &SpatialSketch, id: SketchEntityId) -> bool {
    sketch.is_entity_fixed(id)
        || sketch
            .lines()
            .iter()
            .any(|line| line.endpoints.contains(&id) && sketch.is_entity_fixed(line.id))
        || sketch.arcs().iter().any(|arc| {
            [arc.center, arc.start, arc.end].contains(&id) && sketch.is_entity_fixed(arc.id)
        })
}

fn incident_neighbors(sketch: &SpatialSketch, id: SketchEntityId) -> Vec<[f64; 3]> {
    sketch
        .lines()
        .iter()
        .filter_map(|line| match line.endpoints {
            [first, second] if first == id => sketch.point(second),
            [first, second] if second == id => sketch.point(first),
            _ => None,
        })
        .map(|point| point.position)
        .collect()
}

fn intersect(
    [origin, direction]: [[f64; 3]; 2],
    through: [f64; 3],
    normal: [f64; 3],
) -> Result<[f64; 3], String> {
    let direction = unit(direction)?;
    let denominator = dot(direction, normal);
    if !denominator.is_finite() || denominator.abs() <= 1e-9 {
        return Err(format!(
            "3D drag direction {direction:?}: expected intersection with view plane {normal:?}"
        ));
    }
    let t = dot(difference(through, origin), normal) / denominator;
    let xyz = std::array::from_fn(|axis| origin[axis] + t * direction[axis]);
    if xyz.iter().any(|value| !value.is_finite()) {
        return Err(format!("3D drag intersection {xyz:?}: expected finite XYZ"));
    }
    Ok(xyz)
}

fn unit([x, y, z]: [f64; 3]) -> Result<[f64; 3], String> {
    let length = x.hypot(y).hypot(z);
    if !length.is_finite() || length == 0. {
        return Err(format!(
            "3D drag direction {:?}: expected a finite nonzero vector",
            [x, y, z]
        ));
    }
    Ok([x / length, y / length, z / length])
}

fn difference(left: [f64; 3], right: [f64; 3]) -> [f64; 3] {
    std::array::from_fn(|axis| left[axis] - right[axis])
}

fn dot(left: [f64; 3], right: [f64; 3]) -> f64 {
    left.into_iter().zip(right).map(|(l, r)| l * r).sum()
}
