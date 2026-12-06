// SPDX-License-Identifier: GPL-2.0-only
//! Strangler delegation to `oblikovati-sketch::SketchKernelService` for ray-to-plane projection.

use oblikovati_model::sketch::SketchPlane;
use oblikovati_sketch::SketchKernelService;

/// Minimum view/normal cosine used for UI projection, matching Go aa8297d1. // tol:angular
pub const SKETCH_PROJECTION_MIN_NORMAL_COSINE: f64 = SketchKernelService::MIN_PROJECTION_COSINE;

/// Intersect an unbounded camera line with an authored sketch frame, without snapping.
pub fn sketch_projection(
    plane: SketchPlane,
    origin: [f64; 3],
    direction: [f64; 3],
    min_normal_cosine: f64,
) -> Result<Option<[f64; 2]>, String> {
    SketchKernelService::project_ray_to_plane(plane, origin, direction, min_normal_cosine)
}
