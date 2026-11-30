// SPDX-License-Identifier: GPL-2.0-only
//! 3D Sketch control-vertex spline state, picking, overlays, and Construction format toggling.
use super::line::SpatialLineToolState;
use super::*;
use oblikovati_model::{
    document_sketch::DocumentSketchId,
    sketch::SketchEntityId,
    spatial_sketch::{SpatialSketch, SpatialSketchControlVertexSpline},
    theme::Rgba,
};
use oblikovati_viewport::ViewportDatumAxis;
use std::collections::BTreeSet;

pub(in crate::owner) const CONSTRUCTION_CYAN: Rgba = Rgba {
    r: 0.15,
    g: 0.85,
    b: 0.95,
    a: 1.0,
};
const LINE_PURPLE: Rgba = Rgba {
    r: 0.68,
    g: 0.32,
    b: 0.92,
    a: 1.0,
};
const LINE_SELECTED_BLUE: Rgba = Rgba {
    r: 0.20,
    g: 0.55,
    b: 1.0,
    a: 1.0,
};
const SPLINE_CANCELED_GREEN: Rgba = Rgba {
    r: 0.15,
    g: 0.85,
    b: 0.25,
    a: 1.0,
};
const CONTROL_POLYGON_COLOR: Rgba = Rgba {
    r: 0.74,
    g: 0.74,
    b: 0.78,
    a: 0.85,
};
const CURVATURE_GOLD: Rgba = Rgba {
    r: 0.95,
    g: 0.82,
    b: 0.20,
    a: 1.0,
};

/// An activated 3D spline endpoint tangent handle with optional axis-parallel constraint.
#[derive(Clone, Debug)]
pub(in crate::owner) struct ActiveSpatialSplineHandle {
    pub sketch_id: DocumentSketchId,
    pub endpoint_id: SketchEntityId,
    pub adjacent_id: SketchEntityId,
    pub dir: [f64; 3],
    pub len: f64,
    pub axis_constraint: Option<oblikovati_model::spatial_sketch::SpatialAxis>,
}

/// Active 3D Sketch control-vertex spline selection and construction-toggle presentation state.
#[derive(Default)]
pub(in crate::owner) struct SpatialSplineToolState {
    pub selected_spline: Option<(DocumentSketchId, SketchEntityId)>,
    pub curvature_splines: BTreeSet<(u64, u64)>,
    pub construction_just_enabled: bool,
    pub active_handles: Vec<ActiveSpatialSplineHandle>,
}

impl SpatialSplineToolState {
    pub(in crate::owner) fn reset_for_sketch(&mut self) {
        self.selected_spline = None;
        self.construction_just_enabled = false;
        self.active_handles.clear();
    }

    pub(in crate::owner) fn clear_selection(&mut self) {
        self.selected_spline = None;
        self.construction_just_enabled = false;
    }
}

pub(in crate::owner) struct SplineGuiFields {
    pub selected_line_construction: bool,
    pub selected_spline: Option<(DocumentSketchId, SketchEntityId)>,
    pub selected_spline_construction: bool,
    pub selected_spline_curvature: bool,
    pub selected_spline_polygon_visible: bool,
    pub selected_point_spline_polygon_visible: Option<bool>,
}

pub(in crate::owner) fn spline_gui_fields(
    st: &SpatialLineToolState,
    spatial_snap: Option<&SpatialSketch>,
) -> SplineGuiFields {
    let selected_line_construction = st
        .selected_line
        .and_then(|(_, lid)| {
            spatial_snap
                .and_then(|s| s.line(lid))
                .map(|l| l.construction)
        })
        .unwrap_or(false);
    let selected_spline = st.spline.selected_spline;
    let spline_ref = selected_spline.and_then(|(_, sid)| spatial_snap.and_then(|s| s.spline(sid)));
    let selected_spline_construction = spline_ref.is_some_and(|s| s.construction);
    let selected_spline_polygon_visible = spline_ref.is_some_and(|s| s.polygon_visible);
    let selected_spline_curvature =
        selected_spline.is_some_and(|(sk, sp)| st.spline.curvature_splines.contains(&(sk.0, sp.0)));
    let selected_point_spline_polygon_visible = st.arc.selected_point.and_then(|(_, pid)| {
        spatial_snap.and_then(|s| {
            s.splines()
                .iter()
                .find(|sp| sp.control_vertices.contains(&pid))
                .map(|sp| sp.polygon_visible)
        })
    });
    SplineGuiFields {
        selected_line_construction,
        selected_spline,
        selected_spline_construction,
        selected_spline_curvature,
        selected_spline_polygon_visible,
        selected_point_spline_polygon_visible,
    }
}

pub(in crate::owner) fn ray_hits_spline(
    ray: [[f64; 3]; 2],
    sketch: &SpatialSketch,
    spline: &SpatialSketchControlVertexSpline,
    tol: f64,
) -> Option<[f64; 3]> {
    let positions = sketch.spline_control_positions(spline)?;
    let pts = spline.sample_points(&positions, 32);
    for seg in pts.windows(2) {
        if super::owner_sweep::ray_hits_segment(ray, [seg[0], seg[1]], tol) {
            return Some([
                (seg[0][0] + seg[1][0]) * 0.5,
                (seg[0][1] + seg[1][1]) * 0.5,
                (seg[0][2] + seg[1][2]) * 0.5,
            ]);
        }
    }
    None
}

