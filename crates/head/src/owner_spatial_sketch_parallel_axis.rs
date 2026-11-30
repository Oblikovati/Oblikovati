// SPDX-License-Identifier: GPL-2.0-only
//! Apply 3D Sketch axis/plane-parallel constraints to lines and spline endpoint handles.
use super::super::line::SpatialLineToolState;
use super::super::spline::ActiveSpatialSplineHandle;
use super::super::*;
use oblikovati_gui::GuiOriginPlaneKind;
use oblikovati_model::{
    document_sketch::DocumentSketchId,
    sketch::SketchEntityId,
    spatial_sketch::{
        SpatialAxis, SpatialSketch, SpatialSketchAxisConstraint, align_segment_parallel_to_axis,
    },
    theme::Rgba,
};
use oblikovati_viewport::{ViewportDatumAxis, ViewportDatumPlane};

const PARALLEL_PLANE_FILL: Rgba = Rgba {
    r: 0.18,
    g: 0.80,
    b: 0.34,
    a: 0.28,
};
const PARALLEL_PLANE_BORDER: Rgba = Rgba {
    r: 0.20,
    g: 0.90,
    b: 0.38,
    a: 0.85,
};

const HANDLE_TEAL: Rgba = Rgba {
    r: 0.18,
    g: 0.83,
    b: 0.75,
    a: 1.0,
};

impl<
    O: TransactionObserver,
    W: WorkspaceObserver,
    F: DocumentFiles,
    G: GuidSource,
    R: DocumentObserverFactory<Observer = O> + HeadInvalidation,
    S: DispatchWakeup,
