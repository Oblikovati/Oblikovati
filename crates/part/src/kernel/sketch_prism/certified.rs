// SPDX-License-Identifier: GPL-2.0-only
//! Convert current document-owned sketch identities to the released profile operation.
use super::*;
use crate::feature::FeatureId;
use crate::feature::sketch_prism::ResolvedSketchPrism;
use martensite_tkbo::profile_extrusion::{
    ProfileCurve, ProfileCurveId, ProfileVertex, ProfileVertexId, Resolution,
};
use std::collections::BTreeMap;

pub(crate) fn evaluate_feature(
    input: ResolvedSketchPrism<'_>,
    resolution: crate::kernel::PrismResolutionPolicy,
    feature: FeatureId,
) -> Result<
    (
        crate::kernel::CertifiedPrismSnapshot,
        crate::kernel::PrismResolution,
    ),
    EvaluationFailure,
> {
    let sketch = input.sketch.sketch.id();
    let resolution = resolution
        .for_sketch(&input.sketch)
        .map_err(|error| error.for_feature(feature))?;
    let result = evaluate(input, resolution.kernel())
        .map_err(|error| error.with_sketch_identity(sketch).for_feature(feature))?;
    Ok((result, resolution))
}

/// Evaluate a current, converged saved prism with an explicit modelling resolution.
/// Example: `retain_certified_sketch_prism(&document, &definition, resolution)?`.
#[cfg_attr(
    not(test),
    expect(
        dead_code,
        reason = "an entry point of the kernel tests against the OCCT oracle"
    )
)]
pub fn retain_certified_sketch_prism<S: crate::eval_source::PartEvalSource + ?Sized>(
    document: &S,
    definition: &SketchPrismDefinition,
    resolution: Resolution,
) -> Result<crate::kernel::CertifiedPrismSnapshot, EvaluationFailure> {
    let document = document.to_part_eval_snapshot();
    let resolved = definition.resolve(&document).map_err(|cause| {
        Phase::Input
            .refused(Kind::InvalidInput, Entity::Body, cause.to_string())
            .with_sketch_identity(definition.sketch())
    })?;
    let sketch = resolved.sketch.sketch.id();
    evaluate(resolved, resolution)
        .map_err(|cause| cause.for_sketch(sketch, format!("document sketch {sketch:?}")))
}

pub(crate) fn evaluate(
    input: ResolvedSketchPrism<'_>,
    resolution: Resolution,
) -> Result<crate::kernel::CertifiedPrismSnapshot, EvaluationFailure> {
    if !input.additional_outputs.is_empty() {
        let msg = "single-body extrusion: expected one output".into();
        return Err(Phase::Input.refused(Kind::InvalidInput, Entity::Body, msg));
    }
    let plane = input.sweep_start;
    let (profile, sources) = super::regions::input::profile(input.sketch.sketch.geometry(), plane)?;
    let (profile, selection) =
        resolve_thin_selection(&profile, input.selection, input.thin_feature, resolution)?;
    let vector = crate::kernel::prism::placement::model_displacement(plane, input.displacement)?;
    let taper = crate::kernel::prism::PrismTaper::new(plane, vector, input.taper_radians);
    let mut result = crate::kernel::prism::retain_certified_tapered_prism(
        &profile,
        &selection,
        [vector.x(), vector.y(), vector.z()],
        resolution,
        taper,
    )?;
    result.vertex_sources = sources;
    Ok(result)
}

fn resolve_thin_selection(
    profile: &martensite_tkbo::profile_extrusion::SketchProfile,
    selection: &crate::feature::sketch_prism::SketchPrismSelection,
    thin_feature: Option<crate::feature::thin_feature::ResolvedThinFeature>,
    resolution: Resolution,
) -> Result<
    (
        martensite_tkbo::profile_extrusion::SketchProfile,
        crate::feature::sketch_prism::SketchPrismSelection,
    ),
    EvaluationFailure,
> {
    match thin_feature {
        Some(thin) => super::thin_profile::build_thin_profile(profile, selection, thin, resolution),
        None => Ok((profile.clone(), selection.clone())),
    }
}

pub(crate) fn evaluate_feature_outputs(
    input: ResolvedSketchPrism<'_>,
    policy: crate::kernel::PrismResolutionPolicy,
    feature: FeatureId,
) -> Result<
    (
        Vec<crate::kernel::CertifiedPrismSnapshot>,
        crate::kernel::PrismResolution,
    ),
    EvaluationFailure,
> {
    let sketch = input.sketch.sketch.id();
    let failure =
        |cause: EvaluationFailure| cause.with_sketch_identity(sketch).for_feature(feature);
    let resolution = policy.for_sketch(&input.sketch).map_err(failure)?;
    let plane = input.sweep_start;
    let (profile, sources) =
        super::regions::input::profile(input.sketch.sketch.geometry(), plane).map_err(failure)?;
    let vector = crate::kernel::prism::placement::model_displacement(plane, input.displacement)
        .map_err(failure)?;
    let taper = crate::kernel::prism::PrismTaper::new(plane, vector, input.taper_radians);
    if let Some(thin) = input.thin_feature {
        let mut bodies = Vec::with_capacity(1 + input.additional_outputs.len());
        for sel in std::iter::once(input.selection)
            .chain(input.additional_outputs.iter().map(|o| &o.selection))
        {
            let (thin_prof, thin_sel) =
                super::thin_profile::build_thin_profile(&profile, sel, thin, resolution.kernel())
                    .map_err(failure)?;
            let mut body = crate::kernel::prism::retain_certified_tapered_prism(
                &thin_prof,
                &thin_sel,
                [vector.x(), vector.y(), vector.z()],
                resolution.kernel(),
                taper,
            )
            .map_err(failure)?;
            body.vertex_sources = sources.clone();
            bodies.push(body);
        }
        return Ok((bodies, resolution));
    }
    let selections = std::iter::once(input.selection).chain(
        input
            .additional_outputs
            .iter()
            .map(|output| &output.selection),
    );
    let mut bodies = crate::kernel::prism::retain_certified_tapered_prisms(
        &profile,
        selections,
        [vector.x(), vector.y(), vector.z()],
        resolution.kernel(),
        taper,
    )
    .map_err(failure)?;
    for body in &mut bodies {
        body.vertex_sources = sources.clone();
    }
    Ok((bodies, resolution))
}

pub(super) fn profile_line(
    sketch: &crate::sketch::Sketch2D,
    directed: SketchDirectedCurve,
    coincidence: &super::incidence::CoincidentPoints,
    vertices: &mut BTreeMap<ProfileVertexId, ProfileVertex>,
) -> Result<ProfileCurve, EvaluationFailure> {
    let (line_id, [a, b]) = boundary::require_boundary_line(sketch, directed.curve)?;
    let start = profile_vertex(coincidence, vertices, a)?;
    let end = profile_vertex(coincidence, vertices, b)?;
    Ok(ProfileCurve::Line {
        id: ProfileCurveId(line_id.0),
        start,
        end,
    })
}
pub(super) fn profile_vertex(
    coincidence: &super::incidence::CoincidentPoints,
    vertices: &mut BTreeMap<ProfileVertexId, ProfileVertex>,
    id: crate::sketch::SketchEntityId,
) -> Result<ProfileVertexId, EvaluationFailure> {
    let point = coincidence.vertex(id)?;
    let identity = ProfileVertexId(point.id.0);
    vertices.insert(
        identity,
        ProfileVertex {
            id: identity,
            point: point.position,
        },
    );
    Ok(identity)
}
