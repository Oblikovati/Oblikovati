// SPDX-License-Identifier: GPL-2.0-only
//! Rendering and ray hit-testing helpers for 3D Sketch Include Geometry.
use super::super::SpatialLineToolState;
use oblikovati_model::{
    spatial_sketch::{SpatialSketch, SpatialSketchIncludedCurve},
    theme::Rgba,
};
use oblikovati_viewport::ViewportDatumAxis;

const GREEN_HIGHLIGHT: Rgba = Rgba {
    r: 0.18,
    g: 0.90,
    b: 0.32,
    a: 1.0,
};
const INCLUDED_CURVE_COLOR: Rgba = Rgba {
    r: 0.98,
    g: 0.88,
    b: 0.22,
    a: 1.0,
};
const INCLUDED_SELECTED_COLOR: Rgba = Rgba {
    r: 0.20,
    g: 0.55,
    b: 1.0,
    a: 1.0,
};
const INCLUDED_CONSTRUCTION_COLOR: Rgba = Rgba {
    r: 0.95,
    g: 0.65,
    b: 0.20,
    a: 1.0,
};

pub(super) fn segments_to_polyline(segments: &[[[f64; 3]; 2]]) -> Vec<[f64; 3]> {
    let mut out = Vec::with_capacity(segments.len() + 1);
    for (idx, seg) in segments.iter().enumerate() {
        if idx == 0 {
            out.push(seg[0]);
        }
        out.push(seg[1]);
    }
    out
}

pub(in crate::owner) fn ray_hits_included_curve(
    ray: [[f64; 3]; 2],
    sketch: &SpatialSketch,
    curve: &SpatialSketchIncludedCurve,
    tol: f64,
) -> Option<[f64; 3]> {
    let samples = sketch.included_curve_samples(curve)?;
    super::super::super::shared::ray_hits_polyline(ray, &samples, tol)
}

pub(in crate::owner) fn append_include_geometry_preview(
    axes: &mut Vec<ViewportDatumAxis>,
    state: &SpatialLineToolState,
) {
    if !state.include_geometry.active {
        return;
    }
    for &seg in &state.include_geometry.highlighted_edge_segments {
        axes.push(ViewportDatumAxis {
            endpoints: seg,
            color: GREEN_HIGHLIGHT.clone(),
            width: 3.0,
            selected: false,
        });
    }
    for &seg in &state.include_geometry.hovered_edge_segments {
        axes.push(ViewportDatumAxis {
            endpoints: seg,
            color: GREEN_HIGHLIGHT.clone(),
            width: 3.0,
            selected: false,
        });
    }
}

pub(in crate::owner) fn append_spatial_included_curves(
    axes: &mut Vec<ViewportDatumAxis>,
    sketch: &SpatialSketch,
    state: &SpatialLineToolState,
) {
    for curve in sketch.included_curves() {
        let Some(samples) = sketch.included_curve_samples(curve) else {
            continue;
        };
        let selected = state.include_geometry.selected_curve == Some((sketch.id(), curve.id));
        let color = if selected {
            INCLUDED_SELECTED_COLOR.clone()
        } else if curve.construction {
            INCLUDED_CONSTRUCTION_COLOR.clone()
        } else {
            INCLUDED_CURVE_COLOR.clone()
        };
        let width = if selected { 3.0 } else { 2.4 };
        for seg in samples.windows(2) {
            axes.push(ViewportDatumAxis {
                endpoints: [seg[0], seg[1]],
                color: color.clone(),
                width,
                selected,
            });
        }
    }
}
