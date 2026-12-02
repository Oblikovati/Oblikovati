// SPDX-License-Identifier: GPL-2.0-only
//! Interactive 3D Sketch Split tool for splitting curves at curve or plane intersections.
use super::trim::pick_trim_line;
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

impl_desktop_owner! {
    pub(in crate::owner) fn start_spatial_split(&mut self) -> bool {
        let st = self.reset_spatial_tool_state();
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
        let picked =
            self.query_spatial_sketch(document, sketch_id, |s| pick_trim_line(s, ray, tol))?;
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
        let split_done =
            self.try_update_spatial_sketch(document, sketch_id, "Split 3D Sketch", |current, ids| {
                current.split_line_with_planes(
                    line_id,
                    hit_point,
                    &ORIGIN_SPLIT_PLANES,
                    SPLIT_INTERSECTION_TOL,
                    || {
                        ids.allocate_sketch_entity()
                            .map_err(|cause| cause.to_string())
                    },
                )
            })?;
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
