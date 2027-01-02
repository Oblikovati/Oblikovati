// SPDX-License-Identifier: GPL-2.0-only
//! Read the `features.add` arguments of Curve on Surface.
use super::{super::source_args::SourceArgs, MODES};
use crate::{
    feature::surfacing_feature::{
        SurfaceCurvePoints, SurfaceCurveShape, SurfacingGeometryRef, SurfacingInputRefs,
        SurfacingOperation, surface_and_trim,
    },
    features::{
        add_registry::AddedFeature,
        arg_schema::{ArgTable, NO_ARGS},
        spec::prelude::*,
        wire_surfacing_refs::{finalize_with_refs, live_sources, surface_reference},
    },
    surfacing::{primary_surfaces::NurbsSurfacePatch, trim_extend::foot_on_patch},
    tolerances::DEFAULT_DISPLAY_CHORDAL_TOL_CM,
};
use oblikovati_api::wire::featureargs::{CurveOnSurface, KIND_CURVE_ON_SURFACE};
use serde_json::Value;

const DEFAULT_DEGREE: usize = 3;
/// The curve kernel has no higher degree.
const MOST_DEGREE: usize = 7;
const USAGES: [(&str, &str); 2] = [("Geometry", "geometry"), ("Visual", "visual")];

type WirePoints = Option<Vec<Option<Vec<f64>>>>;

pub(crate) const SURFACE_CURVE_ARGS: ArgTable = ArgTable {
    integer: &["degree"],
    text: &["mode", "usage"],
    boolean: &["closed"],
    list: &["uvPoints", "points"],
    object: &["surface"],
    ..NO_ARGS
};

/// Draw a curve on a surface of the part.
pub(crate) fn add_surface_curve(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    args: &Value,
) -> AddedFeature {
    let kind = KIND_CURVE_ON_SURFACE;
    let source = SourceArgs { args, kind };
    let request: CurveOnSurface =
        serde_json::from_value(args.clone()).map_err(|cause| refuse("arguments", cause))?;
    let surface = surface_reference(doc, eval, &request.surface, &source.label("surface"))?;
    let made = drawn_curve(doc, eval, source, (&request, &surface))?;
    let refs = SurfacingInputRefs {
        body_refs: vec![surface],
        ..Default::default()
    };
    finalize_with_refs(doc, kind, made, refs)
}

fn drawn_curve(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    source: SourceArgs<'_>,
    (request, surface): (&CurveOnSurface, &SurfacingGeometryRef),
) -> Result<SurfacingOperation, DomainError> {
    let sources = live_sources(doc, eval, [surface])?;
    let found = surface_and_trim(&sources, surface, doc.first_rolled_back());
    let (patch, _) = found.map_err(|cause| refuse("surface", cause))?;
    let shape = curve_shape(source, request, &patch)?;
    let made = shape.on(&patch).map_err(|cause| refuse("points", cause))?;
    let (curve, max_distance) = made;
    Ok(SurfacingOperation::CurveOnSurface {
        shape,
        curve,
        max_distance,
    })
}

fn refuse(field: &str, cause: impl std::fmt::Display) -> DomainError {
    wire_err(format!("{KIND_CURVE_ON_SURFACE}.{field}"), cause)
}

fn curve_shape(
    source: SourceArgs<'_>,
    request: &CurveOnSurface,
    patch: &NurbsSurfacePatch,
) -> Result<SurfaceCurveShape, DomainError> {
    let mode = named(source, "mode", &MODES)?;
    Ok(SurfaceCurveShape {
        uv_points: parameters(request, patch)?,
        mode: match mode == MODES[1].1 {
            true => SurfaceCurvePoints::ControlPoints,
            false => SurfaceCurvePoints::EditPoints,
        },
        degree: degree(source)?,
        closed: request.closed,
        visual: named(source, "usage", &USAGES)? == USAGES[1].1,
    })
}

/// The first name is the default.
fn named(
    source: SourceArgs<'_>,
    key: &str,
    names: &[(&str, &'static str)],
) -> Result<&'static str, DomainError> {
    match source.text(key) {
        None => Ok(names[0].1),
        Some(_) => source.choice(key, names),
    }
}

fn degree(source: SourceArgs<'_>) -> Result<usize, DomainError> {
    let degree = source.count("degree", DEFAULT_DEGREE)?;
    match (1..=MOST_DEGREE).contains(&degree) {
        true => Ok(degree),
        false => Err(refuse(
            "degree",
            format!("1 to {MOST_DEGREE}, got {degree}"),
        )),
    }
}

fn parameters(
    request: &CurveOnSurface,
    patch: &NurbsSurfacePatch,
) -> Result<Vec<[f64; 2]>, DomainError> {
    let on_surface = coordinates::<2>("uvPoints", &request.uv_points)?;
    let in_space = coordinates::<3>("points", &request.points)?;
    let (field, found) = match (on_surface.is_empty(), in_space.is_empty()) {
        (false, true) => ("uvPoints", on_surface),
        (true, false) => ("points", feet(patch, in_space)?),
        _ => return Err(refuse("points", "uvPoints or points, and not both")),
    };
    match found.len() {
        0 | 1 => Err(refuse(field, "two points or more, got one")),
        _ => Ok(found),
    }
}

fn feet(patch: &NurbsSurfacePatch, points: Vec<[f64; 3]>) -> Result<Vec<[f64; 2]>, DomainError> {
    points.into_iter().map(|point| foot(patch, point)).collect()
}

/// A click gives a place on the drawn surface, which is near the exact surface.
fn foot(patch: &NurbsSurfacePatch, point: [f64; 3]) -> Result<[f64; 2], DomainError> {
    let (uv, distance) = foot_on_patch(patch, point);
    match distance <= DEFAULT_DISPLAY_CHORDAL_TOL_CM {
        true => Ok(uv),
        false => Err(refuse(
            "points",
            format!("a point on the surface, got {point:?}, which is {distance} cm from it"),
        )),
    }
}

fn coordinates<const N: usize>(
    field: &str,
    points: &WirePoints,
) -> Result<Vec<[f64; N]>, DomainError> {
    let read = |point: &Option<Vec<f64>>| {
        let given = point.clone().unwrap_or_default();
        <[f64; N]>::try_from(given)
            .map_err(|given| refuse(field, format!("points of {N} numbers, got {given:?}")))
    };
    points.iter().flatten().map(read).collect()
}