pub(in crate::owner) fn append_dashed_segment(
    axes: &mut Vec<ViewportDatumAxis>,
    a: [f64; 3],
    b: [f64; 3],
    color: Rgba,
    width: f32,
    selected: bool,
) {
    const DASH_SUBDIVISIONS: usize = 12;
    for idx in (0..DASH_SUBDIVISIONS).step_by(2) {
        let t0 = idx as f64 / DASH_SUBDIVISIONS as f64;
        let t1 = (idx + 1) as f64 / DASH_SUBDIVISIONS as f64;
        let p0 = [
            a[0] + (b[0] - a[0]) * t0,
            a[1] + (b[1] - a[1]) * t0,
            a[2] + (b[2] - a[2]) * t0,
        ];
        let p1 = [
            a[0] + (b[0] - a[0]) * t1,
            a[1] + (b[1] - a[1]) * t1,
            a[2] + (b[2] - a[2]) * t1,
        ];
        axes.push(ViewportDatumAxis {
            endpoints: [p0, p1],
            color: color.clone(),
            width,
            selected,
        });
    }
}

pub(in crate::owner) fn append_spatial_splines(
    axes: &mut Vec<ViewportDatumAxis>,
    sketch: &SpatialSketch,
    state: &SpatialLineToolState,
) {
    for spline in sketch.splines() {
        let Some(positions) = sketch.spline_control_positions(spline) else {
            continue;
        };
        let key = (sketch.id(), spline.id);
        let tangent_blue =
            super::tangent::is_spline_highlighted_blue_by_tangent(sketch, spline.id, state);
        let tangent_green =
            super::tangent::is_spline_highlighted_green_by_tangent(sketch, spline.id, state);
        let selected = state.spline.selected_spline == Some(key) || tangent_blue;
        let color = if selected && !(spline.construction && state.spline.construction_just_enabled)
        {
            LINE_SELECTED_BLUE
        } else if tangent_green {
            SPLINE_CANCELED_GREEN
        } else if spline.construction {
            CONSTRUCTION_CYAN
        } else {
            LINE_PURPLE
        };
        let width = if selected || tangent_green { 2.6 } else { 2.0 };
        let pts = spline.sample_points(&positions, 32);
        for (idx, seg) in pts.windows(2).enumerate() {
            if spline.construction && idx % 2 == 1 {
                continue;
            }
            axes.push(ViewportDatumAxis {
                endpoints: [seg[0], seg[1]],
                color: color.clone(),
                width,
                selected,
            });
        }
        if state
            .spline
            .curvature_splines
            .contains(&(sketch.id().0, spline.id.0))
        {
            for pt in pts.iter().step_by(4) {
                axes.push(ViewportDatumAxis {
                    endpoints: [*pt, [pt[0], pt[1] + 0.25, pt[2]]],
                    color: CURVATURE_GOLD,
                    width: 1.4,
                    selected: false,
                });
            }
        }
        if spline.polygon_visible {
            for seg in positions.windows(2) {
                axes.push(ViewportDatumAxis {
                    endpoints: [seg[0], seg[1]],
                    color: CONTROL_POLYGON_COLOR,
                    width: 1.2,
                    selected: false,
                });
            }
            for (&pt_id, &pos) in spline.control_vertices.iter().zip(&positions) {
                let pt_sel = state.arc.selected_point == Some((sketch.id(), pt_id));
                let pt_color = if pt_sel {
                    LINE_SELECTED_BLUE
                } else {
                    LINE_PURPLE
                };
                for axis in 0..3 {
                    let mut p0 = pos;
                    let mut p1 = pos;
                    p0[axis] -= 0.14;
                    p1[axis] += 0.14;
                    axes.push(ViewportDatumAxis {
                        endpoints: [p0, p1],
                        color: pt_color.clone(),
                        width: 2.0,
                        selected: pt_sel,
                    });
                }
            }
        }
    }
    super::parallel::append_spline_handle_overlays(axes, sketch, state);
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
    pub(in crate::owner) fn toggle_spatial_construction(
        &mut self,
        document: u64,
    ) -> Result<bool, String> {
        let st = &self.create_features.spatial_sketch.line;
        if let Some((sketch_id, curve_id)) = st.equation_curve.selected_curve {
            return self.toggle_equation_curve_construction(document, sketch_id, curve_id);
        }
        if let Some((sketch_id, line_id)) = st.selected_line {
            let now_construction = self
                .files
                .commands(document)
                .map_err(|cause| cause.to_string())?
                .run("Construction", |snapshot, _| {
                    let current = snapshot
                        .sketches
                        .spatial(sketch_id)
                        .ok_or_else(|| format!("3D sketch {sketch_id:?}: not found"))?
                        .clone();
                    let points = current.points().to_vec();
                    let mut lines = current.lines().to_vec();
                    let constraints = current.constraints().to_vec();
                    let annotations = current.length_annotations().to_vec();
                    let mut flag = false;
                    if let Some(slot) = lines.iter_mut().find(|l| l.id == line_id) {
                        slot.construction = !slot.construction;
                        flag = slot.construction;
                    }
                    let updated = current.with_lines_and_constraints(
                        points,
                        lines,
                        constraints,
                        annotations,
                    )?;
                    snapshot
                        .sketches
                        .replace_spatial(updated)
                        .map_err(|cause| cause.to_string())?;
                    Ok::<_, String>(flag)
                })
                .map_err(|cause| cause.to_string())?;
            self.create_features
                .spatial_sketch
                .line
                .spline
                .construction_just_enabled = now_construction;
            self.part_scenes.invalidate_presentation();
            return Ok(true);
        }
        if let Some((sketch_id, arc_id)) = st.arc.selected_arc {
            let now_construction = self
                .files
                .commands(document)
                .map_err(|cause| cause.to_string())?
                .run("Construction", |snapshot, _| {
                    let current = snapshot
                        .sketches
                        .spatial(sketch_id)
                        .ok_or_else(|| format!("3D sketch {sketch_id:?}: not found"))?
                        .clone();
                    let points = current.points().to_vec();
                    let mut arcs = current.arcs().to_vec();
                    let center_points = current.center_points().to_vec();
                    let mut flag = false;
                    if let Some(slot) = arcs.iter_mut().find(|a| a.id == arc_id) {
                        slot.construction = !slot.construction;
                        flag = slot.construction;
                    }
                    let updated = current.with_arcs_and_points(points, arcs, center_points)?;
                    snapshot
                        .sketches
                        .replace_spatial(updated)
                        .map_err(|cause| cause.to_string())?;
                    Ok::<_, String>(flag)
                })
                .map_err(|cause| cause.to_string())?;
            self.create_features
                .spatial_sketch
                .line
                .spline
                .construction_just_enabled = now_construction;
            self.part_scenes.invalidate_presentation();
            return Ok(true);
        }
        if let Some((sketch_id, spline_id)) = st.spline.selected_spline {
            let now_construction = self
                .files
                .commands(document)
                .map_err(|cause| cause.to_string())?
                .run("Construction", |snapshot, _| {
                    let current = snapshot
                        .sketches
                        .spatial(sketch_id)
                        .ok_or_else(|| format!("3D sketch {sketch_id:?}: not found"))?
                        .clone();
                    let points = current.points().to_vec();
                    let mut splines = current.splines().to_vec();
                    let mut flag = false;
                    if let Some(slot) = splines.iter_mut().find(|s| s.id == spline_id) {
                        slot.construction = !slot.construction;
                        flag = slot.construction;
                    }
                    let updated = current.with_splines_and_points(points, splines)?;
                    snapshot
                        .sketches
                        .replace_spatial(updated)
                        .map_err(|cause| cause.to_string())?;
                    Ok::<_, String>(flag)
                })
                .map_err(|cause| cause.to_string())?;
            self.create_features
                .spatial_sketch
                .line
                .spline
                .construction_just_enabled = now_construction;
            self.part_scenes.invalidate_presentation();
            return Ok(true);
        }
        Ok(false)
    }

    pub(in crate::owner) fn toggle_selected_spline_curvature(&mut self) -> bool {
        let Some((sid, spid)) = self
            .create_features
            .spatial_sketch
            .line
            .spline
            .selected_spline
        else {
            return false;
        };
        let key = (sid.0, spid.0);
        let set = &mut self
            .create_features
            .spatial_sketch
            .line
            .spline
            .curvature_splines;
        if !set.remove(&key) {
            set.insert(key);
        }
        true
    }

    pub(in crate::owner) fn toggle_selected_spline_polygon_visibility(
        &mut self,
        document: u64,
    ) -> Result<bool, String> {
        let st = &self.create_features.spatial_sketch.line;
        let target = st.spline.selected_spline.or_else(|| {
            let (sketch_id, pt_id) = st.arc.selected_point?;
            let session = self.files.workspace().session(document).ok()?;
            let spatial = session.snapshot().sketches.spatial(sketch_id)?;
            spatial
                .splines()
                .iter()
                .find(|s| s.control_vertices.contains(&pt_id))
                .map(|s| (sketch_id, s.id))
        });
        let Some((sketch_id, spline_id)) = target else {
            return Ok(false);
        };
        self.files
            .commands(document)
            .map_err(|cause| cause.to_string())?
            .run("Polygon Visibility", |snapshot, _| {
                let current = snapshot
                    .sketches
                    .spatial(sketch_id)
                    .ok_or_else(|| format!("3D sketch {sketch_id:?}: not found"))?
                    .clone();
                let points = current.points().to_vec();
                let mut splines = current.splines().to_vec();
                if let Some(slot) = splines.iter_mut().find(|s| s.id == spline_id) {
                    slot.polygon_visible = !slot.polygon_visible;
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
