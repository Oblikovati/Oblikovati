// SPDX-License-Identifier: GPL-2.0-only
//! The saved outlines of a view as planar windows, in millimetres from the centre of the view.

use crate::model::{
    DetailFenceShape, DrawingBaseViewDefinition, DrawingCropBoundary, DrawingDetailSpec,
};
use oblikovati_foundation::{PlanarArc, PlanarCurve, PlanarWindow};
use std::f64::consts::TAU;

pub(crate) fn boundary_window(boundary: &DrawingCropBoundary) -> PlanarWindow {
    match *boundary {
        DrawingCropBoundary::Rectangular { min_mm, max_mm } => PlanarWindow::Rectangle {
            min: [0, 1].map(|k| min_mm[k].min(max_mm[k])),
            max: [0, 1].map(|k| min_mm[k].max(max_mm[k])),
        },
        DrawingCropBoundary::Circular {
            center_mm,
            radius_mm,
        } => PlanarWindow::Disc {
            center: center_mm,
            radius: radius_mm,
        },
    }
}

/// The closed line of a boundary on the sheet that has `view`.
pub(crate) fn boundary_ring(
    view: &DrawingBaseViewDefinition,
    boundary: &DrawingCropBoundary,
) -> Vec<[f64; 2]> {
    let on_sheet = |[x, y]: [f64; 2]| [x + view.center_x_mm, y + view.center_y_mm];
    match *boundary {
        DrawingCropBoundary::Rectangular {
            min_mm: a,
            max_mm: b,
        } => [a, [b[0], a[1]], b, [a[0], b[1]], a].map(on_sheet).to_vec(),
        DrawingCropBoundary::Circular {
            center_mm,
            radius_mm,
        } => circle_line(on_sheet(center_mm), radius_mm),
    }
}

/// Points of a circle for the display.
pub(crate) fn circle_line(center: [f64; 2], radius: f64) -> Vec<[f64; 2]> {
    let circle = PlanarCurve::Arc(PlanarArc {
        center,
        axis: [1.0, 0.0],
        radii: [radius; 2],
        start: 0.0,
        sweep: TAU,
    });
    circle.display_points(crate::DISPLAY_MESH.chord_error)
}

/// The fence of a detail around its own centre.
pub(super) fn fence_window(spec: &DrawingDetailSpec) -> PlanarWindow {
    let [width, height] = spec.fence_extents_mm;
    match spec.fence_shape {
        DetailFenceShape::Circular => PlanarWindow::Disc {
            center: [0.0; 2],
            radius: width.max(height),
        },
        DetailFenceShape::Rectangular => PlanarWindow::Rectangle {
            min: [-width, -height],
            max: [width, height],
        },
    }
}
