// SPDX-License-Identifier: GPL-2.0-only
//! Browser actions, overlays, and picking helpers for 3D Sketch Curve On Face.
use super::super::super::line::SpatialLineToolState;
use super::super::super::spline::CONSTRUCTION_CYAN;
use super::super::super::*;
use oblikovati_gui::GuiBrowserCurveOnFace;
use oblikovati_model::{
    document_sketch::DocumentSketchId,
    history::DocumentSnapshot,
    sketch::SketchEntityId,
    spatial_sketch::{
        SpatialSketch, SpatialSketchCurveOnFace, SpatialSketchPoint, sample_curve_on_face,
    },
    theme::Rgba,
};
use oblikovati_viewport::{ViewportDatumAxis, ViewportDatumPlane};

const CURVE_PURPLE: Rgba = Rgba {
    r: 0.68,
    g: 0.32,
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
const FACE_GREEN_FILL: Rgba = Rgba {
    r: 0.15,
    g: 0.85,
    b: 0.25,
    a: 0.28,
};
const FACE_GREEN_BORDER: Rgba = Rgba {
    r: 0.15,
    g: 0.90,
    b: 0.28,
    a: 0.95,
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
    pub(in crate::owner) fn double_click_viewport_at(
        &mut self,
        pixel: [i32; 2],
        window: &dyn crate::HeadWindow,
    ) -> Result<bool, String> {
        if self
            .create_features
            .spatial_sketch
            .line
            .curve_on_face
            .active
        {
            return self.double_click_spatial_curve_on_face_at(pixel, window);
        }
        if self.create_features.freeform.crease.mode.is_some() {
            return self.double_click_freeform_crease_at(pixel, window);
        }
        self.activate_existing_text_at(pixel, window)
    }

    pub(in crate::owner) fn insert_spatial_curve_on_face_point(
        &mut self,
        document: u64,
        sketch_id: DocumentSketchId,
        curve_id: SketchEntityId,
    ) -> Result<bool, String> {
        self.files
            .commands(document)
            .map_err(|cause| cause.to_string())?
            .run("Insert Point", |snapshot, ids| {
                let current = snapshot
                    .sketches
                    .spatial(sketch_id)
                    .ok_or_else(|| format!("3D sketch {sketch_id:?}: not found"))?
                    .clone();
                let mut points = current.points().to_vec();
                let mut curves = current.curves_on_face().to_vec();
                let Some(curve) = curves.iter_mut().find(|c| c.id == curve_id) else {
                    return Ok(());
                };
                if curve.fit_points.len() < 2 {
                    return Ok(());
                }
                let (Some(a), Some(b)) = (
                    current.point(curve.fit_points[0]).map(|p| p.position),
                    current.point(curve.fit_points[1]).map(|p| p.position),
                ) else {
                    return Ok(());
                };
                let mid = [
                    (a[0] + b[0]) * 0.5,
                    (a[1] + b[1]) * 0.5,
                    (a[2] + b[2]) * 0.5,
                ];
                let pid = ids
                    .allocate_sketch_entity()
                    .map_err(|cause| cause.to_string())?;
                points.push(SpatialSketchPoint {
                    id: pid,
                    position: mid,
                });
                curve.fit_points.insert(1, pid);
                let updated = current.with_points_and_curves_on_face(points, curves)?;
                snapshot
                    .sketches
                    .replace_spatial(updated)
                    .map_err(|cause| cause.to_string())
            })
            .map_err(|cause| cause.to_string())?;
        self.part_scenes.invalidate_presentation();
        Ok(true)
    }

    pub(in crate::owner) fn toggle_spatial_curve_on_face_closed(
        &mut self,
        document: u64,
        sketch_id: DocumentSketchId,
        curve_id: SketchEntityId,
    ) -> Result<bool, String> {
        self.mutate_curve_on_face(document, sketch_id, "Close Spline", |curves| {
            if let Some(curve) = curves.iter_mut().find(|c| c.id == curve_id) {
                curve.closed = !curve.closed;
            }
        })
    }

    pub(in crate::owner) fn break_spatial_curve_on_face_link(
        &mut self,
        document: u64,
        sketch_id: DocumentSketchId,
        curve_id: SketchEntityId,
    ) -> Result<bool, String> {
        self.mutate_curve_on_face(document, sketch_id, "Break Link", |curves| {
            if let Some(curve) = curves.iter_mut().find(|c| c.id == curve_id) {
                curve.link_broken = true;
            }
        })
    }

    pub(in crate::owner) fn delete_spatial_curve_on_face(
        &mut self,
        document: u64,
        sketch_id: DocumentSketchId,
        curve_id: SketchEntityId,
    ) -> Result<bool, String> {
        let changed =
            self.mutate_curve_on_face(document, sketch_id, "Delete Curve On Face", |curves| {
                curves.retain(|c| c.id != curve_id);
            })?;
        if self
            .create_features
            .spatial_sketch
            .line
            .curve_on_face
            .selected_curve
            == Some((sketch_id, curve_id))
        {
            self.create_features
                .spatial_sketch
                .line
                .curve_on_face
                .selected_curve = None;
        }
        Ok(changed)
    }

    fn mutate_curve_on_face(
        &mut self,
        document: u64,
        sketch_id: DocumentSketchId,
        label: &str,
        edit: impl FnOnce(&mut Vec<SpatialSketchCurveOnFace>),
    ) -> Result<bool, String> {
        self.files
            .commands(document)
            .map_err(|cause| cause.to_string())?
            .run(label, |snapshot, _| {
                let current = snapshot
                    .sketches
                    .spatial(sketch_id)
                    .ok_or_else(|| format!("3D sketch {sketch_id:?}: not found"))?
                    .clone();
                let mut curves = current.curves_on_face().to_vec();
                edit(&mut curves);
                let updated = current.with_curves_on_face(curves)?;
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

pub(in crate::owner) fn ray_hits_curve_on_face(
    ray: [[f64; 3]; 2],
    sketch: &SpatialSketch,
    curve: &SpatialSketchCurveOnFace,
    tol: f64,
) -> Option<[f64; 3]> {
    let positions = sketch.curve_on_face_positions(curve)?;
    let sampled = sample_curve_on_face(&positions, curve.closed, 16);
    for seg in sampled.windows(2) {
        if super::super::super::owner_sweep::ray_hits_segment(ray, [seg[0], seg[1]], tol) {
            return Some([
                (seg[0][0] + seg[1][0]) * 0.5,
                (seg[0][1] + seg[1][1]) * 0.5,
                (seg[0][2] + seg[1][2]) * 0.5,
            ]);
        }
    }
    None
}

pub(in crate::owner) fn append_spatial_curves_on_face(
    axes: &mut Vec<ViewportDatumAxis>,
    sketch: &SpatialSketch,
    state: &SpatialLineToolState,
) {
    for curve in sketch.curves_on_face() {
        let Some(positions) = sketch.curve_on_face_positions(curve) else {
            continue;
        };
        let selected = state.curve_on_face.selected_curve == Some((sketch.id(), curve.id));
        let color = if selected {
            CURVE_SELECTED_BLUE
        } else {
            CURVE_PURPLE
        };
        let width = if selected { 2.6 } else { 2.0 };
        let sampled = sample_curve_on_face(&positions, curve.closed, 16);
        for seg in sampled.windows(2) {
            axes.push(ViewportDatumAxis {
                endpoints: [seg[0], seg[1]],
                color: color.clone(),
                width,
                selected,
            });
        }
        for &pos in &positions {
            push_cyan_marker(axes, pos, 0.14);
        }
    }
}

pub(in crate::owner) fn append_curve_on_face_preview(
    axes: &mut Vec<ViewportDatumAxis>,
    planes: &mut Vec<ViewportDatumPlane>,
    state: &SpatialLineToolState,
) {
    let cof = &state.curve_on_face;
    if !cof.active {
        return;
    }
    if let Some(target) = &cof.target_face {
        let half = 2.4;
        let o = target.origin;
        let u = scale3(target.x_axis, half);
        let v = scale3(target.y_axis, half);
        let plane = ViewportDatumPlane {
            corners: [
                sub3(sub3(o, u), v),
                sub3(add3(o, u), v),
                add3(add3(o, u), v),
                add3(sub3(o, u), v),
            ],
            fill: FACE_GREEN_FILL,
            border: FACE_GREEN_BORDER,
        };
        if plane.validate().is_ok() {
            planes.push(plane);
        }
    }
    for &pos in &cof.points {
        push_cyan_marker(axes, pos, 0.16);
    }
    let preview = cof.preview_points();
    if preview.len() >= 2 {
        let sampled = sample_curve_on_face(&preview, false, 16);
        for seg in sampled.windows(2) {
            axes.push(ViewportDatumAxis {
                endpoints: [seg[0], seg[1]],
                color: CURVE_PREVIEW_WHITE,
                width: 2.0,
                selected: false,
            });
        }
    }
}

pub(in crate::owner) fn browser_curves_on_face(
    snapshot: &DocumentSnapshot,
) -> Vec<GuiBrowserCurveOnFace> {
    let mut rows = Vec::new();
    for spatial in snapshot.sketches.spatial_sketches() {
        for curve in spatial.curves_on_face() {
            rows.push(GuiBrowserCurveOnFace {
                sketch: spatial.id(),
                id: curve.id,
                ordinal: curve.ordinal,
                closed: curve.closed,
                link_broken: curve.link_broken,
            });
        }
    }
    rows
}

fn push_cyan_marker(axes: &mut Vec<ViewportDatumAxis>, center: [f64; 3], half: f64) {
    for axis in [[half, 0.0, 0.0], [0.0, half, 0.0], [0.0, 0.0, half]] {
        axes.push(ViewportDatumAxis {
            endpoints: [sub3(center, axis), add3(center, axis)],
            color: CONSTRUCTION_CYAN,
            width: 2.0,
            selected: false,
        });
    }
}

fn add3(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2]]
}

fn sub3(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}

fn scale3(v: [f64; 3], s: f64) -> [f64; 3] {
    [v[0] * s, v[1] * s, v[2] * s]
}
