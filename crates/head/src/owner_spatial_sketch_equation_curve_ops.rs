// SPDX-License-Identifier: GPL-2.0-only
//! Mutation, ray hit-testing, and viewport overlays for 3D Sketch `Equation Curve`.
use super::super::super::pick::{distance3, point_distance_to_segment};
use super::super::super::*;
use super::super::SpatialLineToolState;
use oblikovati_model::{
    document_sketch::DocumentSketchId,
    sketch::SketchEntityId,
    spatial_sketch::{SpatialSketch, SpatialSketchEquationCurve},
    theme::Rgba,
};
use oblikovati_viewport::ViewportDatumAxis;

const CURVE_PURPLE: Rgba = Rgba {
    r: 0.68,
    g: 0.32,
    b: 0.92,
    a: 1.0,
};
const CURVE_CYAN: Rgba = Rgba {
    r: 0.18,
    g: 0.78,
    b: 0.92,
    a: 1.0,
};
const CURVE_SELECTED_BLUE: Rgba = Rgba {
    r: 0.20,
    g: 0.55,
    b: 1.0,
    a: 1.0,
};
const CURVE_PREVIEW_WHITE: Rgba = Rgba {
    r: 0.92,
    g: 0.94,
    b: 0.98,
    a: 0.95,
};
const CURVATURE_GOLD: Rgba = Rgba {
    r: 0.95,
    g: 0.82,
    b: 0.20,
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
    pub(in crate::owner) fn toggle_equation_curve_construction(
        &mut self,
        document: u64,
        sketch_id: DocumentSketchId,
        curve_id: SketchEntityId,
    ) -> Result<bool, String> {
        self.files
            .commands(document)
            .map_err(|cause| cause.to_string())?
            .run("Construction", |snapshot, _| {
                let current = snapshot
                    .sketches
                    .spatial(sketch_id)
                    .ok_or_else(|| format!("3D sketch {sketch_id:?}: not found"))?
                    .clone();
                let mut curves = current.equation_curves().to_vec();
                if let Some(slot) = curves.iter_mut().find(|c| c.id == curve_id) {
                    slot.construction = !slot.construction;
                }
                let updated = current.with_equation_curves(curves)?;
                snapshot
                    .sketches
                    .replace_spatial(updated)
                    .map_err(|cause| cause.to_string())
            })
            .map_err(|cause| cause.to_string())?;
        self.part_scenes.invalidate_presentation();
        Ok(true)
    }

    pub(in crate::owner) fn delete_selected_equation_curve(
        &mut self,
        document: u64,
        sketch_id: DocumentSketchId,
        curve_id: SketchEntityId,
    ) -> Result<bool, String> {
        self.files
            .commands(document)
            .map_err(|cause| cause.to_string())?
            .run("Delete", |snapshot, _| {
                let current = snapshot
                    .sketches
                    .spatial(sketch_id)
                    .ok_or_else(|| format!("3D sketch {sketch_id:?}: not found"))?
                    .clone();
                let mut curves = current.equation_curves().to_vec();
                curves.retain(|c| c.id != curve_id);
                let updated = current.with_equation_curves(curves)?;
                snapshot
                    .sketches
                    .replace_spatial(updated)
                    .map_err(|cause| cause.to_string())
            })
            .map_err(|cause| cause.to_string())?;
        self.create_features
            .spatial_sketch
            .line
            .equation_curve
            .clear_selection();
        self.part_scenes.invalidate_presentation();
        Ok(true)
    }
}

pub(in crate::owner) fn ray_hits_equation_curve(
    ray: [[f64; 3]; 2],
    curve: &SpatialSketchEquationCurve,
    tol: f64,
) -> Option<[f64; 3]> {
    let pts = curve.sample_points(48).ok()?;
    for seg in pts.windows(2) {
        if super::super::super::super::owner_sweep::ray_hits_segment(ray, [seg[0], seg[1]], tol) {
            return Some([
                (seg[0][0] + seg[1][0]) * 0.5,
                (seg[0][1] + seg[1][1]) * 0.5,
                (seg[0][2] + seg[1][2]) * 0.5,
            ]);
        }
    }
    None
}

pub(in crate::owner) fn point_distance_to_equation_curve(
    p: [f64; 3],
    curve: &SpatialSketchEquationCurve,
) -> f64 {
    let Ok(pts) = curve.sample_points(48) else {
        return f64::INFINITY;
    };
    pts.windows(2)
        .map(|seg| point_distance_to_segment(p, seg[0], seg[1]))
        .fold(f64::INFINITY, f64::min)
}

pub(in crate::owner) fn append_spatial_equation_curves(
    axes: &mut Vec<ViewportDatumAxis>,
    sketch: &SpatialSketch,
    state: &SpatialLineToolState,
) {
    for curve in sketch.equation_curves() {
        let Ok(pts) = curve.sample_points(48) else {
            continue;
        };
        let key = (sketch.id(), curve.id);
        let selected = state.equation_curve.selected_curve == Some(key);
        let color = if selected {
            CURVE_SELECTED_BLUE
        } else if curve.construction {
            CURVE_CYAN
        } else {
            CURVE_PURPLE
        };
        let width = if selected { 2.6 } else { 2.0 };
        for (idx, seg) in pts.windows(2).enumerate() {
            if curve.construction && idx % 2 == 1 {
                continue;
            }
            push_axis_seg(axes, seg[0], seg[1], color.clone(), width, selected);
        }
        if state
            .equation_curve
            .curvature_curves
            .contains(&(sketch.id().0, curve.id.0))
        {
            for pt in pts.iter().step_by(6) {
                let tip = [pt[0], pt[1] + 0.25, pt[2]];
                push_axis_seg(axes, *pt, tip, CURVATURE_GOLD, 1.4, false);
            }
        }
        for pt_id in [curve.start_point, curve.end_point] {
            if let Some(pt) = sketch.point(pt_id) {
                let pt_sel = state.arc.selected_point == Some((sketch.id(), pt_id));
                let pt_color = if pt_sel {
                    CURVE_SELECTED_BLUE
                } else {
                    CURVE_PURPLE
                };
                push_point_cross(axes, pt.position, 0.14, pt_color, pt_sel);
            }
        }
    }
}

pub(in crate::owner) fn append_equation_curve_preview(
    axes: &mut Vec<ViewportDatumAxis>,
    state: &SpatialLineToolState,
) {
    let Some(pts) = state.equation_curve.preview_points.as_ref() else {
        return;
    };
    if !state.equation_curve.active {
        return;
    }
    for seg in pts.windows(2) {
        if distance3(seg[0], seg[1]) > 1e-6 {
            push_axis_seg(axes, seg[0], seg[1], CURVE_PREVIEW_WHITE, 2.2, false);
        }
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

fn push_point_cross(
    axes: &mut Vec<ViewportDatumAxis>,
    center: [f64; 3],
    half: f64,
    color: Rgba,
    selected: bool,
) {
    for d in [[half, 0.0, 0.0], [0.0, half, 0.0], [0.0, 0.0, half]] {
        let a = [center[0] - d[0], center[1] - d[1], center[2] - d[2]];
        let b = [center[0] + d[0], center[1] + d[1], center[2] + d[2]];
        push_axis_seg(axes, a, b, color.clone(), 1.8, selected);
    }
}
