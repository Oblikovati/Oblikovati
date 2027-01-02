// SPDX-License-Identifier: GPL-2.0-only
//! Read the `features.add` arguments of Contour.
use super::{super::source_args::SourceArgs, RANGE, STEP};
use crate::{
    eval::EvaluatedPart,
    feature::surfacing_feature::{
        SectionPlanes, SurfacingGeometryRef, SurfacingInputRefs, SurfacingOperation,
        sectioned_surfaces,
    },
    features::{
        add_registry::AddedFeature,
        arg_schema::{ArgTable, NO_ARGS},
        spec::prelude::*,
        wire_plane_ref::resolve_origin_or_work_plane,
        wire_surfacing_refs::{
            finalize_with_refs, live_sources, surface_reference, surface_reference_in,
        },
        wire_surfacing_trim::plane_reference,
    },
};
use oblikovati_api::wire::featureargs::{
    ContourSections, KIND_CONTOUR_SECTIONS, SurfacingEntityRef,
};
use serde_json::Value;

const DEFAULT_STEP_CM: f64 = 1.0;
const UP: [f64; 3] = [0.0, 0.0, 1.0];

pub(crate) const CONTOUR_ARGS: ArgTable = ArgTable {
    integer: &["planeCount"],
    text: &["planeRef", STEP, RANGE[0], RANGE[1]],
    list: &["surfaces", "origin", "normal"],
    ..NO_ARGS
};

/// Cut the surfaces of the part with parallel planes.
pub(crate) fn add_contour(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    args: &Value,
) -> AddedFeature {
    let source = SourceArgs {
        args,
        kind: KIND_CONTOUR_SECTIONS,
    };
    let request: ContourSections =
        serde_json::from_value(args.clone()).map_err(|cause| refuse("arguments", cause))?;
    let surfaces = request.surfaces.unwrap_or_default();
    let refs = SurfacingInputRefs {
        body_refs: surface_references(doc, eval, &surfaces)?,
        ..plane_input(doc, eval, source)?
    };
    let planes = planes_of_request(doc, source)?;
    let made = cut_sources(doc, eval, planes, &refs)?;
    finalize_with_refs(doc, KIND_CONTOUR_SECTIONS, made, refs)
}

fn plane_input(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    source: SourceArgs<'_>,
) -> Result<SurfacingInputRefs, DomainError> {
    let evaluated = eval.evaluate(doc)?;
    let plane = plane_source(doc, &evaluated, source)?;
    Ok(SurfacingInputRefs {
        face_refs: plane.into_iter().collect(),
        ..Default::default()
    })
}

fn cut_sources(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    mut planes: SectionPlanes,
    refs: &SurfacingInputRefs,
) -> Result<SurfacingOperation, DomainError> {
    let sources = live_sources(doc, eval, refs.geometry())?;
    let before = doc.first_rolled_back();
    let surfaces = sectioned_surfaces(&mut planes, refs, &sources, before);
    let curves = surfaces.and_then(|surfaces| planes.cut(&surfaces));
    let curves = curves.map_err(|cause| refuse("sections", cause))?;
    Ok(SurfacingOperation::ContourSections { planes, curves })
}

fn is_given(source: SourceArgs<'_>, key: &str) -> bool {
    source.args.get(key).is_some_and(|given| !given.is_null())
}

fn refuse(field: &str, cause: impl std::fmt::Display) -> DomainError {
    wire_err(format!("{KIND_CONTOUR_SECTIONS}.{field}"), cause)
}

fn surface_references(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    surfaces: &[SurfacingEntityRef],
) -> Result<Vec<SurfacingGeometryRef>, DomainError> {
    if surfaces.is_empty() {
        return Err(refuse("surfaces", "one surface or more, got none"));
    }
    let mut read = |(place, surface): (usize, _)| {
        let label = format!("{KIND_CONTOUR_SECTIONS}.surfaces[{place}]");
        surface_reference(doc, eval, surface, &label)
    };
    surfaces.iter().enumerate().map(&mut read).collect()
}

/// A work plane, or else the key of a flat face.
pub(in crate::features::surfacing_slices) fn plane_source(
    doc: &PartDocument,
    evaluated: &EvaluatedPart,
    source: SourceArgs<'_>,
) -> Result<Option<SurfacingGeometryRef>, DomainError> {
    let Some(plane) = source.text("planeRef") else {
        return Ok(None);
    };
    if is_given(source, "origin") || is_given(source, "normal") {
        let cause = "a plane, or an origin with a normal, not both";
        return Err(wire_err(source.label("planeRef"), cause));
    }
    let label = source.label("planeRef");
    if let Ok(found) = resolve_origin_or_work_plane(doc, plane, &label) {
        return plane_reference(doc, found).map(Some);
    }
    surface_reference_in((doc, evaluated), &face_with_key(plane), &label).map(Some)
}

fn face_with_key(key: &str) -> SurfacingEntityRef {
    SurfacingEntityRef {
        reference_key: key.to_owned(),
        ..Default::default()
    }
}

pub(in crate::features::surfacing_slices) fn planes_of_request(
    doc: &PartDocument,
    source: SourceArgs<'_>,
) -> Result<SectionPlanes, DomainError> {
    let [origin, normal] = ["origin", "normal"].map(|key| source.vector(key));
    let planes = SectionPlanes {
        origin: origin?.unwrap_or_default(),
        normal: normal?.unwrap_or(UP),
        step: source.length_or(doc, STEP, DEFAULT_STEP_CM)?,
        count: source.count("planeCount", 1)?,
        range: section_range(doc, source)?,
    };
    let checked = planes.offsets();
    checked.map_err(|cause| wire_err(source.label("planes"), cause))?;
    Ok(planes)
}

fn section_range(
    doc: &PartDocument,
    source: SourceArgs<'_>,
) -> Result<Option<[f64; 2]>, DomainError> {
    match RANGE.map(|end| source.text(end)) {
        [None, None] => Ok(None),
        [Some(_), Some(_)] if is_given(source, "planeCount") => {
            let cause = "a count or a range, not both";
            Err(wire_err(source.label("planeCount"), cause))
        }
        [Some(_), Some(_)] => {
            let [start, end] = RANGE.map(|end| source.length(doc, end));
            Ok(Some([start?, end?]))
        }
        _ => Err(wire_err(
            source.label("rangeStart"),
            "both ends of the range, got one",
        )),
    }
}
