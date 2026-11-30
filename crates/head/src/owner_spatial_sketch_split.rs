// SPDX-License-Identifier: GPL-2.0-only
//! Interactive 3D Sketch Split tool for splitting curves at curve or plane intersections.
use super::parallel::reset_constraint_tools;
use super::trim::pick_trim_line;
use super::*;
use oblikovati_model::{
    document_sketch::DocumentSketchId, sketch::SketchEntityId, spatial_sketch::SpatialSplitPlane,
};

pub(in crate::owner) const SPLIT_STATUS_PROMPT: &str = "Select portion of curve to split";
const SPLIT_INTERSECTION_TOL: f64 = 1e-3;

const ORIGIN_SPLIT_PLANES: [SpatialSplitPlane; 3] = [
    SpatialSplitPlane {
        origin: [0.0, 0.0, 0.0],
        normal: [0.0, 0.0, 1.0],
    },
    SpatialSplitPlane {
        origin: [0.0, 0.0, 0.0],
        normal: [1.0, 0.0, 0.0],
    },
    SpatialSplitPlane {
        origin: [0.0, 0.0, 0.0],
        normal: [0.0, 1.0, 0.0],
    },
];

#[derive(Default)]
pub(in crate::owner) struct SpatialSplitToolState {
    pub active: bool,
    pub highlighted_line: Option<(DocumentSketchId, SketchEntityId)>,
}

impl SpatialSplitToolState {
    pub(in crate::owner) fn reset_for_sketch(&mut self) {
        self.active = false;
        self.highlighted_line = None;
    }

    pub(in crate::owner) fn status_prompt(&self) -> Option<&'static str> {
        self.active.then_some(SPLIT_STATUS_PROMPT)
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
    pub(in crate::owner) fn start_spatial_split(&mut self) -> bool {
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
        st.split.active = true;
        true
    }

    pub(in crate::owner) fn pick_spatial_split(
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
            pick_trim_line(spatial, ray, tol)
        };
        let Some((line_id, hit_point)) = picked else {
            self.create_features
                .spatial_sketch
                .line
                .split
                .highlighted_line = None;
            return Ok(false);
        };
        self.create_features
            .spatial_sketch
            .line
            .split
            .highlighted_line = Some((sketch_id, line_id));
        let split_done = self
            .files
            .commands(document)
            .map_err(|cause| cause.to_string())?
            .run("Split 3D Sketch", |snapshot, ids| {
                let current = snapshot
                    .sketches
                    .spatial(sketch_id)
                    .ok_or_else(|| format!("3D sketch {sketch_id:?}: not found"))?
                    .clone();
                let Some(updated) = current.split_line_with_planes(
                    line_id,
                    hit_point,
                    &ORIGIN_SPLIT_PLANES,
                    SPLIT_INTERSECTION_TOL,
                    || {
                        ids.allocate_sketch_entity()
                            .map_err(|cause| cause.to_string())
                    },
                )?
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
        if split_done {
            self.create_features
                .spatial_sketch
                .line
                .split
                .highlighted_line = None;
            self.part_scenes.invalidate_presentation();
        }
        Ok(split_done)
    }
}
