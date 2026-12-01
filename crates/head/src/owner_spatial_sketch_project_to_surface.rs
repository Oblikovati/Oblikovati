// SPDX-License-Identifier: GPL-2.0-only
//! Interactive 3D Sketch Project Curve to Surface dialog state, picking, overlays, and commit.
#[path = "owner_spatial_sketch_project_to_surface_ops.rs"]
mod ops;

pub(in crate::owner) use ops::{
    append_project_to_surface_preview, append_spatial_projected_curves, browser_projected_curves,
};

use super::super::trim::pick_trim_line;
use super::super::*;
use oblikovati_gui::{
    GuiSpatialProjectOutputMode, GuiSpatialProjectPickMode, GuiSpatialProjectToSurfaceState,
    GuiSpatialSketchAction,
};
use oblikovati_model::{
    document_sketch::DocumentSketchId,
    feature::work_axis::WorkAxisReference,
    sketch::SketchEntityId,
    spatial_sketch::{
        SpatialProjectDirection, SpatialProjectFacePlane, SpatialSketchProjectedCurve,
        project_segment_onto_plane,
    },
};
use ops::{
    clear_other_tools_for_project, cross3, to_gui_output_mode, to_model_output_mode,
    work_axis_to_direction,
};

pub(in crate::owner) const PROJECT_FACES_PROMPT: &str = "Select faces to project onto";
pub(in crate::owner) const PROJECT_CURVES_PROMPT: &str = "Select curves to project";
pub(in crate::owner) const PROJECT_DIRECTION_PROMPT: &str =
    "Select planar face, workplane, linear edge, sketch line or workaxis";

#[derive(Default)]
pub(in crate::owner) struct SpatialProjectToSurfaceToolState {
    pub active: bool,
    pub editing: Option<(DocumentSketchId, SketchEntityId)>,
    pub pick_mode: GuiSpatialProjectPickMode,
    pub output_mode: GuiSpatialProjectOutputMode,
    pub target_face: Option<SpatialProjectFacePlane>,
    pub selected_curve: Option<(DocumentSketchId, SketchEntityId)>,
    pub direction: Option<SpatialProjectDirection>,
    pub selected_projected_2d: Option<(DocumentSketchId, SketchEntityId)>,
}

impl SpatialProjectToSurfaceToolState {
    pub(in crate::owner) fn reset_for_sketch(&mut self) {
        self.active = false;
        self.editing = None;
        self.pick_mode = GuiSpatialProjectPickMode::Faces;
        self.output_mode = GuiSpatialProjectOutputMode::AlongVector;
        self.target_face = None;
        self.selected_curve = None;
        self.direction = None;
    }

