// SPDX-License-Identifier: GPL-2.0-only
//! Read the `features.add` arguments of Curve Planarize.
use super::{
    super::{
        curve_input::followed_curves,
        keep_source::with_kept_source,
        source_args::{SourceArgs, finalize_from_sources},
    },
    KIND_PLANARIZE, NORMALS, PRINCIPAL_PLANES, PROJECTIONS,
};
use crate::{
    feature::surfacing_feature::{
        CurveEditRecipe, SurfacingCurveKind, SurfacingEvalOptions, SurfacingOperation,
    },
    features::{
        add_registry::AddedFeature,
        arg_schema::{ArgTable, NO_ARGS},
        spec::prelude::*,
    },
};
use serde_json::Value;

pub(crate) const PLANARIZE_ARGS: ArgTable = ArgTable {
    text: &["plane"],
    boolean: &["lockEnds", "keepOriginals"],
    list: &["viewDirection"],
    object: &["curve"],
    choice: &[
        (
            "projection",
            &[
                PROJECTIONS[0].1,
                PROJECTIONS[1].1,
                PROJECTIONS[2].1,
                PROJECTIONS[3].1,
            ],
        ),
        (
            "principalPlane",
            &[
                PRINCIPAL_PLANES[0].1,
                PRINCIPAL_PLANES[1].1,
                PRINCIPAL_PLANES[2].1,
            ],
        ),
    ],
    ..NO_ARGS
};

/// Make a flat curve from a curve of the part; `projection` names what gives the plane.
pub(crate) fn add_flat_curve(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    args: &Value,
) -> AddedFeature {
    let source = SourceArgs {
        args,
        kind: KIND_PLANARIZE,
    };
    let recipe = recipe(source)?;
    let (curve, mut refs) = followed_curves(doc, eval, source, ("curve", &[]))?;
    refs.face_refs.extend(source.plane(doc, "plane")?);
    let kind = SurfacingCurveKind::PlanarizeCurve;
    let op = SurfacingOperation::Curve3D { kind, curve };
    let opts = (Some(recipe), SurfacingEvalOptions::default());
    let made = finalize_from_sources((doc, eval), KIND_PLANARIZE, op, refs, opts)?;
    with_kept_source(doc, source, made)
}

/// Read the arguments of one projection, and refuse the arguments of the others.
fn recipe(source: SourceArgs<'_>) -> Result<CurveEditRecipe, DomainError> {
    let projection = match source.text("projection") {
        None => "best",
        Some(_) => source.choice("projection", &PROJECTIONS)?,
    };
    let normal = given_normal(source, projection)?;
    Ok(CurveEditRecipe::Planarize {
        plane_origin: None,
        plane_normal: normal,
        lock_ends: projection == "best" && source.switch("lockEnds", true)?,
        from_view: projection == "view",
    })
}

/// The normal that the projection gives. The best plane and a selected plane give none here.
fn given_normal(source: SourceArgs<'_>, projection: &str) -> Result<Option<[f64; 3]>, DomainError> {
    let only = |own| source.only(&["curve", "projection", "keepOriginals", own]);
    match projection {
        "axis" => only("principalPlane").and_then(|()| principal_normal(source).map(Some)),
        "view" => only("viewDirection").and_then(|()| view_normal(source).map(Some)),
        "plane" => {
            only("plane")?;
            source.required("plane").map(|_| None)
        }
        _ => only("lockEnds").map(|()| None),
    }
}

fn principal_normal(source: SourceArgs<'_>) -> Result<[f64; 3], DomainError> {
    let name = source.choice("principalPlane", &PRINCIPAL_PLANES)?;
    let place = PRINCIPAL_PLANES
        .iter()
        .position(|(_, plane)| *plane == name);
    Ok(NORMALS[place.unwrap_or_default()])
}

fn view_normal(source: SourceArgs<'_>) -> Result<[f64; 3], DomainError> {
    let direction = source.vector("viewDirection")?;
    direction.ok_or_else(|| {
        wire_err(
            source.label("viewDirection"),
            "three numbers: it is missing",
        )
    })
}
