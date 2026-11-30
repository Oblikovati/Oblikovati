// SPDX-License-Identifier: GPL-2.0-only
//! Helical Curve authoring state, hit-testing, overlays, and candidates for 3D Sketches.
#[path = "owner_spatial_sketch_helix_ops.rs"]
pub(in crate::owner) mod ops;

pub(in crate::owner) use ops::{
    append_helix_candidates_near, append_ray_helix_candidates, build_helix_from_request,
};

use super::pick::{point_distance_to_segment, ray_distance_to_point};
use oblikovati_gui::{GuiHelicalCurveDefinition, GuiSpatialHelixState};
use oblikovati_model::{
    document_sketch::DocumentSketchId,
    history::DocumentSnapshot,
    sketch::SketchEntityId,
    spatial_sketch::{SpatialSketch, SpatialSketchHelix},
    theme::Rgba,
};
use oblikovati_viewport::ViewportDatumAxis;
use std::collections::BTreeSet;

const HELIX_COLOR: Rgba = Rgba {
    r: 0.68,
    g: 0.32,
    b: 0.92,
    a: 1.0,
};
const HELIX_PREVIEW_COLOR: Rgba = Rgba {
    r: 0.78,
    g: 0.48,
    b: 0.98,
    a: 0.95,
};
const HELIX_AXIS_COLOR: Rgba = Rgba {
    r: 0.56,
    g: 0.60,
    b: 0.68,
    a: 0.95,
};
const SELECTED_BLUE: Rgba = Rgba {
    r: 0.20,
    g: 0.55,
    b: 1.0,
    a: 1.0,
};
const HOVERED_GREEN: Rgba = Rgba {
    r: 0.15,
    g: 0.85,
    b: 0.25,
    a: 1.0,
};
const CURVATURE_GOLD: Rgba = Rgba {
    r: 0.95,
    g: 0.82,
    b: 0.20,
    a: 1.0,
};

#[derive(Default)]
pub(in crate::owner) struct SpatialHelixToolState {
    pub definition: GuiHelicalCurveDefinition,
    pub pick_stage: u8,
    pub table_cell_editing: bool,
    pub selected_helix: Option<(DocumentSketchId, SketchEntityId)>,
    pub selected_helix_axis: Option<(DocumentSketchId, SketchEntityId)>,
    pub selected_helix_diameter: Option<(DocumentSketchId, SketchEntityId)>,
    pub hovered_helix: Option<(DocumentSketchId, SketchEntityId)>,
    pub curvature_helices: BTreeSet<(u64, u64)>,
}

impl SpatialHelixToolState {
    pub(in crate::owner) fn reset_for_sketch(&mut self) {
        self.definition = GuiHelicalCurveDefinition::PitchAndRevolution;
        self.pick_stage = 0;
        self.table_cell_editing = false;
        self.clear_selection();
        self.curvature_helices.clear();
    }

    pub(in crate::owner) fn clear_selection(&mut self) {
        self.selected_helix = None;
        self.selected_helix_axis = None;
        self.selected_helix_diameter = None;
        self.hovered_helix = None;
    }

    pub(in crate::owner) fn has_selection(&self) -> bool {
        self.selected_helix.is_some()
            || self.selected_helix_axis.is_some()
            || self.selected_helix_diameter.is_some()
    }

    pub(in crate::owner) fn status_prompt(&self, dialog_open: bool) -> Option<&'static str> {
        if !dialog_open {
            return None;
        }
        match self.pick_stage {
            0 => Some("Select start point of helix axis"),
            1 => Some("Select end point of helix axis"),
            2 => Some("Select helix start point"),
            _ => None,
        }
    }

    pub(in crate::owner) fn gui_state(
        &self,
        sketch_id: DocumentSketchId,
        spatial: Option<&SpatialSketch>,
        dialog_open: bool,
    ) -> GuiSpatialHelixState {
        let selected_helix_construction = self
            .selected_helix
            .and_then(|(_, hid)| spatial.and_then(|s| s.helix(hid)).map(|h| h.construction))
            .unwrap_or(false);
        let selected_helix_curvature = self
            .selected_helix
            .is_some_and(|(sid, hid)| self.curvature_helices.contains(&(sid.0, hid.0)));
        let diameter_annotations = spatial
            .map(|s| {
                s.helices()
                    .iter()
                    .enumerate()
                    .map(|(idx, h)| {
                        let sel = self.selected_helix_diameter == Some((sketch_id, h.id));
                        ([24, 60 + idx as i32 * 22], h.diameter_display_label(), sel)
                    })
                    .collect()
            })
            .unwrap_or_default();
        GuiSpatialHelixState {
            dialog_open,
            definition: self.definition,
            pick_stage: self.pick_stage,
            table_cell_editing: self.table_cell_editing,
            selected_helix: self.selected_helix,
            selected_helix_construction,
            selected_helix_curvature,
            selected_helix_axis: self.selected_helix_axis,
            selected_helix_diameter: self.selected_helix_diameter,
            hovered_helix: self.hovered_helix,
            diameter_annotations,
        }
    }
}

