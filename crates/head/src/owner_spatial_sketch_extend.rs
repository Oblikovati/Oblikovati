// SPDX-License-Identifier: GPL-2.0-only
//! Interactive 3D Sketch Extend tool for extending curves to intersecting boundaries.
use super::parallel::reset_constraint_tools;
use super::trim::pick_trim_line;
use super::*;
use oblikovati_model::{
    document_sketch::DocumentSketchId,
    sketch::SketchEntityId,
    spatial_sketch::{SpatialLineExtendOutcome, plan_line_extend},
};

pub(in crate::owner) const EXTEND_STATUS_PROMPT: &str = "Select curve to extend";
const EXTEND_INTERSECTION_TOL: f64 = 1e-3;

#[derive(Default)]
pub(in crate::owner) struct SpatialExtendToolState {
    pub active: bool,
    pub highlighted_line: Option<(DocumentSketchId, SketchEntityId)>,
    pub pending_pick: Option<(DocumentSketchId, SketchEntityId)>,
}

impl SpatialExtendToolState {
    pub(in crate::owner) fn reset_for_sketch(&mut self) {
        self.active = false;
        self.highlighted_line = None;
        self.pending_pick = None;
    }

    pub(in crate::owner) fn status_prompt(&self) -> Option<&'static str> {
        self.active.then_some(EXTEND_STATUS_PROMPT)
    }

    pub(in crate::owner) fn is_highlighted_line(
        &self,
        sketch_id: DocumentSketchId,
        line_id: SketchEntityId,
    ) -> bool {
        self.highlighted_line == Some((sketch_id, line_id))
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
    pub(in crate::owner) fn start_spatial_extend(&mut self) -> bool {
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
        st.extend.active = true;
        true
    }

    pub(in crate::owner) fn pick_spatial_extend(
        &mut self,
        document: u64,
        sketch_id: DocumentSketchId,
        ray: [[f64; 3]; 2],
        tol: f64,
    ) -> Result<bool, String> {
        let picked = {
            let session = self
                .files
                .workspace()
                .session(document)
                .map_err(|cause| cause.to_string())?;
            let Some(spatial) = session.snapshot().sketches.spatial(sketch_id) else {
                return Ok(false);
            };
            let sketch_name = spatial.name().unwrap_or("3D Sketch1").to_owned();
            pick_trim_line(spatial, ray, tol).map(|(line_id, hit_point)| {
                let has_boundary =
                    plan_line_extend(spatial, line_id, hit_point, EXTEND_INTERSECTION_TOL)
                        .is_some_and(|out| !matches!(out, SpatialLineExtendOutcome::NoBoundary));
                (line_id, hit_point, has_boundary, sketch_name)
            })
        };
        let Some((line_id, hit_point, has_boundary, sketch_name)) = picked else {
            let st = &mut self.create_features.spatial_sketch.line;
            st.extend.highlighted_line = None;
            st.extend.pending_pick = None;
            st.pick_cue = None;
            return Ok(false);
        };
        let target = (sketch_id, line_id);
        let cue = format!("1. Curve ({sketch_name})");
        if !has_boundary {
            let st = &mut self.create_features.spatial_sketch.line;
            st.extend.highlighted_line = Some(target);
            st.extend.pending_pick = None;
            st.pick_cue = Some(cue);
            return Ok(true);
        }
        if self.create_features.spatial_sketch.line.extend.pending_pick != Some(target) {
            let st = &mut self.create_features.spatial_sketch.line;
            st.extend.highlighted_line = Some(target);
            st.extend.pending_pick = Some(target);
            st.pick_cue = Some(cue);
            return Ok(true);
        }
        let extended = self
            .files
            .commands(document)
            .map_err(|cause| cause.to_string())?
            .run("Extend 3D Sketch", |snapshot, ids| {
                let current = snapshot
                    .sketches
                    .spatial(sketch_id)
                    .ok_or_else(|| format!("3D sketch {sketch_id:?}: not found"))?
                    .clone();
                let Some(updated) =
                    current.extend_line(line_id, hit_point, EXTEND_INTERSECTION_TOL, || {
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
        let st = &mut self.create_features.spatial_sketch.line;
        st.extend.pending_pick = None;
        st.extend.highlighted_line = None;
        if extended {
            self.part_scenes.invalidate_presentation();
        }
        Ok(extended)
    }
}
