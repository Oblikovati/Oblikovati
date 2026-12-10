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
/// Retain native analytic integration causes; example: `volume_properties(shape, "prism")?`.
pub fn volume_properties(shape: &Shape, context: &str) -> Result<GProps, EvaluationFailure> {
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