pub(in crate::owner) fn ray_hits_helix_body(
    ray: [[f64; 3]; 2],
    helix: &SpatialSketchHelix,
    tol: f64,
) -> Option<[f64; 3]> {
    let pts = helix.sample_points(16).ok()?;
    for seg in pts.windows(2) {
        if super::super::owner_sweep::ray_hits_segment(ray, [seg[0], seg[1]], tol) {
            return Some([
                (seg[0][0] + seg[1][0]) * 0.5,
                (seg[0][1] + seg[1][1]) * 0.5,
                (seg[0][2] + seg[1][2]) * 0.5,
            ]);
        }
    }
    None
}

pub(in crate::owner) fn ray_hits_helix_axis(
    ray: [[f64; 3]; 2],
    helix: &SpatialSketchHelix,
    tol: f64,
) -> Option<[f64; 3]> {
    if super::super::owner_sweep::ray_hits_segment(ray, [helix.axis_start, helix.axis_end], tol) {
        Some([
            (helix.axis_start[0] + helix.axis_end[0]) * 0.5,
            (helix.axis_start[1] + helix.axis_end[1]) * 0.5,
            (helix.axis_start[2] + helix.axis_end[2]) * 0.5,
        ])
    } else {
        None
    }
}

pub(in crate::owner) fn ray_hits_helix_diameter(
    ray: [[f64; 3]; 2],
    helix: &SpatialSketchHelix,
    tol: f64,
) -> bool {
    let Some(pos) = helix.diameter_annotation_position() else {
        return false;
    };
    ray_distance_to_point(ray, pos) <= tol.max(0.35)
}

pub(in crate::owner) struct HelixRayHits {
    pub diameter: Option<SketchEntityId>,
    pub body: Option<(SketchEntityId, [f64; 3])>,
    pub axis: Option<(SketchEntityId, [f64; 3])>,
}

pub(in crate::owner) fn find_helix_ray_hits(
    spatial: &SpatialSketch,
    ray: [[f64; 3]; 2],
    tol: f64,
) -> HelixRayHits {
    let diameter = spatial
        .helices()
        .iter()
        .find(|h| ray_hits_helix_diameter(ray, h, tol))
        .map(|h| h.id);
    let body = spatial
        .helices()
        .iter()
        .find_map(|h| ray_hits_helix_body(ray, h, tol).map(|pos| (h.id, pos)));
    let axis = spatial
        .helices()
        .iter()
        .find_map(|h| ray_hits_helix_axis(ray, h, tol).map(|pos| (h.id, pos)));
    HelixRayHits {
        diameter,
        body,
        axis,
    }
}

pub(in crate::owner) fn point_distance_to_helix(p: [f64; 3], helix: &SpatialSketchHelix) -> f64 {
    let Ok(pts) = helix.sample_points(16) else {
        return f64::INFINITY;
    };
    pts.windows(2)
        .map(|seg| point_distance_to_segment(p, seg[0], seg[1]))
        .fold(f64::INFINITY, f64::min)
}

pub(in crate::owner) fn point_distance_to_helix_axis(
    p: [f64; 3],
    helix: &SpatialSketchHelix,
) -> f64 {
    point_distance_to_segment(p, helix.axis_start, helix.axis_end)
}