> DesktopOwner<O, W, F, G, R, S>
{
    pub(super) fn apply_spatial_parallel_axis(
        &mut self,
        document: u64,
        sketch_id: DocumentSketchId,
        line_id: SketchEntityId,
        axis: SpatialAxis,
    ) -> Result<(), String> {
        self.files
            .commands(document)
            .map_err(|cause| cause.to_string())?
            .run("3D Parallel Axis", |snapshot, ids| {
                let current = snapshot
                    .sketches
                    .spatial(sketch_id)
                    .ok_or_else(|| format!("3D sketch {sketch_id:?}: not found"))?
                    .clone();
                let mov_line = current
                    .line(line_id)
                    .ok_or_else(|| format!("line {line_id:?}: not found"))?;
                let (mov_a, mov_b) = current
                    .line_endpoints(mov_line)
                    .ok_or_else(|| format!("line {line_id:?}: missing endpoints"))?;
                let (new_a, new_b) = align_segment_parallel_to_axis(mov_a, mov_b, axis)?;
                let mut points = current.points().to_vec();
                if let Some(slot) = points.iter_mut().find(|p| p.id == mov_line.endpoints[0]) {
                    slot.position = new_a;
                }
                if let Some(slot) = points.iter_mut().find(|p| p.id == mov_line.endpoints[1]) {
                    slot.position = new_b;
                }
                let mut axes = current.axis_constraints().to_vec();
                if !axes.iter().any(|c| c.line == line_id && c.axis == axis) {
                    let cid = ids
                        .allocate_sketch_entity()
                        .map_err(|cause| cause.to_string())?;
                    axes.push(SpatialSketchAxisConstraint {
                        id: cid,
                        line: line_id,
                        axis,
                        hidden: false,
                    });
                }
                let updated = current.with_points_and_axis_constraints(points, axes)?;
                snapshot
                    .sketches
                    .replace_spatial(updated)
                    .map_err(|cause| cause.to_string())
            })
            .map_err(|cause| cause.to_string())?;
        self.create_features
            .spatial_sketch
            .line
            .parallel
            .highlighted_plane = match axis {
            SpatialAxis::Xy => Some(GuiOriginPlaneKind::Xy),
            SpatialAxis::Xz => Some(GuiOriginPlaneKind::Xz),
            SpatialAxis::Yz => Some(GuiOriginPlaneKind::Yz),
            SpatialAxis::X | SpatialAxis::Y | SpatialAxis::Z => None,
        };
        self.part_scenes.invalidate_presentation();
        Ok(())
    }

    pub(in crate::owner) fn activate_selected_spline_handle(
        &mut self,
        document: u64,
    ) -> Result<bool, String> {
        let Some((sketch_id, endpoint_id)) =
            self.create_features.spatial_sketch.line.arc.selected_point
        else {
            return Ok(false);
        };
        let handle = {
            let session = self
                .files
                .workspace()
                .session(document)
                .map_err(|cause| cause.to_string())?;
            let Some(sketch) = session.snapshot().sketches.spatial(sketch_id) else {
                return Ok(false);
            };
            sketch.splines().iter().find_map(|sp| {
                let first = *sp.control_vertices.first()?;
                let last = *sp.control_vertices.last()?;
                let adj = if first == endpoint_id {
                    *sp.control_vertices.get(1)?
                } else if last == endpoint_id {
                    *sp.control_vertices
                        .get(sp.control_vertices.len().checked_sub(2)?)?
                } else {
                    return None;
                };
                let ep = sketch.point(endpoint_id)?.position;
                let ap = sketch.point(adj)?.position;
                let d = [ap[0] - ep[0], ap[1] - ep[1], ap[2] - ep[2]];
                let norm = (d[0] * d[0] + d[1] * d[1] + d[2] * d[2]).sqrt();
                let dir = if norm > 1e-9 {
                    [d[0] / norm, d[1] / norm, d[2] / norm]
                } else {
                    [1.0, 0.0, 0.0]
                };
                Some(ActiveSpatialSplineHandle {
                    sketch_id,
                    endpoint_id,
                    adjacent_id: adj,
                    dir,
                    len: 1.4,
                    axis_constraint: None,
                    hidden_constraint: false,
                })
            })
        };
        let Some(handle) = handle else {
            return Ok(false);
        };
        let handles = &mut self
            .create_features
            .spatial_sketch
            .line
            .spline
            .active_handles;
        if !handles
            .iter()
            .any(|h| h.sketch_id == sketch_id && h.endpoint_id == endpoint_id)
        {
            handles.push(handle);
        }
        self.part_scenes.invalidate_presentation();
        Ok(true)
    }

    pub(super) fn pick_and_apply_spatial_spline_handle(
        &mut self,
        document: u64,
        sketch_id: DocumentSketchId,
        ray: [[f64; 3]; 2],
        tol: f64,
        axis: SpatialAxis,
    ) -> Result<bool, String> {
        let hit = {
            let session = self
                .files
                .workspace()
                .session(document)
                .map_err(|cause| cause.to_string())?;
            let Some(sketch) = session.snapshot().sketches.spatial(sketch_id) else {
                return Ok(false);
            };
            self.create_features
                .spatial_sketch
                .line
                .spline
                .active_handles
                .iter()
                .enumerate()
                .find_map(|(idx, h)| {
                    if h.sketch_id != sketch_id {
                        return None;
                    }
                    let seg = handle_segment(sketch, h)?;
                    super::super::owner_sweep::ray_hits_segment(ray, [seg.0, seg.1], tol)
                        .then_some((idx, h.endpoint_id, h.adjacent_id, seg))
                })
        };
        let Some((idx, endpoint_id, adjacent_id, (ep, tip))) = hit else {
            return Ok(false);
        };
        let (aligned_a, aligned_b) = align_segment_parallel_to_axis(ep, tip, axis)?;
        let d = [
            aligned_b[0] - aligned_a[0],
            aligned_b[1] - aligned_a[1],
            aligned_b[2] - aligned_a[2],
        ];
        let norm = (d[0] * d[0] + d[1] * d[1] + d[2] * d[2]).sqrt();
        if norm <= 1e-9 {
            return Ok(false);
        }
        let new_dir = [d[0] / norm, d[1] / norm, d[2] / norm];
        self.files
            .commands(document)
            .map_err(|cause| cause.to_string())?
            .run("3D Parallel Axis", |snapshot, _| {
                let current = snapshot
                    .sketches
                    .spatial(sketch_id)
                    .ok_or_else(|| format!("3D sketch {sketch_id:?}: not found"))?
                    .clone();
                let mut points = current.points().to_vec();
                let ep_pos = points
                    .iter()
                    .find(|p| p.id == endpoint_id)
                    .map(|p| p.position)
                    .ok_or_else(|| format!("endpoint {endpoint_id:?}: not found"))?;
                if let Some(adj) = points.iter_mut().find(|p| p.id == adjacent_id) {
                    let ad = [
                        adj.position[0] - ep_pos[0],
                        adj.position[1] - ep_pos[1],
                        adj.position[2] - ep_pos[2],
                    ];
                    let dist = (ad[0] * ad[0] + ad[1] * ad[1] + ad[2] * ad[2])
                        .sqrt()
                        .max(1.0);
                    adj.position = [
                        ep_pos[0] + new_dir[0] * dist,
                        ep_pos[1] + new_dir[1] * dist,
                        ep_pos[2] + new_dir[2] * dist,
                    ];
                }
                let splines = current.splines().to_vec();
                let updated = current.with_splines_and_points(points, splines)?;
                snapshot
                    .sketches
                    .replace_spatial(updated)
                    .map_err(|cause| cause.to_string())
            })
            .map_err(|cause| cause.to_string())?;
        if let Some(h) = self
            .create_features
            .spatial_sketch
            .line
            .spline
            .active_handles
            .get_mut(idx)
        {
            h.dir = new_dir;
            h.axis_constraint = Some(axis);
        }
        self.part_scenes.invalidate_presentation();
        Ok(true)
    }
}

