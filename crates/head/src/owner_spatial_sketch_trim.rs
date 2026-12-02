// SPDX-License-Identifier: GPL-2.0-only
//! Interactive 3D Sketch Trim tool for removing curve branches at crossings.
use super::pick::ray_distance_to_point;
use oblikovati_model::{
    document_sketch::DocumentSketchId,
    sketch::SketchEntityId,
    spatial_sketch::{SpatialLineTrimOutcome, SpatialSketch, plan_line_trim},
};

pub(in crate::owner) const TRIM_STATUS_PROMPT: &str = "Select portion of curve to trim";
const TRIM_INTERSECTION_TOL: f64 = 1e-3;

#[derive(Default)]
pub(in crate::owner) struct SpatialTrimToolState {
    pub active: bool,
}

impl SpatialTrimToolState {
    pub(in crate::owner) fn reset_for_sketch(&mut self) {
        self.active = false;
    }

    pub(in crate::owner) fn status_prompt(&self) -> Option<&'static str> {
        self.active.then_some(TRIM_STATUS_PROMPT)
    }
}

impl_desktop_owner! {
    pub(in crate::owner) fn start_spatial_trim(&mut self) -> bool {
        let st = self.reset_spatial_tool_state();
        st.trim.active = true;
        true
    }

    pub(in crate::owner) fn pick_spatial_trim(
        &mut self,
        document: u64,
        sketch_id: DocumentSketchId,
        ray: [[f64; 3]; 2],
        tol: f64,
    ) -> Result<bool, String> {
        let candidate = {
            let session = self.workspace_session(document)?;
            let Some(spatial) = session.snapshot().sketches.spatial(sketch_id) else {
                return Ok(false);
            };
            let Some((line_id, hit_point)) = pick_trim_line(spatial, ray, tol) else {
                return Ok(false);
            };
            let has_boundary = plan_line_trim(spatial, line_id, hit_point, TRIM_INTERSECTION_TOL)
                .is_some_and(|outcome| !matches!(outcome, SpatialLineTrimOutcome::NoBoundary));
            has_boundary.then_some((line_id, hit_point))
        };
        let Some((line_id, hit_point)) = candidate else {
            return Ok(false);
        };
        let trimmed =
            self.try_update_spatial_sketch(document, sketch_id, "Trim 3D Sketch", |current, ids| {
                current.trim_line(line_id, hit_point, TRIM_INTERSECTION_TOL, || {
                    ids.allocate_sketch_entity()
                        .map_err(|cause| cause.to_string())
                })
            })?;
        if trimmed {
            self.part_scenes.invalidate_presentation();
        }
        Ok(trimmed)
    }
}

pub(in crate::owner) fn pick_trim_line(
    spatial: &SpatialSketch,
    ray: [[f64; 3]; 2],
    tol: f64,
) -> Option<(SketchEntityId, [f64; 3])> {
    let mut best: Option<(f64, SketchEntityId, [f64; 3])> = None;
    for line in spatial.lines() {
        let Some((a, b)) = spatial.line_endpoints(line) else {
            continue;
        };
        let Some((dist, pt)) = closest_point_on_line_to_ray(ray, a, b, tol) else {
            continue;
        };
        if best.is_none_or(|(best_dist, _, _)| dist < best_dist) {
            best = Some((dist, line.id, pt));
        }
    }
    best.map(|(_, id, pt)| (id, pt))
}

fn closest_point_on_line_to_ray(
    ray: [[f64; 3]; 2],
    a: [f64; 3],
    b: [f64; 3],
    tol: f64,
) -> Option<(f64, [f64; 3])> {
    let pt = super::pick::closest_point_on_segment_to_ray(ray, a, b, tol)?;
    Some((ray_distance_to_point(ray, pt), pt))
}
