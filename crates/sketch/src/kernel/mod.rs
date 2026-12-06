// SPDX-License-Identifier: GPL-2.0-only
//! Direct Martensite Shared Kernel facade for 2D sketch curves, splines, picking,
//! ray projection, and bounded profile regions. No `martensite-*` types cross this boundary.

pub(crate) mod planar_curve;
pub(crate) mod planar_spline;
pub(crate) mod projection;
pub(crate) mod sketch_region;

pub use planar_curve::sketch::{
    SketchCurveFailure, SketchCurveMeasure as SolvedSketchCurve,
    SketchEntityPickWitness as SketchPickWitness,
};
pub use planar_spline::{PlanarSplineDefinition, PlanarSplineSample};
pub use sketch_region::{SketchRegionFailure, SketchRegionPick as SolvedSketchProfile};

use crate::sketch::{Sketch2D, SketchEntityId, SketchPlane};

/// Service facade wrapping Martensite 2D sketch evaluation, picking, and region extraction.
pub struct SketchKernelService;

impl SketchKernelService {
    /// Minimum view/normal cosine for UI sketch plane ray projection (Go `aa8297d1`).
    pub const MIN_PROJECTION_COSINE: f64 = projection::SKETCH_PROJECTION_MIN_NORMAL_COSINE;

    /// Intersect an unbounded camera ray with a validated [`SketchPlane`].
    pub fn project_ray_to_plane(
        plane: SketchPlane,
        origin: [f64; 3],
        direction: [f64; 3],
        min_normal_cosine: f64,
    ) -> Result<Option<[f64; 2]>, String> {
        projection::sketch_projection(plane, origin, direction, min_normal_cosine)
    }

    /// Evaluate an analytic planar B-spline or its signed left offset at `parameter`.
    pub fn evaluate_planar_spline(
        definition: &PlanarSplineDefinition,
        parameter: f64,
        left_offset: f64,
    ) -> Result<PlanarSplineSample, String> {
        planar_spline::evaluate_planar_spline(definition, parameter, left_offset)
    }

    /// Measure one authored 2D sketch curve using exact Martensite analytic evaluation.
    pub fn measure_curve(
        sketch: &Sketch2D,
        entity: SketchEntityId,
    ) -> Result<SolvedSketchCurve, SketchCurveFailure> {
        planar_curve::sketch::measure_sketch_curve(sketch, entity)
    }

    /// Compute the closest analytic witness on one authored 2D sketch entity.
    pub fn pick_entity(
        sketch: &Sketch2D,
        entity: SketchEntityId,
        query: [f64; 2],
    ) -> Result<SketchPickWitness, SketchCurveFailure> {
        planar_curve::sketch::nearest_sketch_entity_candidate(
            sketch,
            entity,
            query,
            planar_curve::PlanarPickOptionsV1::default(),
        )
    }

    /// Pick the smallest bounded 2D profile region containing or within `tolerance` of `point`.
    pub fn pick_profile_at(
        sketch: &Sketch2D,
        point: [f64; 2],
        tolerance: f64,
    ) -> Result<Option<SolvedSketchProfile>, SketchRegionFailure> {
        sketch_region::sketch_region_pick_near_excluding(sketch, point, tolerance, &[])
    }
}
