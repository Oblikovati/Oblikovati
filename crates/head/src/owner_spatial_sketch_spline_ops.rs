// SPDX-License-Identifier: GPL-2.0-only
//! Interactive 3D Sketch Spline placement, commit, conversion, and polygon/handle picking.
use super::super::line::SpatialLineToolState;
use super::super::parallel::reset_constraint_tools;
use super::super::pick::{distance3, point_distance_to_segment, ray_distance_to_point};
use super::super::*;
use super::ActiveSpatialSplineHandle;
use oblikovati_gui::GuiSpatialLastCommand;
use oblikovati_model::{
    document_sketch::DocumentSketchId,
    sketch::SketchEntityId,
    spatial_sketch::{
        SpatialSketch, SpatialSketchCoincident, SpatialSketchControlVertexSpline,
        SpatialSketchPoint, SpatialSplineKind, sample_bspline_curve, sample_interpolation_spline,
    },
    theme::Rgba,
};
use oblikovati_viewport::ViewportDatumAxis;

const PREVIEW_WHITE: Rgba = Rgba {
    r: 0.92,
    g: 0.94,
    b: 0.98,
    a: 0.95,
};

pub(in crate::owner) fn handle_glyph_position(
    sketch: &SpatialSketch,
    handle: &ActiveSpatialSplineHandle,
) -> Option<[f64; 3]> {
    let ep = sketch.point(handle.endpoint_id)?.position;
    Some([
        ep[0] + handle.dir[0] * (handle.len * 0.5) + 0.55,
        ep[1] + handle.dir[1] * (handle.len * 0.5),
        ep[2] + handle.dir[2] * (handle.len * 0.5),
    ])
}

pub(in crate::owner) fn ray_hits_spline_handle(
    ray: [[f64; 3]; 2],
    sketch: &SpatialSketch,
    handles: &[ActiveSpatialSplineHandle],
    tol: f64,
) -> Option<(DocumentSketchId, SketchEntityId)> {
    handles.iter().find_map(|h| {
        if h.sketch_id != sketch.id() {
            return None;
        }
        let ep = sketch.point(h.endpoint_id)?.position;
        let tip = [
            ep[0] + h.dir[0] * h.len,
            ep[1] + h.dir[1] * h.len,
            ep[2] + h.dir[2] * h.len,
        ];
        super::super::owner_sweep::ray_hits_segment(ray, [ep, tip], tol)
            .then_some((h.sketch_id, h.endpoint_id))
    })
}

pub(in crate::owner) fn ray_hits_handle_constraint_glyph(
    ray: [[f64; 3]; 2],
    sketch: &SpatialSketch,
    handles: &[ActiveSpatialSplineHandle],
    show_constraints: bool,
    tol: f64,
) -> Option<(DocumentSketchId, SketchEntityId)> {
    if !show_constraints {
        return None;
    }
    handles.iter().find_map(|h| {
        if h.sketch_id != sketch.id() || h.axis_constraint.is_none() || h.hidden_constraint {
            return None;
        }
        let pos = handle_glyph_position(sketch, h)?;
        (ray_distance_to_point(ray, pos) <= tol.max(0.32)).then_some((h.sketch_id, h.endpoint_id))
    })
}

pub(in crate::owner) fn ray_hits_spline_polygon_segment(
    ray: [[f64; 3]; 2],
    sketch: &SpatialSketch,
    spline: &SpatialSketchControlVertexSpline,
    tol: f64,
) -> Option<(usize, [f64; 3])> {
    if !spline.polygon_visible {
        return None;
    }
    let positions = sketch.spline_control_positions(spline)?;
    for (idx, seg) in positions.windows(2).enumerate() {
        if super::super::owner_sweep::ray_hits_segment(ray, [seg[0], seg[1]], tol) {
            return Some((
                idx,
                [
                    (seg[0][0] + seg[1][0]) * 0.5,
                    (seg[0][1] + seg[1][1]) * 0.5,
                    (seg[0][2] + seg[1][2]) * 0.5,
                ],
            ));
        }
    }
    None
}

pub(in crate::owner) fn point_distance_to_spline(
    p: [f64; 3],
    sketch: &SpatialSketch,
    spline: &SpatialSketchControlVertexSpline,
) -> f64 {
    let Some(positions) = sketch.spline_control_positions(spline) else {
        return f64::INFINITY;
    };
    let pts = spline.sample_points(&positions, 32);
    pts.windows(2)
        .map(|seg| point_distance_to_segment(p, seg[0], seg[1]))
        .fold(f64::INFINITY, f64::min)
}

pub(in crate::owner) fn point_distance_to_spline_polygon(
    p: [f64; 3],
    sketch: &SpatialSketch,
    spline: &SpatialSketchControlVertexSpline,
) -> Option<(usize, f64)> {
    if !spline.polygon_visible {
        return None;
    }
    let positions = sketch.spline_control_positions(spline)?;
    positions
        .windows(2)
        .enumerate()
        .map(|(idx, seg)| (idx, point_distance_to_segment(p, seg[0], seg[1])))
        .min_by(|a, b| a.1.total_cmp(&b.1))
}

