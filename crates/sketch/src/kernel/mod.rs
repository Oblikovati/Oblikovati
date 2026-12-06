// SPDX-License-Identifier: GPL-2.0-only
//! Direct Martensite Shared Kernel facade for 2D sketch splines, projections, curves, and profiles.
//! No `martensite-*` types cross this module's public boundary.

mod curves;
mod planar_spline;
mod profiles;
mod projection;

pub use curves::{SketchPickWitness, SolvedSketchCurve};
pub use planar_spline::{PlanarSplineDefinition, PlanarSplineSample};
pub use profiles::SolvedSketchProfile;

use crate::{error::SketchError, plane::SketchPlane, sketch2d::Sketch2D};

/// Service facade wrapping Martensite 2D sketch evaluation, curve picking, and profile extraction.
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

    /// Evaluate all non-construction 2D curves in `sketch` via Martensite.
    pub fn build_curves(sketch: &Sketch2D) -> Result<Vec<SolvedSketchCurve>, SketchError> {
        curves::build_curves(sketch)
    }

    /// Find the closest 2D curve entity within `max_distance` of `point`.
    pub fn hit_test_pick(
        sketch: &Sketch2D,
        point: [f64; 2],
        max_distance: f64,
    ) -> Result<Option<SketchPickWitness>, SketchError> {
        curves::hit_test_pick(sketch, point, max_distance)
    }

    /// Compute the minimum analytic separation between two 2D curve entities via `ExtremaCurveCurve`.
    pub fn curve_separation(
        sketch: &Sketch2D,
        first_id: u64,
        second_id: u64,
    ) -> Result<f64, SketchError> {
        curves::curve_separation(sketch, first_id, second_id)
    }

    /// Extract all bounded 2D profile regions from `sketch` via Martensite `BuilderFace`.
    pub fn extract_profiles(sketch: &Sketch2D) -> Result<Vec<SolvedSketchProfile>, SketchError> {
        profiles::extract_profiles(sketch)
    }

    /// Pick the smallest bounded 2D profile region containing `point`.
    pub fn pick_profile_at(
        sketch: &Sketch2D,
        point: [f64; 2],
    ) -> Result<Option<SolvedSketchProfile>, SketchError> {
        profiles::pick_profile_at(sketch, point)
    }
}
