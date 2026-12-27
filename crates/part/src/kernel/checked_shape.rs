// SPDX-License-Identifier: GPL-2.0-only
//! Shared checked operations preserve native causes before legacy callers render text.
use super::{
    evaluation_failure::{
        EvaluationEntity as Entity, EvaluationFailure, EvaluationFailureKind as Kind,
        EvaluationPhase as Phase,
    },
    prism_types::{PrismAchievedTolerance, ReleaseProbeProperties},
};
use martensite_tkbrep::{brep::BRepTool, topods::Shape};
use martensite_tkernel::standard::Failure;
use martensite_tkg3d::top_abs::ShapeEnum;
use martensite_tkgeombase::gprop::GProps;
use martensite_tktopalgo::{
    brep_builder_api::{BRepBuilderAPICopy, BRepBuilderAPIMakeShape},
    brep_check::BRepCheckAnalyzer,
    brep_gprop::BRepGProp,
};
/// Report whether multi-threaded kernel execution is active on the current platform.
///
/// Native targets use per-thread allocator arenas and scale across worker threads; `wasm32`
/// uses a single global `dlmalloc` spinlock under `+atomics`, where multi-threaded B-rep
/// Boolean, validation, and meshing passes contend on heap allocations (#4337).
pub(crate) fn kernel_parallel_enabled() -> bool {
    #[cfg(target_arch = "wasm32")]
    {
        false
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        true
    }
}

/// Retain mapped validity failures without widening the check; example: `require_geometry(shape, "prism")?`.
pub fn require_geometry(shape: &Shape, context: &str) -> Result<(), EvaluationFailure> {
    let valid = BRepCheckAnalyzer::new(shape, true, kernel_parallel_enabled(), true)
        .and_then(|checker| checker.is_valid())
        .map_err(|cause| {
            Phase::Validation.native(
                Entity::Body,
                format!("{context}: expected geometric validity"),
                cause,
            )
        })?;
    if !valid {
        return Err(Phase::Validation.refused(
            Kind::InvalidGeometry,
            Entity::Body,
            format!("{context}: expected a geometrically valid B-rep"),
        ));
    }
    Ok(())
}
pub fn measured_tolerances(
    shape: &Shape,
    maximum: f64,
    context: &str,
) -> Result<PrismAchievedTolerance, EvaluationFailure> {
    let measure = |kind| {
        let tolerance = BRepTool::max_tolerance(shape, kind).map_err(|cause| {
            Phase::Validation.native(Entity::Body, format!("{context} {kind:?} tolerance"), cause)
        })?;
        if !tolerance.is_finite() || !(0.0..=maximum).contains(&tolerance) {
            return Err(Phase::Validation.refused(
                Kind::ToleranceExceeded,
                Entity::Body,
                format!(
                    "{context} {kind:?} tolerance {tolerance}: expected a finite value in 0..={maximum}"
                ),
            ));
        }
        Ok(tolerance)
    };
    Ok(PrismAchievedTolerance {
        vertex: measure(ShapeEnum::Vertex)?,
        edge: measure(ShapeEnum::Edge)?,
        face: measure(ShapeEnum::Face)?,
    })
}

/// Detach the same native topology, geometry, and mesh; example: `copy_shape(shape, "copy")?`.
pub fn copy_shape(source: &Shape, context: &str) -> Result<BRepBuilderAPICopy, EvaluationFailure> {
    // copy_geom=true is required: a Shape clone retains mutable geometry handles.
    let mut copier = BRepBuilderAPICopy::with_shape(source, true, true).map_err(|cause| {
        Phase::Copy.native(
            Entity::Body,
            format!("{context}: expected detached topology/geometry/mesh"),
            cause,
        )
    })?;
    require_detached_copy(&mut copier, source, context)?;
    Ok(copier)
}
fn require_detached_copy(
    copier: &mut BRepBuilderAPICopy,
    source: &Shape,
    context: &str,
) -> Result<(), EvaluationFailure> {
    let shape = copier.shape().map_err(|cause| {
        Phase::Copy.native(
            Entity::Body,
            format!("{context}: expected a completed B-rep"),
            cause,
        )
    })?;
    if shape.is_partner(source) {
        return Err(Phase::Copy.refused(
            Kind::InvalidResult,
            Entity::Body,
            format!("{context}: expected detached root topology"),
        ));
    }
    Ok(())
}
/// Knot-count threshold above which a BSpline face uses adaptive Gauss-Legendre volume
/// integration and relaxed display angular deflection (#4366).
const HIGH_SPAN_BSPLINE_KNOTS: i32 = 32;