pub(in crate::owner) fn handle_segment(
    sketch: &SpatialSketch,
    handle: &ActiveSpatialSplineHandle,
) -> Option<([f64; 3], [f64; 3])> {
    let ep = sketch.point(handle.endpoint_id)?.position;
    let tip = [
        ep[0] + handle.dir[0] * handle.len,
        ep[1] + handle.dir[1] * handle.len,
        ep[2] + handle.dir[2] * handle.len,
    ];
    Some((ep, tip))
}

const HANDLE_SELECTED_BLUE: Rgba = Rgba {
    r: 0.20,
    g: 0.55,
    b: 1.0,
    a: 1.0,
};
const HANDLE_HOVER_GREEN: Rgba = Rgba {
    r: 0.15,
    g: 0.85,
    b: 0.25,
    a: 1.0,
};

pub(in crate::owner) fn append_spline_handle_overlays(
    axes: &mut Vec<ViewportDatumAxis>,
    sketch: &SpatialSketch,
    state: &SpatialLineToolState,
) {
    for handle in &state.spline.active_handles {
        if handle.sketch_id != sketch.id() {
            continue;
        }
        let Some((ep, tip)) = handle_segment(sketch, handle) else {
            continue;
        };
        let key = (sketch.id(), handle.endpoint_id);
        let sel = state.spline.selected_handle == Some(key)
            || state.spline.selected_handle_constraint == Some(key);
        let hov = !sel && state.spline.hovered_handle_constraint == Some(key);
        let color = if sel {
            HANDLE_SELECTED_BLUE
        } else if hov {
            HANDLE_HOVER_GREEN
        } else {
            HANDLE_TEAL
        };
        let seg = ViewportDatumAxis {
            endpoints: [ep, tip],
            color: color.clone(),
            width: if sel || hov { 2.6 } else { 2.2 },
            selected: sel,
        };
        if seg.validate().is_ok() {
            axes.push(seg);
        }
        if (sel || hov)
            && let Some(axis) = handle.axis_constraint
        {
            let dir = axis.unit();
            let ext = 3.5;
            let p0 = [
                ep[0] - dir[0] * ext,
                ep[1] - dir[1] * ext,
                ep[2] - dir[2] * ext,
            ];
            let p1 = [
                ep[0] + dir[0] * ext,
                ep[1] + dir[1] * ext,
                ep[2] + dir[2] * ext,
            ];
            let ref_line = ViewportDatumAxis {
                endpoints: [p0, p1],
                color,
                width: 1.8,
                selected: sel,
            };
            if ref_line.validate().is_ok() {
                axes.push(ref_line);
            }
        }
    }
}

pub(in crate::owner) fn append_parallel_plane_overlay(
    planes: &mut Vec<ViewportDatumPlane>,
    state: &SpatialLineToolState,
) {
    if !state.parallel.active {
        return;
    }
    let Some(plane_kind) = state.parallel.highlighted_plane else {
        return;
    };
    let (u, v) = match plane_kind {
        GuiOriginPlaneKind::Xy => ([1.0, 0.0, 0.0], [0.0, 1.0, 0.0]),
        GuiOriginPlaneKind::Xz => ([1.0, 0.0, 0.0], [0.0, 0.0, 1.0]),
        GuiOriginPlaneKind::Yz => ([0.0, 1.0, 0.0], [0.0, 0.0, 1.0]),
    };
    let span = 12.0;
    let corner = |su: f64, sv: f64| -> [f64; 3] {
        [
            (u[0] * su + v[0] * sv) * span,
            (u[1] * su + v[1] * sv) * span,
            (u[2] * su + v[2] * sv) * span,
        ]
    };
    let datum = ViewportDatumPlane {
        corners: [
            corner(-1.0, -1.0),
            corner(1.0, -1.0),
            corner(1.0, 1.0),
            corner(-1.0, 1.0),
        ],
        fill: PARALLEL_PLANE_FILL,
        border: PARALLEL_PLANE_BORDER,
    };
    if datum.validate().is_ok() {
        planes.push(datum);
    }
}
