// SPDX-License-Identifier: GPL-2.0-only
//! Direct Martensite Shared Kernel facade for 2D sketch curves, splines, picking,
//! ray projection, and bounded profile regions. No `martensite-*` types cross this boundary.

mod measure_extent;
mod measure_report;
pub(crate) mod planar_curve;
pub(crate) mod planar_spline;
pub(crate) mod projection;
mod region_totals;
pub(crate) mod sketch_region;

pub(crate) use measure_report::SketchMeasurePick;
pub use planar_curve::sketch::{
    SketchCurveFailure, SketchCurveMeasure as SolvedSketchCurve,
    SketchEntityPickWitness as SketchPickWitness,
};
pub use planar_spline::{PlanarSplineDefinition, PlanarSplineSample};
pub use sketch_region::{SketchRegionFailure, SketchRegionPick as SolvedSketchProfile};

use crate::sketch::{Sketch2D, SketchEntityId, SketchPlane};
use crate::tolerances::GEOMETRIC_COINCIDENCE_TOL;
use std::collections::BTreeSet;

/// The established point limit of a sampled sketch curve.
const MAXIMUM_CURVE_POINTS: u32 = 4096;
/// tol:chord - a pick needs only the rectangle around the letters, thus few points are enough.
const TEXT_PICK_DEFLECTION: f64 = 0.01;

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

    /// The entity nearest to `query` and at most `radius` away. A sketch point wins over a curve,
    /// because the curve covers the points on it.
    pub fn pick_nearest(
        sketch: &Sketch2D,
        query: [f64; 2],
        radius: f64,
    ) -> Option<SketchPickWitness> {
        entities_near(sketch, query, radius)
            .into_iter()
            .min_by(points_first)
    }

    /// Each entity at most `radius` away from `query`: first the points and then the curves, and
    /// in each group the nearest one first. The ends and the centers of the curves are points too;
    /// of the points that a relation holds together, there is only the first one. A control vertex
    /// beside its spline comes after the spline when the spline is nearer.
    ///
    /// # Example
    /// ```
    /// use oblikovati_sketch::{Sketch2D, SketchKernelService};
    /// let sketch = Sketch2D::default();
    /// assert!(SketchKernelService::pick_all_near(&sketch, [0.0; 2], 1.0).is_empty());
    /// ```
    pub fn pick_all_near(
        sketch: &Sketch2D,
        query: [f64; 2],
        radius: f64,
    ) -> Vec<SketchPickWitness> {
        let near = with_defining_points(sketch, query, radius);
        let behind = vertices_behind_curve(sketch, &near);
        let (mut last, mut first): (Vec<_>, Vec<_>) = near
            .into_iter()
            .partition(|found| behind.contains(&found.entity) || found.curve.is_some());
        for group in [&mut first, &mut last] {
            group.sort_by(|a, b| a.distance.total_cmp(&b.distance));
        }
        first.append(&mut last);
        first
    }

    /// The point or, with `curves`, the curve nearest to `query` and at most `radius` away.
    pub fn pick_nearest_of(
        sketch: &Sketch2D,
        query: [f64; 2],
        radius: f64,
        curves: bool,
    ) -> Option<SketchPickWitness> {
        let near = entities_near(sketch, query, radius).into_iter();
        near.filter(|found| found.curve.is_some() == curves)
            .min_by(|a, b| a.distance.total_cmp(&b.distance))
    }

    /// Sample one curve or text for display, one polyline for each path, with at most
    /// `deflection` between a curve and its chords.
    /// Example: a straight line gives one path with its two ends.
    pub fn sample_entity(
        sketch: &Sketch2D,
        entity: SketchEntityId,
        deflection: f64,
    ) -> Result<Vec<Vec<[f64; 2]>>, String> {
        use planar_curve::sketch::{SketchDisplayPrimitive, sample_sketch_entity};
        let sampled = sample_sketch_entity(sketch, entity, display_sampling(deflection))?;
        Ok(match sampled.primitive {
            SketchDisplayPrimitive::Curve(points) => vec![points],
            SketchDisplayPrimitive::Point(point) => vec![vec![point, point]],
            SketchDisplayPrimitive::GlyphEdges(paths) => paths,
        })
    }

    /// The text whose letters have `query` in the rectangle around them. A person clicks at a
    /// text, not at the thin border of a letter.
    ///
    /// # Example
    /// ```
    /// use oblikovati_sketch::{Sketch2D, SketchKernelService};
    /// let sketch = Sketch2D::default();
    /// assert_eq!(SketchKernelService::text_at(&sketch, [0.0; 2]), None);
    /// ```
    pub fn text_at(sketch: &Sketch2D, query: [f64; 2]) -> Option<SketchEntityId> {
        let around = |id: SketchEntityId| {
            let paths = Self::sample_entity(sketch, id, TEXT_PICK_DEFLECTION).ok()?;
            let points = || paths.iter().flatten();
            let inside = |axis: usize| {
                let low = points().any(|at| at[axis] <= query[axis]);
                low && points().any(|at| at[axis] >= query[axis])
            };
            (inside(0) && inside(1)).then_some(id)
        };
        sketch.texts().iter().find_map(|text| around(text.id))
    }

    /// Sample all curves and text of a sketch for display, one polyline for each path.
    pub fn sample_curves(sketch: &Sketch2D, deflection: f64) -> Result<Vec<Vec<[f64; 2]>>, String> {
        use planar_curve::sketch::{SketchDisplayPrimitive, sample_sketch_display};
        let report = sample_sketch_display(sketch, display_sampling(deflection))?;
        let paths = report.entities.into_iter().map(|it| match it.primitive {
            SketchDisplayPrimitive::Curve(points) => vec![points],
            SketchDisplayPrimitive::GlyphEdges(paths) => paths,
            SketchDisplayPrimitive::Point(_) => Vec::new(),
        });
        Ok(paths.flatten().collect())
    }

    /// The point of a segment that is nearest to an endless line with a unit direction.
    ///
    /// # Example
    /// ```
    /// let down = [[1.0, 5.0, 9.0], [0.0, 0.0, -1.0]];
    /// let at = oblikovati_sketch::SketchKernelService::nearest_on_segment(down, [0.0; 3], [4.0, 0.0, 0.0]);
    /// assert_eq!(at, [1.0, 0.0, 0.0]);
    /// ```
    pub fn nearest_on_segment(line: [[f64; 3]; 2], start: [f64; 3], end: [f64; 3]) -> [f64; 3] {
        let [origin, direction] = line;
        let dot = |a: [f64; 3], b: [f64; 3]| a[0] * b[0] + a[1] * b[1] + a[2] * b[2];
        let across = |from: [f64; 3], to: [f64; 3]| {
            let vector: [f64; 3] = std::array::from_fn(|i| to[i] - from[i]);
            let along = dot(vector, direction);
            std::array::from_fn(|i| vector[i] - direction[i] * along)
        };
        let (side, offset) = (across(start, end), across(start, origin));
        let at = dot(offset, side) / dot(side, side);
        // A segment along the view is one point on the screen, thus each of its points is correct.
        let at = if at.is_finite() {
            at.clamp(0.0, 1.0)
        } else {
            0.0
        };
        std::array::from_fn(|i| start[i] + (end[i] - start[i]) * at)
    }

    /// Pick the smallest bounded 2D profile region containing or within `tolerance` of `point`.
    pub fn pick_profile_at(
        sketch: &Sketch2D,
        point: [f64; 2],
        tolerance: f64,
    ) -> Result<Option<SolvedSketchProfile>, SketchRegionFailure> {
        sketch_region::sketch_region_pick_near_excluding(sketch, point, tolerance, &[])
    }

    /// Resolve a spline entity into its analytic [`PlanarSplineDefinition`] if it is a spline.
    pub fn resolve_spline_definition(
        sketch: &Sketch2D,
        entity: SketchEntityId,
    ) -> Result<Option<PlanarSplineDefinition>, String> {
        let resolved = planar_curve::sketch::resolve_sketch_curve(sketch, entity)
            .map_err(|cause| cause.to_string())?;
        Ok(match resolved.geometry {
            planar_curve::PlanarGeometry::Spline(def) => Some(def),
            _ => None,
        })
    }

    /// Compute the exact analytic 2D bounding box `(min, max)` for one sketch curve entity.
    pub fn curve_bounds_2d(
        sketch: &Sketch2D,
        entity: SketchEntityId,
    ) -> Result<([f64; 2], [f64; 2]), String> {
        let index = sketch.read_index();
        let domain = planar_curve::sketch::SketchLineDomain::Segment;
        let resolved = planar_curve::sketch::shape::resolve(&index, entity, domain, f64::MAX)
            .map_err(|cause| cause.to_string())?;
        let curve = planar_curve::construct::build_curve(&resolved.definition)
            .map_err(|c| c.to_string())?;
        native_curve_bounds(&curve)
    }
}

