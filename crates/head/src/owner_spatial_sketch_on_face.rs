// SPDX-License-Identifier: GPL-2.0-only
//! Interactive 3D Sketch On Face constraint tool.
use super::super::pick::ray_distance_to_point;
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

impl_desktop_owner! {
    pub(in crate::owner) fn start_spatial_on_face(&mut self) -> bool {
        let st = self.reset_spatial_tool_state();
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
                let session = self.workspace_session(document)?;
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
        let Some((face_index, origin, _x_axis, _y_axis, normal)) =
            self.pick_face_plane_frame(document, ray)?
        else {
            return Ok(None);
        };
        Ok(Some(OnFaceTargetPlane {
            face_index,
            origin,
            normal,
        }))
    }

    fn apply_spatial_on_face(
        &mut self,
        document: u64,
        sketch_id: DocumentSketchId,
        point_id: SketchEntityId,
        target: OnFaceTargetPlane,
    ) -> Result<(), String> {
        self.update_spatial_sketch(document, sketch_id, "3D On Face", |current, ids| {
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
            Ok(updated)
        })?;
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
