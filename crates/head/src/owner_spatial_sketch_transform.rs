// SPDX-License-Identifier: GPL-2.0-only
//! Interactive 3D Sketch `3D Transform` tool state, handle dragging, and viewport picking.
#[path = "owner_spatial_sketch_transform_gizmo.rs"]
mod gizmo;
pub(in crate::owner) use gizmo::append_transform_gizmo_overlay;

use super::super::parallel::reset_constraint_tools;
use super::super::pick::ray_distance_to_point;
use super::super::trim::pick_trim_line;
use super::super::*;
use gizmo::{hit_plane_xy_handle, hit_rotation_y_handle};
use oblikovati_gui::{
    GuiSpatialLastCommand, GuiSpatialTransformInlineInput, GuiSpatialTransformMode,
    GuiSpatialTransformPickMode, GuiSpatialTransformSpace, GuiSpatialTransformState,
};
use oblikovati_model::{
    document_sketch::DocumentSketchId, feature::work_axis::WorkAxisReference,
    sketch::SketchEntityId, spatial_sketch::SpatialTransformFrame,
};
use oblikovati_viewport::{ViewportButton, ViewportInput};

pub(in crate::owner) const TRANSFORM_SELECT_PROMPT: &str = "Select 3D sketch entities";
pub(in crate::owner) const TRANSFORM_LOCATE_PROMPT: &str =
    "Select point, line, arc, vertex, edge or face";
pub(in crate::owner) const TRANSFORM_ORIENT_PROMPT: &str =
    "Orient triad axis direction to vertex, point, edge, line, axis, or plane normal";
pub(in crate::owner) const TRANSFORM_DIM_REF_PROMPT: &str =
    "Select a dimension to reference the parameter";
pub(in crate::owner) const TRANSFORM_ROTATE_TOOLTIP: &str = "Drag to rotate";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in crate::owner) enum SpatialTransformDragHandle {
    RotationY,
    PlaneXY,
}

pub(in crate::owner) struct SpatialTransformToolState {
    pub active: bool,
    pub mode: GuiSpatialTransformMode,
    pub space: GuiSpatialTransformSpace,
    pub pick_mode: GuiSpatialTransformPickMode,
    pub selected_lines: Vec<(DocumentSketchId, SketchEntityId)>,
    pub selected_points: Vec<(DocumentSketchId, SketchEntityId)>,
    pub triad_origin: [f64; 3],
    pub triad_axes: [[f64; 3]; 3],
    pub drag_handle: Option<SpatialTransformDragHandle>,
    pub drag_consumed_click: bool,
    pub drag_tooltip: Option<String>,
    pub inline_input: GuiSpatialTransformInlineInput,
    pub inline_pixel: [i32; 2],
}

impl Default for SpatialTransformToolState {
    fn default() -> Self {
        Self {
            active: false,
            mode: GuiSpatialTransformMode::All,
            space: GuiSpatialTransformSpace::World,
            pick_mode: GuiSpatialTransformPickMode::None,
            selected_lines: Vec::new(),
            selected_points: Vec::new(),
            triad_origin: [0.0, 0.0, 0.0],
            triad_axes: SpatialTransformFrame::world([0.0, 0.0, 0.0]).axes,
            drag_handle: None,
            drag_consumed_click: false,
            drag_tooltip: None,
            inline_input: GuiSpatialTransformInlineInput::None,
            inline_pixel: [0, 0],
        }
    }
}

impl SpatialTransformToolState {
    pub(in crate::owner) fn reset_for_sketch(&mut self) {
        *self = Self::default();
    }

    pub(in crate::owner) fn has_selection(&self) -> bool {
        !self.selected_lines.is_empty() || !self.selected_points.is_empty()
    }

    pub(in crate::owner) fn gizmo_visible(&self) -> bool {
        self.active && self.has_selection()
    }

    pub(in crate::owner) fn is_selected_line(
        &self,
        sketch_id: DocumentSketchId,
        line_id: SketchEntityId,
    ) -> bool {
        self.active && self.selected_lines.contains(&(sketch_id, line_id))
    }

