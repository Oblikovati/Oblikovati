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
/// Measure vertex, edge, and face tolerances on `shape` and verify they stay within `maximum`.
pub fn measured_tolerances(
    shape: &Shape,
    maximum: f64,
    context: &str,
) -> Result<PrismAchievedTolerance, EvaluationFailure> {
    Ok(PrismAchievedTolerance {
        vertex: measure_kind_tolerance(shape, ShapeEnum::Vertex, maximum, context)?,
        edge: measure_kind_tolerance(shape, ShapeEnum::Edge, maximum, context)?,
        face: measure_kind_tolerance(shape, ShapeEnum::Face, maximum, context)?,
    })
}

fn measure_kind_tolerance(
    shape: &Shape,
    kind: ShapeEnum,
    maximum: f64,
    context: &str,
) -> Result<f64, EvaluationFailure> {
    let tol = BRepTool::max_tolerance(shape, kind).map_err(|cause| {
        Phase::Validation.native(Entity::Body, format!("{context} {kind:?} tolerance"), cause)
    })?;
    if !tol.is_finite() || !(0.0..=maximum).contains(&tol) {
        return Err(Phase::Validation.refused(
            Kind::ToleranceExceeded,
            Entity::Body,
            format!("{context} {kind:?} tolerance {tol}: expected a finite value in 0..={maximum}"),
        ));
    }
    Ok(tol)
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
    let shape = copier.shape().map_err(|c| {
        Phase::Copy.native(
            Entity::Body,
            format!("{context}: expected a completed B-rep"),
            c,
        )
    })?;
    if shape.is_partner(source) {
        let msg = format!("{context}: expected detached root topology");
        return Err(Phase::Copy.refused(Kind::InvalidResult, Entity::Body, msg));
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
    let mut fast = GProps::new();
    let eps = crate::tolerances::ANALYTIC_VOLUME_EPS;
    let achieved = BRepGProp::volume_properties_eps(shape, &mut fast, eps, true, false).ok()?;
    let converged =
        achieved.is_finite() && achieved <= eps && fast.mass().is_finite() && fast.mass() > 0.0;
    converged.then_some(fast)
}

/// Retain native analytic integration causes; example: `volume_properties(shape, "prism")?`.
pub fn volume_properties(shape: &Shape, context: &str) -> Result<GProps, EvaluationFailure> {
    if let Some(fast) = try_high_span_volume_properties(shape) {
        return Ok(fast);
    }
    let mut properties = GProps::new();
    // Analytic integration explicitly disables the kernel's triangulation path.
    BRepGProp::volume_properties(shape, &mut properties, true, false, false).map_err(|cause| {
        Phase::Measurement.native(
            Entity::Body,
            format!("{context}: expected analytic properties"),
            cause,
        )
    })?;
    Ok(properties)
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