fn native_curve_bounds(
    curve: &planar_curve::construct::CurveHandle,
) -> Result<([f64; 2], [f64; 2]), String> {
    let carrier = curve
        .get()
        .ok_or_else(|| "curve bounds: expected a native analytic curve".to_string())?;
    let mut bounds = martensite_tkmath::bnd::BoundingBox2::default();
    martensite_tkgeombase::bnd_lib::Add2dCurve::add_optimal(
        curve,
        carrier.first_parameter(),
        carrier.last_parameter(),
        0.0,
        &mut bounds,
    )
    .map_err(|cause| cause.to_string())?;
    let [x_min, y_min, x_max, y_max] = bounds.get().map_err(|cause| cause.to_string())?;
    Ok(([x_min, y_min], [x_max, y_max]))
}

impl SketchKernelService {
    /// Verify circular or elliptical curve sampling fits within `max_points`.
    pub fn require_round_sampling_capacity(
        radius: f64,
        deflection: f64,
        max_points: u32,
    ) -> Result<(), String> {
        planar_curve::sketch::sampling::require_round_sampling_capacity(
            radius, deflection, max_points,
        )
    }

    /// Measure the closest distance from `query` to one authored 2D sketch curve entity.
    pub fn pick_entity_distance(
        sketch: &Sketch2D,
        entity: SketchEntityId,
        query: [f64; 2],
    ) -> Result<f64, String> {
        let witness = Self::pick_entity(sketch, entity, query).map_err(|c| c.to_string())?;
        Ok(witness.distance)
    }
}