pub(in crate::owner) fn spline_dynamic_hud(st: &SpatialLineToolState) -> (bool, String) {
    if !st.spline.active || !st.dynamic_input_enabled || st.spline.points.is_empty() {
        return (false, String::new());
    }
    let Some(&(last, _, _)) = st.spline.points.last() else {
        return (false, String::new());
    };
    let mut dist_cm = st
        .hover_point
        .map(|hover| distance3(last, hover))
        .unwrap_or(0.0);
    if dist_cm < 1e-4 && st.spline.points.len() >= 2 {
        let prev = st.spline.points[st.spline.points.len() - 2].0;
        dist_cm = distance3(prev, last);
    }
    let dist_mm = dist_cm * 10.0;
    (true, format!("{dist_mm:.3} mm"))
}

pub(in crate::owner) fn append_spline_placement_preview(
    axes: &mut Vec<ViewportDatumAxis>,
    state: &SpatialLineToolState,
) {
    if !state.spline.active {
        return;
    }
    let mut pts: Vec<[f64; 3]> = state.spline.points.iter().map(|&(p, _, _)| p).collect();
    if let Some(hover) = state.hover_point
        && pts.last().is_none_or(|&last| distance3(last, hover) > 1e-4)
    {
        pts.push(hover);
    }
    if pts.len() < 2 {
        return;
    }
    let sampled = if state.spline.interpolation {
        sample_interpolation_spline(&pts, 24)
    } else {
        sample_bspline_curve(&pts, 24)
    };
    for seg in sampled.windows(2) {
        let item = ViewportDatumAxis {
            endpoints: [seg[0], seg[1]],
            color: PREVIEW_WHITE,
            width: 2.0,
            selected: false,
        };
        if item.validate().is_ok() {
            axes.push(item);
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
    pub(in crate::owner) fn dispatch_spatial_spline_action(
        &mut self,
        document: u64,
        sketch_id: DocumentSketchId,
        action: &oblikovati_gui::GuiSpatialSketchAction,
    ) -> Option<Result<bool, String>> {
        use oblikovati_gui::GuiSpatialSketchAction as A;
        match action {
            A::StartSpline | A::RepeatControlVertexSpline => {
                Some(Ok(self.start_spatial_spline(false)))
            }
            A::StartInterpolationSpline => Some(Ok(self.start_spatial_spline(true))),
            A::CompleteSpline => Some(self.complete_spatial_spline(document, sketch_id)),
            A::ConvertSelectedSpline => Some(self.convert_selected_spline(document)),
            A::InsertSplineVertex => Some(self.insert_selected_spline_vertex(document)),
            _ => None,
        }
    }

    pub(in crate::owner) fn start_spatial_spline(&mut self, interpolation: bool) -> bool {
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
        st.clear_pending_input();
        st.selected_line = None;
        st.reposition_preview = false;
        st.selected_constraint = None;
        st.coincident_error = false;
        st.candidates.clear();
        st.pick_cue = None;
        st.spline.clear_selection();
        st.spline.active = true;
        st.spline.interpolation = interpolation;
        st.spline.points.clear();
        st.last_command_was_line = false;
        st.arc.last_command = if interpolation {
            GuiSpatialLastCommand::InterpolationSpline
        } else {
            GuiSpatialLastCommand::ControlVertexSpline
        };
        true
    }

    pub(in crate::owner) fn place_spatial_spline_point(
        &mut self,
        resolved: &super::super::pick::ResolvedLinePick,
    ) -> bool {
        let st = &mut self.create_features.spatial_sketch.line;
        if st
            .spline
            .points
            .last()
            .is_some_and(|&(last, _, _)| distance3(last, resolved.position) < 1e-4)
        {
            return true;
        }
        st.spline.points.push((
            resolved.position,
            resolved.existing_point,
            resolved.external_sketch_point,
        ));
        st.triad_origin = resolved.position;
        if let Some(cue) = &resolved.pick_cue {
            st.pick_cue = Some(cue.clone());
        }
        true
    }

    pub(in crate::owner) fn complete_spatial_spline(
        &mut self,
        document: u64,
        sketch_id: DocumentSketchId,
    ) -> Result<bool, String> {
        let st = &mut self.create_features.spatial_sketch.line;
        if !st.spline.active {
            return Ok(false);
        }
        let placed = std::mem::take(&mut st.spline.points);
        let interpolation = st.spline.interpolation;
        st.spline.active = false;
        st.pick_cue = None;
        if placed.len() < 3 {
            return Ok(true);
        }
        let kind = if interpolation {
            SpatialSplineKind::Interpolation
        } else {
            SpatialSplineKind::ControlVertex
        };
        let label = if interpolation {
            "Interpolation Spline"
        } else {
            "Control Vertex Spline"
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
                let mut points = current.points().to_vec();
                let mut splines = current.splines().to_vec();
                let mut constraints = current.constraints().to_vec();
                let mut control_vertices = Vec::with_capacity(placed.len());
                for (pos, existing, external) in placed {
                    let pt_id = match existing {
                        Some(id) if points.iter().any(|p| p.id == id) => id,
                        _ => {
                            let id = ids
                                .allocate_sketch_entity()
                                .map_err(|cause| cause.to_string())?;
                            points.push(SpatialSketchPoint { id, position: pos });
                            id
                        }
                    };
                    control_vertices.push(pt_id);
                    if let Some((ext_sketch, ext_pt)) = external {
                        let cid = ids
                            .allocate_sketch_entity()
                            .map_err(|cause| cause.to_string())?;
                        constraints.push(SpatialSketchCoincident {
                            id: cid,
                            point: pt_id,
                            curve: ext_pt,
                            hidden: false,
                            external_sketch: Some(ext_sketch),
                        });
                    }
                }
                let spline_id = ids
                    .allocate_sketch_entity()
                    .map_err(|cause| cause.to_string())?;
                splines.push(SpatialSketchControlVertexSpline {
                    id: spline_id,
                    control_vertices,
                    construction: false,
                    polygon_visible: !interpolation,
                    kind,
                });
                let updated =
                    current.with_splines_points_and_constraints(points, splines, constraints)?;
                snapshot
                    .sketches
                    .replace_spatial(updated)
                    .map_err(|cause| cause.to_string())
            })
            .map_err(|cause| cause.to_string())?;
        self.part_scenes.invalidate_presentation();
        Ok(true)
    }

    pub(in crate::owner) fn convert_selected_spline(
        &mut self,
        document: u64,
    ) -> Result<bool, String> {
        let Some((sketch_id, spline_id)) = self
            .create_features
            .spatial_sketch
            .line
            .spline
            .selected_spline
        else {
            return Ok(false);
        };
        self.files
            .commands(document)
            .map_err(|cause| cause.to_string())?
            .run("Convert Spline", |snapshot, _| {
                let current = snapshot
                    .sketches
                    .spatial(sketch_id)
                    .ok_or_else(|| format!("3D sketch {sketch_id:?}: not found"))?
                    .clone();
                let points = current.points().to_vec();
                let mut splines = current.splines().to_vec();
                if let Some(slot) = splines.iter_mut().find(|s| s.id == spline_id) {
                    slot.kind = match slot.kind {
                        SpatialSplineKind::ControlVertex => {
                            slot.polygon_visible = false;
                            SpatialSplineKind::Interpolation
                        }
                        SpatialSplineKind::Interpolation => {
                            slot.polygon_visible = true;
                            SpatialSplineKind::ControlVertex
                        }
                    };
                }
                let updated = current.with_splines_and_points(points, splines)?;
                snapshot
                    .sketches
                    .replace_spatial(updated)
                    .map_err(|cause| cause.to_string())
            })
            .map_err(|cause| cause.to_string())?;
        self.part_scenes.invalidate_presentation();
        Ok(true)
    }

    pub(in crate::owner) fn insert_selected_spline_vertex(
        &mut self,
        document: u64,
    ) -> Result<bool, String> {
        let st = &self.create_features.spatial_sketch.line.spline;
        let target = st
            .selected_polygon_segment
            .map(|(sk, sp, idx)| (sk, sp, Some(idx)))
            .or_else(|| st.selected_spline.map(|(sk, sp)| (sk, sp, None)));
        let Some((sketch_id, spline_id, seg_idx)) = target else {
            return Ok(false);
        };
        self.files
            .commands(document)
            .map_err(|cause| cause.to_string())?
            .run("Insert Vertex", |snapshot, ids| {
                let current = snapshot
                    .sketches
                    .spatial(sketch_id)
                    .ok_or_else(|| format!("3D sketch {sketch_id:?}: not found"))?
                    .clone();
                let mut points = current.points().to_vec();
                let mut splines = current.splines().to_vec();
                if let Some(slot) = splines.iter_mut().find(|s| s.id == spline_id)
                    && slot.control_vertices.len() >= 2
                {
                    let idx = seg_idx
                        .unwrap_or(slot.control_vertices.len() / 2 - 1)
                        .min(slot.control_vertices.len() - 2);
                    let a = current
                        .point(slot.control_vertices[idx])
                        .map(|p| p.position)
                        .ok_or_else(|| "missing spline vertex".to_owned())?;
                    let b = current
                        .point(slot.control_vertices[idx + 1])
                        .map(|p| p.position)
                        .ok_or_else(|| "missing spline vertex".to_owned())?;
                    let mid = [
                        (a[0] + b[0]) * 0.5,
                        (a[1] + b[1]) * 0.5,
                        (a[2] + b[2]) * 0.5,
                    ];
                    let new_id = ids
                        .allocate_sketch_entity()
                        .map_err(|cause| cause.to_string())?;
                    points.push(SpatialSketchPoint {
                        id: new_id,
                        position: mid,
                    });
                    slot.control_vertices.insert(idx + 1, new_id);
                }
                let updated = current.with_splines_and_points(points, splines)?;
                snapshot
                    .sketches
                    .replace_spatial(updated)
                    .map_err(|cause| cause.to_string())
            })
            .map_err(|cause| cause.to_string())?;
        self.part_scenes.invalidate_presentation();
        Ok(true)
    }
}
