// SPDX-License-Identifier: GPL-2.0-only
//! Browser actions, overlays, and picking helpers for 3D Sketch Curve On Face.
use super::super::super::line::SpatialLineToolState;
use super::super::super::spline::CONSTRUCTION_CYAN;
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

use super::super::super::shared::{
    COLOR_PREVIEW_WHITE as CURVE_PREVIEW_WHITE, COLOR_PURPLE as CURVE_PURPLE,
    COLOR_SELECTED_BLUE as CURVE_SELECTED_BLUE,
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

impl_desktop_owner! {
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
        self.try_update_spatial_sketch(document, sketch_id, "Insert Point", |current, ids| {
            let mut points = current.points().to_vec();
            let mut curves = current.curves_on_face().to_vec();
            let Some(curve) = curves.iter_mut().find(|c| c.id == curve_id) else {
                return Ok(None);
            };
            if curve.fit_points.len() < 2 {
                return Ok(None);
            }
            let (Some(a), Some(b)) = (
                current.point(curve.fit_points[0]).map(|p| p.position),
                current.point(curve.fit_points[1]).map(|p| p.position),
            ) else {
                return Ok(None);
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
            Ok(Some(updated))
        })?;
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
        self.update_spatial_sketch_with(document, sketch_id, label, |current, _| {
            let mut curves = current.curves_on_face().to_vec();
            edit(&mut curves);
            Ok((current.with_curves_on_face(curves)?, true))
        })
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
    super::super::super::shared::ray_hits_polyline(ray, &sampled, tol)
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

use super::super::super::shared::{add3, scale3, sub3};
