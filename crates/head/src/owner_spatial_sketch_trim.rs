// SPDX-License-Identifier: GPL-2.0-only
//! Interactive 3D Sketch Trim tool for removing curve branches at crossings.
use super::parallel::reset_constraint_tools;
use super::pick::ray_distance_to_point;
use super::*;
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

impl<
    O: TransactionObserver,
    W: WorkspaceObserver,
    F: DocumentFiles,
    G: GuidSource,
    R: DocumentObserverFactory<Observer = O> + HeadInvalidation,
    S: DispatchWakeup,
> DesktopOwner<O, W, F, G, R, S>
{
    pub(in crate::owner) fn start_spatial_trim(&mut self) -> bool {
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
            let session = self
                .files
                .workspace()
                .session(document)
                .map_err(|cause| cause.to_string())?;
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
        let trimmed = self
            .files
            .commands(document)
            .map_err(|cause| cause.to_string())?
            .run("Trim 3D Sketch", |snapshot, ids| {
                let current = snapshot
                    .sketches
                    .spatial(sketch_id)
                    .ok_or_else(|| format!("3D sketch {sketch_id:?}: not found"))?
                    .clone();
                let Some(updated) =
                    current.trim_line(line_id, hit_point, TRIM_INTERSECTION_TOL, || {
                        ids.allocate_sketch_entity()
                            .map_err(|cause| cause.to_string())
                    })?
                else {
                    return Ok::<_, String>(false);
                };
                snapshot
                    .sketches
                    .replace_spatial(updated)
                    .map_err(|cause| cause.to_string())?;
                Ok(true)
            })
            .map_err(|cause| cause.to_string())?;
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
    [origin, dir]: [[f64; 3]; 2],
    a: [f64; 3],
    b: [f64; 3],
    tol: f64,
) -> Option<(f64, [f64; 3])> {
    let seg = [b[0] - a[0], b[1] - a[1], b[2] - a[2]];
    let w0 = [origin[0] - a[0], origin[1] - a[1], origin[2] - a[2]];
    let aa = dot3(dir, dir);
    let bb = dot3(dir, seg);
    let cc = dot3(seg, seg);
    let dd = dot3(dir, w0);
    let ee = dot3(seg, w0);
    let denom = aa * cc - bb * bb;
    let s = if denom.abs() < 1e-12 {
        0.5
    } else {
        ((aa * ee - bb * dd) / denom).clamp(0.0, 1.0)
    };
    let pt = [a[0] + seg[0] * s, a[1] + seg[1] * s, a[2] + seg[2] * s];
    let dist = ray_distance_to_point([origin, dir], pt);
    (dist <= tol).then_some((dist, pt))
}

fn dot3(a: [f64; 3], b: [f64; 3]) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}