    pub(in crate::owner) fn status_prompt(&self) -> Option<&'static str> {
        if !self.active {
            return None;
        }
        Some(match self.pick_mode {
            GuiSpatialTransformPickMode::Locate => TRANSFORM_LOCATE_PROMPT,
            GuiSpatialTransformPickMode::Orient => TRANSFORM_ORIENT_PROMPT,
            GuiSpatialTransformPickMode::None => match self.inline_input {
                GuiSpatialTransformInlineInput::RotationY { .. }
                | GuiSpatialTransformInlineInput::PlaneXY { .. } => TRANSFORM_DIM_REF_PROMPT,
                _ => TRANSFORM_SELECT_PROMPT,
            },
        })
    }

    pub(in crate::owner) fn gui_state(&self) -> GuiSpatialTransformState {
        GuiSpatialTransformState {
            active: self.active,
            mode: self.mode,
            space: self.space,
            pick_mode: self.pick_mode,
            has_selection: self.has_selection(),
            gizmo_visible: self.gizmo_visible(),
            triad_origin: self.triad_origin,
            triad_axes: self.triad_axes,
            drag_tooltip: self.drag_tooltip.clone(),
            inline_input: self.inline_input.clone(),
            inline_pixel: self.inline_pixel,
        }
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
    pub(in crate::owner) fn start_spatial_transform(&mut self) -> bool {
        let st = &mut self.create_features.spatial_sketch.line;
        st.active = false;
        st.point.active = false;
        st.point.clear_coords();
        st.arc.mode = None;
        st.arc.points.clear();
        st.arc.clear_selection();
        st.bend.active = false;
        st.bend.clear_selection();
        reset_constraint_tools(st);
        st.spline.clear_selection();
        st.clear_pending_input();
        st.selected_line = None;
        st.reposition_preview = false;
        st.selected_constraint = None;
        st.coincident_error = false;
        st.candidates.clear();
        st.pick_cue = None;
        st.transform.reset_for_sketch();
        st.transform.active = true;
        st.last_command_was_line = false;
        st.arc.last_command = GuiSpatialLastCommand::Transform;
        self.part_scenes.invalidate_presentation();
        true
    }

    pub(in crate::owner) fn set_spatial_transform_mode(
        &mut self,
        mode: GuiSpatialTransformMode,
    ) -> bool {
        let tr = &mut self.create_features.spatial_sketch.line.transform;
        if !tr.active {
            return false;
        }
        tr.mode = mode;
        true
    }

    pub(in crate::owner) fn set_spatial_transform_space(
        &mut self,
        space: GuiSpatialTransformSpace,
    ) -> bool {
        let tr = &mut self.create_features.spatial_sketch.line.transform;
        if !tr.active {
            return false;
        }
        tr.space = space;
        if space == GuiSpatialTransformSpace::World {
            tr.triad_axes = SpatialTransformFrame::world(tr.triad_origin).axes;
        }
        self.part_scenes.invalidate_presentation();
        true
    }

    pub(in crate::owner) fn start_spatial_transform_locate(&mut self) -> bool {
        let tr = &mut self.create_features.spatial_sketch.line.transform;
        if !tr.active || !tr.has_selection() {
            return false;
        }
        tr.pick_mode = GuiSpatialTransformPickMode::Locate;
        tr.drag_tooltip = None;
        true
    }

    pub(in crate::owner) fn start_spatial_transform_orient(&mut self) -> bool {
        let tr = &mut self.create_features.spatial_sketch.line.transform;
        if !tr.active || !tr.has_selection() {
            return false;
        }
        tr.pick_mode = GuiSpatialTransformPickMode::Orient;
        tr.drag_tooltip = None;
        true
    }

    pub(in crate::owner) fn pick_spatial_transform_origin_axis(
        &mut self,
        axis: WorkAxisReference,
    ) -> bool {
        let tr = &mut self.create_features.spatial_sketch.line.transform;
        if !tr.active || tr.pick_mode != GuiSpatialTransformPickMode::Orient {
            return false;
        }
        let dir = match axis {
            WorkAxisReference::OriginX => [1.0, 0.0, 0.0],
            WorkAxisReference::OriginY => [0.0, 1.0, 0.0],
            WorkAxisReference::OriginZ => [0.0, 0.0, 1.0],
            WorkAxisReference::Feature(_) => return false,
        };
        let Some(frame) = SpatialTransformFrame::oriented_to_axis(tr.triad_origin, dir) else {
            return false;
        };
        tr.triad_axes = frame.axes;
        tr.space = GuiSpatialTransformSpace::Local;
        tr.pick_mode = GuiSpatialTransformPickMode::None;
        tr.drag_tooltip = None;
        tr.inline_input = GuiSpatialTransformInlineInput::SingleX {
            value: "0.0".to_owned(),
        };
        self.part_scenes.invalidate_presentation();
        true
    }

    pub(in crate::owner) fn cancel_spatial_transform(&mut self) -> bool {
        let st = &mut self.create_features.spatial_sketch.line;
        if !st.transform.active {
            return false;
        }
        st.transform.reset_for_sketch();
        st.pick_cue = None;
        self.part_scenes.invalidate_presentation();
        true
    }

    pub(in crate::owner) fn handle_spatial_transform_input(
        &mut self,
        input: &ViewportInput,
        window: &dyn crate::HeadWindow,
    ) -> bool {
        let tr = &mut self.create_features.spatial_sketch.line.transform;
        if !tr.gizmo_visible() || tr.pick_mode != GuiSpatialTransformPickMode::None {
            return false;
        }
        match input {
            ViewportInput::Button {
                button: ViewportButton::Left,
                pressed: true,
                position,
                ..
            } => {
                let Ok(ray) = window.view_line(*position) else {
                    return false;
                };
                if hit_rotation_y_handle(ray, tr.triad_origin, tr.triad_axes) {
                    tr.drag_handle = Some(SpatialTransformDragHandle::RotationY);
                    tr.drag_consumed_click = true;
                    tr.inline_pixel = *position;
                    return true;
                }
                if hit_plane_xy_handle(ray, tr.triad_origin, tr.triad_axes) {
                    tr.drag_handle = Some(SpatialTransformDragHandle::PlaneXY);
                    tr.drag_consumed_click = true;
                    tr.inline_pixel = *position;
                    return true;
                }
                false
            }
            ViewportInput::Motion { position, .. } => {
                let Some(handle) = tr.drag_handle else {
                    return false;
                };
                tr.inline_pixel = *position;
                match handle {
                    SpatialTransformDragHandle::RotationY => {
                        tr.drag_tooltip = Some(TRANSFORM_ROTATE_TOOLTIP.to_owned());
                        tr.inline_input = GuiSpatialTransformInlineInput::RotationY {
                            value: "0.0".to_owned(),
                        };
                    }
                    SpatialTransformDragHandle::PlaneXY => {
                        tr.drag_tooltip = None;
                        tr.inline_input = GuiSpatialTransformInlineInput::PlaneXY {
                            x: "0.0".to_owned(),
                            y: "0.0".to_owned(),
                        };
                    }
                }
                true
            }
            ViewportInput::Button {
                button: ViewportButton::Left,
                pressed: false,
                ..
            } => tr.drag_handle.take().is_some(),
            _ => false,
        }
    }

    pub(in crate::owner) fn pick_spatial_transform(
        &mut self,
        document: u64,
        sketch_id: DocumentSketchId,
        ray: [[f64; 3]; 2],
        tol: f64,
    ) -> Result<bool, String> {
        let tr = &mut self.create_features.spatial_sketch.line.transform;
        if tr.drag_handle.is_some() || tr.drag_consumed_click {
            tr.drag_consumed_click = false;
            return Ok(true);
        }
        let pick_mode = tr.pick_mode;
        let session = self
            .files
            .workspace()
            .session(document)
            .map_err(|cause| cause.to_string())?;
        let Some(spatial) = session.snapshot().sketches.spatial(sketch_id) else {
            return Ok(false);
        };
        match pick_mode {
            GuiSpatialTransformPickMode::Locate => {
                let point_tol = tol.max(0.45);
                let hit = spatial
                    .points()
                    .iter()
                    .filter_map(|pt| {
                        let d = ray_distance_to_point(ray, pt.position);
                        (d <= point_tol).then_some((d, pt.position))
                    })
                    .min_by(|a, b| a.0.total_cmp(&b.0))
                    .map(|(_, pos)| pos);
                let Some(pos) = hit else {
                    return Ok(false);
                };
                let tr = &mut self.create_features.spatial_sketch.line.transform;
                tr.triad_origin = pos;
                tr.space = GuiSpatialTransformSpace::Local;
                tr.pick_mode = GuiSpatialTransformPickMode::None;
                tr.drag_tooltip = None;
                tr.inline_input = GuiSpatialTransformInlineInput::SingleX {
                    value: "0.0".to_owned(),
                };
                self.part_scenes.invalidate_presentation();
                Ok(true)
            }
            GuiSpatialTransformPickMode::Orient => {
                let Some((line_id, _)) = pick_trim_line(spatial, ray, tol) else {
                    return Ok(false);
                };
                let Some((a, b)) = spatial
                    .line(line_id)
                    .and_then(|line| spatial.line_endpoints(line))
                else {
                    return Ok(false);
                };
                let dir = [b[0] - a[0], b[1] - a[1], b[2] - a[2]];
                let tr = &mut self.create_features.spatial_sketch.line.transform;
                let Some(frame) = SpatialTransformFrame::oriented_to_axis(tr.triad_origin, dir)
                else {
                    return Ok(false);
                };
                tr.triad_axes = frame.axes;
                tr.space = GuiSpatialTransformSpace::Local;
                tr.pick_mode = GuiSpatialTransformPickMode::None;
                tr.drag_tooltip = None;
                tr.inline_input = GuiSpatialTransformInlineInput::SingleX {
                    value: "0.0".to_owned(),
                };
                self.part_scenes.invalidate_presentation();
                Ok(true)
            }
            GuiSpatialTransformPickMode::None => {
                let picked_line = pick_trim_line(spatial, ray, tol).and_then(|(line_id, _)| {
                    let line = spatial.line(line_id)?;
                    let (a, b) = spatial.line_endpoints(line)?;
                    let mid = [
                        (a[0] + b[0]) * 0.5,
                        (a[1] + b[1]) * 0.5,
                        (a[2] + b[2]) * 0.5,
                    ];
                    Some((line_id, mid))
                });
                if let Some((line_id, mid)) = picked_line {
                    let tr = &mut self.create_features.spatial_sketch.line.transform;
                    let key = (sketch_id, line_id);
                    if !tr.selected_lines.contains(&key) {
                        tr.selected_lines.push(key);
                    }
                    tr.triad_origin = mid;
                    tr.drag_tooltip = None;
                    tr.inline_input = GuiSpatialTransformInlineInput::None;
                    self.part_scenes.invalidate_presentation();
                    return Ok(true);
                }
                let picked_pt = spatial
                    .points()
                    .iter()
                    .find(|pt| ray_distance_to_point(ray, pt.position) <= tol)
                    .map(|pt| (pt.id, pt.position));
                if let Some((pt_id, pos)) = picked_pt {
                    let tr = &mut self.create_features.spatial_sketch.line.transform;
                    let key = (sketch_id, pt_id);
                    if !tr.selected_points.contains(&key) {
                        tr.selected_points.push(key);
                    }
                    tr.triad_origin = pos;
                    tr.drag_tooltip = None;
                    tr.inline_input = GuiSpatialTransformInlineInput::None;
                    self.part_scenes.invalidate_presentation();
                    return Ok(true);
                }
                Ok(false)
            }
        }
    }
}
