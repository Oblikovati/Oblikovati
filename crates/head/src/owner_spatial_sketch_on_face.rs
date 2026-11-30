// SPDX-License-Identifier: GPL-2.0-only
//! Interactive 3D Sketch On Face constraint tool.
use super::super::parallel::reset_constraint_tools;
use super::super::pick::ray_distance_to_point;
use super::super::*;
use oblikovati_model::{
    document_sketch::DocumentSketchId,
    sketch::SketchEntityId,
    spatial_sketch::{SpatialSketch, SpatialSketchOnFaceConstraint, project_point_onto_plane},
};

pub(in crate::owner) const ON_FACE_SOURCE_PROMPT: &str = "Select point, line, arc or spline";
pub(in crate::owner) const ON_FACE_TARGET_PROMPT: &str = "Select plane or select face for points";

struct OnFaceTargetPlane {
    face_index: usize,
    origin: [f64; 3],
    normal: [f64; 3],
}

#[derive(Default)]
pub(in crate::owner) struct SpatialOnFaceToolState {
    pub active: bool,
    pub source_point: Option<(DocumentSketchId, SketchEntityId)>,
}

impl SpatialOnFaceToolState {
    pub(in crate::owner) fn reset_for_sketch(&mut self) {
        self.active = false;
        self.source_point = None;
    }

    pub(in crate::owner) fn status_prompt(&self) -> Option<&'static str> {
        if !self.active {
            return None;
        }
        Some(if self.source_point.is_some() {
            ON_FACE_TARGET_PROMPT
        } else {
            ON_FACE_SOURCE_PROMPT
        })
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
    pub(in crate::owner) fn start_spatial_on_face(&mut self) -> bool {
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
        st.on_face.active = true;
        st.on_face.source_point = None;
        true
    }

    pub(in crate::owner) fn pick_spatial_on_face(
        &mut self,
        document: u64,
        sketch_id: DocumentSketchId,
        ray: [[f64; 3]; 2],
        tol: f64,
    ) -> Result<bool, String> {
        let Some((src_sketch, point_id)) = self
            .create_features
            .spatial_sketch
            .line
            .on_face
            .source_point
        else {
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
                pick_on_face_source_point(spatial, ray, tol).map(|id| (id, name))
            };
            let Some((point_id, sketch_name)) = picked else {
                return Ok(false);
            };
            let st = &mut self.create_features.spatial_sketch.line;
            st.on_face.source_point = Some((sketch_id, point_id));
            st.pick_cue = Some(format!("1. Point ({sketch_name})"));
            return Ok(true);
        };
        if src_sketch != sketch_id {
            return Ok(false);
        }
        let Some(target) = self.pick_on_face_target_plane(document, ray)? else {
            return Ok(false);
        };
        self.apply_spatial_on_face(document, sketch_id, point_id, target)?;
        let st = &mut self.create_features.spatial_sketch.line;
        st.on_face.source_point = None;
        st.pick_cue = None;
        Ok(true)
    }

    fn pick_on_face_target_plane(
        &mut self,
        document: u64,
        ray: [[f64; 3]; 2],
    ) -> Result<Option<OnFaceTargetPlane>, String> {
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
                return Ok(Some(OnFaceTargetPlane {
                    face_index,
                    origin: recipe.origin,
                    normal,
                }));
            }
        }
        Ok(None)
    }

    fn apply_spatial_on_face(
        &mut self,
        document: u64,
        sketch_id: DocumentSketchId,
        point_id: SketchEntityId,
        target: OnFaceTargetPlane,
    ) -> Result<(), String> {
        self.files
            .commands(document)
            .map_err(|cause| cause.to_string())?
            .run("3D On Face", |snapshot, ids| {
                let current = snapshot
                    .sketches
                    .spatial(sketch_id)
                    .ok_or_else(|| format!("3D sketch {sketch_id:?}: not found"))?
                    .clone();
                let pt_pos = current
                    .point(point_id)
                    .ok_or_else(|| format!("point {point_id:?}: not found"))?
                    .position;
                let projected = project_point_onto_plane(pt_pos, target.origin, target.normal)?;
                let mut points = current.points().to_vec();
                if let Some(slot) = points.iter_mut().find(|p| p.id == point_id) {
                    slot.position = projected;
                }
                let mut on_face = current.on_face_constraints().to_vec();
                if !on_face
                    .iter()
                    .any(|c| c.point == point_id && c.face_index == target.face_index)
                {
                    let cid = ids
                        .allocate_sketch_entity()
                        .map_err(|cause| cause.to_string())?;
                    on_face.push(SpatialSketchOnFaceConstraint {
                        id: cid,
                        point: point_id,
                        face_index: target.face_index,
                        hidden: false,
                    });
                }
                let updated = current.with_points_and_on_face_constraints(points, on_face)?;
                snapshot
                    .sketches
                    .replace_spatial(updated)
                    .map_err(|cause| cause.to_string())
            })
            .map_err(|cause| cause.to_string())?;
        self.part_scenes.invalidate_presentation();
        Ok(())
    }
}

fn pick_on_face_source_point(
    spatial: &SpatialSketch,
    ray: [[f64; 3]; 2],
    tol: f64,
) -> Option<SketchEntityId> {
    let point_tol = tol.max(0.32);
    spatial
        .points()
        .iter()
        .filter_map(|pt| {
            let d = ray_distance_to_point(ray, pt.position);
            (d <= point_tol).then_some((d, pt.id))
        })
        .min_by(|a, b| a.0.total_cmp(&b.0))
        .map(|(_, id)| id)
}

fn cross3(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}