    pub(in crate::owner) fn status_prompt(&self) -> Option<&'static str> {
        if !self.active {
            return None;
        }
        Some(match self.pick_mode {
            GuiSpatialProjectPickMode::Faces => PROJECT_FACES_PROMPT,
            GuiSpatialProjectPickMode::Curves => PROJECT_CURVES_PROMPT,
            GuiSpatialProjectPickMode::Direction => PROJECT_DIRECTION_PROMPT,
        })
    }

    pub(in crate::owner) fn direction_enabled(&self) -> bool {
        self.output_mode == GuiSpatialProjectOutputMode::AlongVector
    }

    pub(in crate::owner) fn inputs_valid(&self) -> bool {
        self.target_face.is_some()
            && self.selected_curve.is_some()
            && (!self.direction_enabled() || self.direction.is_some())
    }

    pub(in crate::owner) fn is_selected_curve(
        &self,
        sketch_id: DocumentSketchId,
        line_id: SketchEntityId,
    ) -> bool {
        self.active && self.selected_curve == Some((sketch_id, line_id))
    }

    pub(in crate::owner) fn gui_state(&self) -> GuiSpatialProjectToSurfaceState {
        let valid = self.active && self.inputs_valid();
        GuiSpatialProjectToSurfaceState {
            active: self.active,
            editing: self.editing.map(|(_, id)| id),
            pick_mode: self.pick_mode,
            output_mode: self.output_mode,
            face_selected: self.target_face.is_some(),
            curve_selected: self.selected_curve.is_some(),
            direction: self.direction,
            direction_enabled: self.direction_enabled(),
            can_ok: valid,
            can_apply: valid && self.editing.is_none(),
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
    pub(in crate::owner) fn dispatch_spatial_project_to_surface_action(
        &mut self,
        document: u64,
        sketch_id: DocumentSketchId,
        action: &GuiSpatialSketchAction,
    ) -> Option<Result<bool, String>> {
        match action {
            GuiSpatialSketchAction::StartProjectToSurface => {
                Some(Ok(self.start_spatial_project_to_surface()))
            }
            GuiSpatialSketchAction::OpenEditProjectToSurface { sketch, feature } => {
                Some(self.open_edit_spatial_project_to_surface(document, *sketch, *feature))
            }
            GuiSpatialSketchAction::SetProjectToSurfacePickMode(mode) => {
                Some(Ok(self.set_project_to_surface_pick_mode(*mode)))
            }
            GuiSpatialSketchAction::SetProjectToSurfaceOutputMode(mode) => {
                Some(Ok(self.set_project_to_surface_output_mode(*mode)))
            }
            GuiSpatialSketchAction::PickProjectToSurfaceDirection(axis) => {
                Some(Ok(self.pick_project_to_surface_direction(*axis)))
            }
            GuiSpatialSketchAction::AcceptProjectToSurface => {
                Some(self.commit_spatial_project_to_surface(document, sketch_id, true))
            }
            GuiSpatialSketchAction::ApplyProjectToSurface => {
                Some(self.commit_spatial_project_to_surface(document, sketch_id, false))
            }
            GuiSpatialSketchAction::CancelProjectToSurface => {
                Some(Ok(self.cancel_spatial_project_to_surface()))
            }
            _ => None,
        }
    }

    pub(in crate::owner) fn start_spatial_project_to_surface(&mut self) -> bool {
        let st = &mut self.create_features.spatial_sketch.line;
        clear_other_tools_for_project(st);
        st.project_to_surface.reset_for_sketch();
        st.project_to_surface.active = true;
        self.part_scenes.invalidate_presentation();
        true
    }

    pub(in crate::owner) fn open_edit_spatial_project_to_surface(
        &mut self,
        document: u64,
        sketch_id: DocumentSketchId,
        feature_id: SketchEntityId,
    ) -> Result<bool, String> {
        let curve = {
            let session = self
                .files
                .workspace()
                .session(document)
                .map_err(|cause| cause.to_string())?;
            let Some(spatial) = session.snapshot().sketches.spatial(sketch_id) else {
                return Ok(false);
            };
            let Some(found) = spatial.projected_curve(feature_id) else {
                return Ok(false);
            };
            found.clone()
        };
        let st = &mut self.create_features.spatial_sketch.line;
        clear_other_tools_for_project(st);
        st.project_to_surface.active = true;
        st.project_to_surface.editing = Some((sketch_id, feature_id));
        st.project_to_surface.pick_mode = GuiSpatialProjectPickMode::Faces;
        st.project_to_surface.output_mode = to_gui_output_mode(curve.output_mode);
        st.project_to_surface.target_face = Some(curve.face);
        st.project_to_surface.selected_curve = Some((sketch_id, curve.source_line));
        st.project_to_surface.direction = curve.direction;
        self.part_scenes.invalidate_presentation();
        Ok(true)
    }

    fn set_project_to_surface_pick_mode(&mut self, mode: GuiSpatialProjectPickMode) -> bool {
        let pts = &mut self.create_features.spatial_sketch.line.project_to_surface;
        if !pts.active {
            return false;
        }
        if mode == GuiSpatialProjectPickMode::Direction && !pts.direction_enabled() {
            return false;
        }
        pts.pick_mode = mode;
        true
    }

    fn set_project_to_surface_output_mode(&mut self, mode: GuiSpatialProjectOutputMode) -> bool {
        let pts = &mut self.create_features.spatial_sketch.line.project_to_surface;
        if !pts.active {
            return false;
        }
        pts.output_mode = mode;
        if !pts.direction_enabled() && pts.pick_mode == GuiSpatialProjectPickMode::Direction {
            pts.pick_mode = GuiSpatialProjectPickMode::Faces;
        }
        self.part_scenes.invalidate_presentation();
        true
    }

    fn pick_project_to_surface_direction(&mut self, axis: WorkAxisReference) -> bool {
        let Some(dir) = work_axis_to_direction(axis) else {
            return false;
        };
        let pts = &mut self.create_features.spatial_sketch.line.project_to_surface;
        if !pts.active || !pts.direction_enabled() {
            return false;
        }
        pts.direction = Some(dir);
        pts.pick_mode = GuiSpatialProjectPickMode::Direction;
        self.part_scenes.invalidate_presentation();
        true
    }

    pub(in crate::owner) fn cancel_spatial_project_to_surface(&mut self) -> bool {
        let st = &mut self.create_features.spatial_sketch.line;
        if !st.project_to_surface.active {
            return false;
        }
        st.project_to_surface.reset_for_sketch();
        st.pick_cue = None;
        self.part_scenes.invalidate_presentation();
        true
    }

    pub(in crate::owner) fn pick_spatial_project_to_surface(
        &mut self,
        document: u64,
        sketch_id: DocumentSketchId,
        ray: [[f64; 3]; 2],
        tol: f64,
    ) -> Result<bool, String> {
        let mode = self
            .create_features
            .spatial_sketch
            .line
            .project_to_surface
            .pick_mode;
        match mode {
            GuiSpatialProjectPickMode::Faces => {
                let Some(face) = self.pick_project_face_target(document, ray)? else {
                    return Ok(false);
                };
                let st = &mut self.create_features.spatial_sketch.line;
                st.project_to_surface.target_face = Some(face);
                st.pick_cue = Some("1. Face".to_owned());
                self.part_scenes.invalidate_presentation();
                Ok(true)
            }
            GuiSpatialProjectPickMode::Curves => {
                let picked = {
                    let session = self
                        .files
                        .workspace()
                        .session(document)
                        .map_err(|cause| cause.to_string())?;
                    let Some(spatial) = session.snapshot().sketches.spatial(sketch_id) else {
                        return Ok(false);
                    };
                    let name = spatial.name().unwrap_or("3D Sketch").to_owned();
                    pick_trim_line(spatial, ray, tol).map(|(lid, _)| (lid, name))
                };
                let Some((line_id, sketch_name)) = picked else {
                    return Ok(false);
                };
                let st = &mut self.create_features.spatial_sketch.line;
                st.project_to_surface.selected_curve = Some((sketch_id, line_id));
                st.pick_cue = Some(format!("1. Curve ({sketch_name})"));
                self.part_scenes.invalidate_presentation();
                Ok(true)
            }
            GuiSpatialProjectPickMode::Direction => Ok(false),
        }
    }

    fn commit_spatial_project_to_surface(
        &mut self,
        document: u64,
        sketch_id: DocumentSketchId,
        close_after: bool,
    ) -> Result<bool, String> {
        let (face, line_id, output_mode, direction, editing) = {
            let pts = &self.create_features.spatial_sketch.line.project_to_surface;
            if !pts.active || !pts.inputs_valid() {
                return Ok(false);
            }
            let Some(face) = pts.target_face else {
                return Ok(false);
            };
            let Some((_, lid)) = pts.selected_curve else {
                return Ok(false);
            };
            (
                face,
                lid,
                to_model_output_mode(pts.output_mode),
                pts.direction,
                pts.editing,
            )
        };
        let label = if editing.is_some() {
            "Edit Project to Surface"
        } else {
            "Project to Surface"
        };
        self.files
            .commands(document)
            .map_err(|cause| cause.to_string())?
            .run(label, |snapshot, ids| {
                let current = snapshot
                    .sketches
                    .spatial(sketch_id)
                    .ok_or_else(|| format!("3D sketch {sketch_id:?}: not found"))?
                    .clone();
                let line = current
                    .line(line_id)
                    .ok_or_else(|| format!("source line {line_id:?}: not found"))?;
                let (a, b) = current
                    .line_endpoints(line)
                    .ok_or_else(|| format!("source line {line_id:?}: missing endpoints"))?;
                let projected_points =
                    project_segment_onto_plane(a, b, &face, output_mode, direction)?;
                let mut curves = current.projected_curves().to_vec();
                if let Some((_, target_id)) = editing {
                    let slot = curves
                        .iter_mut()
                        .find(|c| c.id == target_id)
                        .ok_or_else(|| format!("projected curve {target_id:?}: not found"))?;
                    slot.face = face;
                    slot.source_line = line_id;
                    slot.output_mode = output_mode;
                    slot.direction = direction;
                    slot.projected_points = projected_points;
                } else {
                    let ordinal = curves.iter().map(|c| c.ordinal).max().unwrap_or(0) + 1;
                    let cid = ids
                        .allocate_sketch_entity()
                        .map_err(|cause| cause.to_string())?;
                    curves.push(SpatialSketchProjectedCurve {
                        id: cid,
                        ordinal,
                        face,
                        source_line: line_id,
                        output_mode,
                        direction,
                        projected_points,
                    });
                }
                let updated = current.with_projected_curves(curves)?;
                snapshot
                    .sketches
                    .replace_spatial(updated)
                    .map_err(|cause| cause.to_string())
            })
            .map_err(|cause| cause.to_string())?;
        let st = &mut self.create_features.spatial_sketch.line;
        if close_after {
            st.project_to_surface.reset_for_sketch();
        } else {
            st.project_to_surface.target_face = None;
            st.project_to_surface.selected_curve = None;
            st.project_to_surface.direction = None;
            st.project_to_surface.pick_mode = GuiSpatialProjectPickMode::Faces;
        }
        st.pick_cue = None;
        self.part_scenes.invalidate_presentation();
        Ok(true)
    }

    fn pick_project_face_target(
        &mut self,
        document: u64,
        ray: [[f64; 3]; 2],
    ) -> Result<Option<SpatialProjectFacePlane>, String> {
        let allowed = oblikovati_session::selection::SelectionFilter::only([
            oblikovati_session::selection::SelectionKind::Face,
        ]);
        let candidates = self
            .part_scenes
            .part_candidates(&self.files, document, ray, &allowed)?;
        let Ok(Some(picked)) = candidates.resolve_hit(&allowed, &self.ambient_selection, 0.0)
        else {
            return Ok(None);
        };
        let crate::part_scene::pick_candidates::PickTarget::Face(_, key) = picked.target else {
            return Ok(None);
        };
        let workspace = self.files.workspace();
        let session = workspace
            .session(document)
            .map_err(|cause| cause.to_string())?;
        let guid = workspace
            .identity(document)
            .map_err(|cause| cause.to_string())?
            .internal_name;
        for (body_idx, (_, body)) in self
            .part_scenes
            .current(session)?
            .ordered_body_outputs()
            .enumerate()
        {
            if let Ok(plane) = body.face_plane(session.history(), guid, &key) {
                let recipe = plane.recipe();
                let normal = cross3(recipe.x_axis, recipe.y_axis);
                let face_index = key.iter().fold(body_idx, |acc, &b| {
                    acc.wrapping_mul(31).wrapping_add(usize::from(b))
                });
                return Ok(Some(SpatialProjectFacePlane {
                    face_index,
                    origin: recipe.origin,
                    x_axis: recipe.x_axis,
                    y_axis: recipe.y_axis,
                    normal,
                }));
            }
        }
        Ok(None)
    }
}
