// SPDX-License-Identifier: GPL-2.0-only
//! 3D Sketch control-vertex spline state, picking, overlays, and Construction format toggling.
#[path = "owner_spatial_sketch_spline_actions.rs"]
mod actions;
#[path = "owner_spatial_sketch_spline_ops.rs"]
pub(in crate::owner) mod ops;

use super::line::SpatialLineToolState;
use oblikovati_gui::GuiSpatialSplineState;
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
    pub hidden_constraint: bool,
}

/// One placed spline vertex: 3D position, optional existing 3D point, and optional snapped 2D point.
pub(in crate::owner) type PlacedSpatialSplinePoint = (
    [f64; 3],
    Option<SketchEntityId>,
    Option<(DocumentSketchId, SketchEntityId)>,
);

/// Active 3D Sketch control-vertex/interpolation spline placement and selection state.
#[derive(Default)]
pub(in crate::owner) struct SpatialSplineToolState {
    pub active: bool,
    pub interpolation: bool,
    pub points: Vec<PlacedSpatialSplinePoint>,
    pub selected_spline: Option<(DocumentSketchId, SketchEntityId)>,
    pub selected_polygon_segment: Option<(DocumentSketchId, SketchEntityId, usize)>,
    pub selected_handle: Option<(DocumentSketchId, SketchEntityId)>,
    pub selected_handle_constraint: Option<(DocumentSketchId, SketchEntityId)>,
    pub hovered_spline: Option<(DocumentSketchId, SketchEntityId)>,
    pub hovered_axis_constraint: Option<(DocumentSketchId, SketchEntityId)>,
    pub hovered_handle_constraint: Option<(DocumentSketchId, SketchEntityId)>,
    pub curvature_splines: BTreeSet<(u64, u64)>,
    pub construction_just_enabled: bool,
    pub active_handles: Vec<ActiveSpatialSplineHandle>,
}

impl SpatialSplineToolState {
    pub(in crate::owner) fn reset_for_sketch(&mut self) {
        self.active = false;
        self.interpolation = false;
        self.points.clear();
        self.clear_selection();
        self.active_handles.clear();
    }

    pub(in crate::owner) fn clear_selection(&mut self) {
        self.selected_spline = None;
        self.selected_polygon_segment = None;
        self.selected_handle = None;
        self.selected_handle_constraint = None;
        self.construction_just_enabled = false;
        self.clear_hover();
    }

    pub(in crate::owner) fn clear_hover(&mut self) {
        self.hovered_spline = None;
        self.hovered_axis_constraint = None;
        self.hovered_handle_constraint = None;
    }

    pub(in crate::owner) fn has_selection(&self) -> bool {
        self.selected_spline.is_some()
            || self.selected_polygon_segment.is_some()
            || self.selected_handle.is_some()
            || self.selected_handle_constraint.is_some()
    }
}

pub(in crate::owner) struct SplineGuiFields {
    pub selected_line_construction: bool,
    pub selected_spline: Option<(DocumentSketchId, SketchEntityId)>,
    pub selected_spline_construction: bool,
    pub selected_spline_curvature: bool,
    pub selected_spline_polygon_visible: bool,
    pub selected_point_spline_polygon_visible: Option<bool>,
    pub spline_state: GuiSpatialSplineState,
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
    let selected_spline_is_interpolation = spline_ref.is_some_and(|s| s.is_interpolation());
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
    let (dyn_vis, dyn_txt) = ops::spline_dynamic_hud(st);
    let spline_state = GuiSpatialSplineState {
        active: st.spline.active,
        interpolation: st.spline.interpolation,
        point_count: st.spline.points.len(),
        can_complete: st.spline.active && st.spline.points.len() >= 3,
        dynamic_dimension_visible: dyn_vis,
        dynamic_dimension_text: dyn_txt,
        selected_spline_is_interpolation,
        selected_polygon_segment: st.spline.selected_polygon_segment,
        selected_handle: st.spline.selected_handle,
        selected_handle_constraint: st.spline.selected_handle_constraint,
        hovered_spline: st.spline.hovered_spline,
        hovered_axis_constraint: st.spline.hovered_axis_constraint,
        hovered_handle_constraint: st.spline.hovered_handle_constraint,
    };
    SplineGuiFields {
        selected_line_construction,
        selected_spline,
        selected_spline_construction,
        selected_spline_curvature,
        selected_spline_polygon_visible,
        selected_point_spline_polygon_visible,
        spline_state,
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
        let hovered = !selected && (state.spline.hovered_spline == Some(key) || tangent_green);
        let color = if selected && !(spline.construction && state.spline.construction_just_enabled)
        {
            LINE_SELECTED_BLUE
        } else if hovered {
            SPLINE_CANCELED_GREEN
        } else if spline.construction {
            CONSTRUCTION_CYAN
        } else {
            LINE_PURPLE
        };
        let width = if selected || hovered { 2.6 } else { 2.0 };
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
            for (seg_idx, seg) in positions.windows(2).enumerate() {
                let seg_sel = state.spline.selected_polygon_segment
                    == Some((sketch.id(), spline.id, seg_idx));
                let seg_color = if seg_sel {
                    LINE_SELECTED_BLUE
                } else {
                    CONTROL_POLYGON_COLOR
                };
                append_dashed_segment(
                    axes,
                    seg[0],
                    seg[1],
                    seg_color,
                    if seg_sel { 2.0 } else { 1.2 },
                    seg_sel,
                );
            }
        }
        let last_idx = spline.control_vertices.len().saturating_sub(1);
        for (idx, (&pt_id, &pos)) in spline.control_vertices.iter().zip(&positions).enumerate() {
            let is_endpoint = idx == 0 || idx == last_idx;
            if !spline.polygon_visible && !is_endpoint {
                continue;
            }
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
    super::parallel::append_spline_handle_overlays(axes, sketch, state);
}