/// A curve covers the points on it, thus a point comes before each curve.
fn points_first(a: &SketchPickWitness, b: &SketchPickWitness) -> std::cmp::Ordering {
    let on_curve = a.curve.is_some().cmp(&b.curve.is_some());
    on_curve.then(a.distance.total_cmp(&b.distance))
}

/// The entities, and the defining points that are not at the place of a point entity.
fn with_defining_points(sketch: &Sketch2D, query: [f64; 2], radius: f64) -> Vec<SketchPickWitness> {
    let mut near = entities_near(sketch, query, radius);
    for point in defining_points_near(sketch, query, radius) {
        let known = |other: &SketchPickWitness| {
            let [dx, dy] = [0, 1].map(|axis| other.position[axis] - point.position[axis]);
            other.curve.is_none() && dx.hypot(dy) <= GEOMETRIC_COINCIDENCE_TOL
        };
        if !near.iter().any(known) {
            near.push(point);
        }
    }
    near
}

/// The control vertices that are farther than the curve of their spline. The curve does not go
/// through them, thus it does not cover them.
fn vertices_behind_curve(
    sketch: &Sketch2D,
    near: &[SketchPickWitness],
) -> BTreeSet<SketchEntityId> {
    let curves = near.iter().filter(|found| found.curve.is_some());
    let behind = curves.flat_map(|curve| {
        let vertices = sketch.vertices_beside(curve.entity);
        let far = near.iter().filter(|it| it.distance > curve.distance);
        let far = far.map(|it| it.entity);
        far.filter(move |entity| vertices.contains(entity))
    });
    behind.collect()
}

fn entities_near(sketch: &Sketch2D, query: [f64; 2], radius: f64) -> Vec<SketchPickWitness> {
    entities_at(sketch, sketch.entity_ids(), query, radius)
}

/// The points that belong to curves and are not entities of the sketch themselves.
fn defining_points_near(sketch: &Sketch2D, query: [f64; 2], radius: f64) -> Vec<SketchPickWitness> {
    let mut skipped: BTreeSet<_> = sketch.entity_ids().iter().copied().collect();
    skipped.extend(sketch.hidden_control_vertices());
    let points = sketch.points().iter().map(|point| point.id);
    let owned: Vec<_> = points.filter(|id| !skipped.contains(id)).collect();
    entities_at(sketch, &owned, query, radius)
}

/// A curve that the kernel cannot measure is not selectable, and the others stay selectable.
fn entities_at(
    sketch: &Sketch2D,
    entities: &[SketchEntityId],
    query: [f64; 2],
    radius: f64,
) -> Vec<SketchPickWitness> {
    let options = planar_curve::PlanarPickOptionsV1::default();
    let Ok(pick) = planar_curve::sketch::SketchPickQuery::new(sketch, query, options) else {
        return Vec::new();
    };
    entities
        .iter()
        .filter_map(|id| pick.candidate(*id).ok())
        .filter(|found| found.distance <= radius)
        .collect()
}

fn display_sampling(deflection: f64) -> planar_curve::sketch::SketchSamplingOptionsV1 {
    planar_curve::sketch::SketchSamplingOptionsV1 {
        working_scale: 1.0,
        deflection,
        maximum_curve_points: MAXIMUM_CURVE_POINTS,
    }
}