pub(in crate::owner) fn append_spatial_helix_overlays_with_state(
    axes: &mut Vec<ViewportDatumAxis>,
    snapshot: &DocumentSnapshot,
    active_spatial: Option<DocumentSketchId>,
    preview: Option<&SpatialSketchHelix>,
    dialog_open: bool,
    state: &SpatialHelixToolState,
) {
    for sketch in snapshot.sketches.spatial_sketches() {
        if !sketch.visible() && active_spatial != Some(sketch.id()) {
            continue;
        }
        for helix in sketch.helices() {
            let key = (sketch.id(), helix.id);
            let body_sel = state.selected_helix == Some(key);
            let body_hov = !body_sel && state.hovered_helix == Some(key);
            let body_color = if body_sel {
                SELECTED_BLUE
            } else if body_hov {
                HOVERED_GREEN
            } else {
                HELIX_COLOR
            };
            let body_width = if body_sel {
                2.6
            } else if body_hov {
                2.4
            } else {
                2.0
            };
            push_helix_segments(
                axes,
                helix,
                body_color,
                body_width,
                helix.construction,
                body_sel,
            );
            let axis_sel = state.selected_helix_axis == Some(key);
            let axis_color = if axis_sel {
                SELECTED_BLUE
            } else {
                HELIX_AXIS_COLOR
            };
            push_dotted_line(
                axes,
                helix.axis_start,
                helix.axis_end,
                axis_color,
                if axis_sel { 2.4 } else { 1.4 },
                axis_sel,
            );
            if state
                .curvature_helices
                .contains(&(sketch.id().0, helix.id.0))
                && let Ok(pts) = helix.sample_points(12)
                && let Ok(frame) = helix.frame()
            {
                for pt in pts.iter().step_by(3) {
                    let tip = [
                        pt[0] + frame.u[0] * 0.28,
                        pt[1] + frame.u[1] * 0.28,
                        pt[2] + frame.u[2] * 0.28,
                    ];
                    push_axis_seg(axes, *pt, tip, CURVATURE_GOLD, 1.3, false);
                }
            }
            if let Some(ann_pos) = helix.diameter_annotation_position() {
                let ann_sel = state.selected_helix_diameter == Some(key);
                let ann_color = if ann_sel {
                    SELECTED_BLUE
                } else {
                    HOVERED_GREEN
                };
                let mid = [
                    (helix.axis_start[0] + helix.axis_end[0]) * 0.5,
                    (helix.axis_start[1] + helix.axis_end[1]) * 0.5,
                    (helix.axis_start[2] + helix.axis_end[2]) * 0.5,
                ];
                push_axis_seg(
                    axes,
                    mid,
                    ann_pos,
                    ann_color,
                    if ann_sel { 2.2 } else { 1.4 },
                    ann_sel,
                );
            }
        }
    }
    if let Some(helix) = preview {
        push_helix_segments(axes, helix, HELIX_PREVIEW_COLOR, 2.2, true, false);
        push_dotted_line(
            axes,
            helix.axis_start,
            helix.axis_end,
            HELIX_AXIS_COLOR,
            1.4,
            false,
        );
    } else if dialog_open && state.definition == GuiHelicalCurveDefinition::Spiral {
        push_dotted_line(
            axes,
            [0.0, 0.0, -2.0],
            [0.0, 0.0, 2.0],
            HELIX_AXIS_COLOR,
            1.4,
            false,
        );
    }
}

fn push_helix_segments(
    axes: &mut Vec<ViewportDatumAxis>,
    helix: &SpatialSketchHelix,
    color: Rgba,
    width: f32,
    dashed: bool,
    selected: bool,
) {
    let Ok(points) = helix.sample_points(16) else {
        return;
    };
    for (idx, seg) in points.windows(2).enumerate() {
        if dashed && idx % 2 == 1 {
            continue;
        }
        push_axis_seg(axes, seg[0], seg[1], color.clone(), width, selected);
    }
}

fn push_dotted_line(
    axes: &mut Vec<ViewportDatumAxis>,
    a: [f64; 3],
    b: [f64; 3],
    color: Rgba,
    width: f32,
    selected: bool,
) {
    let steps = 16;
    for idx in (0..steps).step_by(2) {
        let t0 = idx as f64 / steps as f64;
        let t1 = (idx + 1) as f64 / steps as f64;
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
        push_axis_seg(axes, p0, p1, color.clone(), width, selected);
    }
}

fn push_axis_seg(
    axes: &mut Vec<ViewportDatumAxis>,
    a: [f64; 3],
    b: [f64; 3],
    color: Rgba,
    width: f32,
    selected: bool,
) {
    let item = ViewportDatumAxis {
        endpoints: [a, b],
        color,
        width,
        selected,
    };
    if item.validate().is_ok() {
        axes.push(item);
    }
}
