// SPDX-License-Identifier: GPL-2.0-only
//! The saved outlines of a view as planar windows, in millimetres from the centre of the view.

use crate::model::{DetailFenceShape, DrawingCropBoundary, DrawingDetailSpec};
use oblikovati_foundation::PlanarWindow;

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