/// Report whether `shape` contains a high-span BSpline face whose knot grid causes
/// nested 2D Gauss-Kronrod or fine-angle NURBS meshing to blow up (#4366).
pub(crate) fn has_high_span_bspline(shape: &Shape) -> bool {
    let Ok(explorer) =
        martensite_tkbrep::topexp::Explorer::new(shape, ShapeEnum::Face, ShapeEnum::Shape)
    else {
        return false;
    };
    explorer
        .into_iter()
        .any(|face| face_is_high_span_bspline(&face))
}

fn face_is_high_span_bspline(face_shape: &Shape) -> bool {
    let Ok(face) = martensite_tkbrep::topods::face(face_shape) else {
        return false;
    };
    let Ok((surface, _)) = BRepTool::surface_with_location(&face) else {
        return false;
    };
    let handle = surface.downcast::<martensite_tkg3d::geom::GeomBSplineSurface>();
    handle
        .get()
        .is_some_and(|bs| bs.nb_u_knots().max(bs.nb_v_knots()) >= HIGH_SPAN_BSPLINE_KNOTS)
}

fn try_high_span_volume_properties(shape: &Shape) -> Option<GProps> {
    if !has_high_span_bspline(shape) {
        return None;
    }
    bounded_volume(shape, true).filter(|properties| properties.mass() > 0.0)
}

/// Integrate each face to a set relative error; `None` if one face does not get there.
fn bounded_volume(shape: &Shape, only_closed: bool) -> Option<GProps> {
    let mut found = GProps::new();
    let eps = crate::tolerances::ANALYTIC_VOLUME_EPS;
    let achieved = BRepGProp::volume_properties_eps(shape, &mut found, eps, only_closed, false);
    let achieved = achieved.ok()?;
    let mass = found.mass();
    (achieved.is_finite() && achieved <= eps && mass.is_finite() && mass != 0.0).then_some(found)
}

/// Measure the volume, the center, and the inertia from the exact faces.
///
/// The direct integration can stop on a face whose cut goes around an opening. The adaptive one
/// measures such a face. If it cannot, the cause of the direct one stays.
/// Example: `measured_volume(&shape, true)?.mass()`.
pub(crate) fn measured_volume(shape: &Shape, only_closed: bool) -> Result<GProps, Failure> {
    let mut found = GProps::new();
    BRepGProp::volume_properties(shape, &mut found, only_closed, false, false)
        .map(|()| found)
        .or_else(|cause| bounded_volume(shape, only_closed).ok_or(cause))
}

/// Retain native analytic integration causes; example: `volume_properties(shape, "prism")?`.
pub fn volume_properties(shape: &Shape, context: &str) -> Result<GProps, EvaluationFailure> {
    if let Some(fast) = try_high_span_volume_properties(shape) {
        return Ok(fast);
    }
    measured_volume(shape, true).map_err(|cause| {
        Phase::Measurement.native(
            Entity::Body,
            format!("{context}: expected analytic properties"),
            cause,
        )
    })
}
/// Check finite analytic results after native integration; example: `analytic_properties(shape, "prism")?`.
pub fn analytic_properties(
    shape: &Shape,
    context: &str,
) -> Result<ReleaseProbeProperties, EvaluationFailure> {
    let properties = volume_properties(shape, context)?;
    super::analytic_body::geometry_integrals(&properties, context)
        .map_err(|message| Phase::Measurement.refused(Kind::InvalidResult, Entity::Body, message))
}
#[cfg(test)]
#[path = "checked_shape_tests.rs"]
mod tests;
