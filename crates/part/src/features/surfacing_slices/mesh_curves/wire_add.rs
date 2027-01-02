// SPDX-License-Identifier: GPL-2.0-only
//! Read the `features.add` arguments of the mesh curves.
use super::{super::source_args::SourceArgs, ALONG, BORDERS, INTERSECT, NORMAL, OPERATIONS};
use crate::{
    feature::surfacing_feature::{
        CurveEditRecipe, MeshCurveTool, SurfacingEvalOptions, SurfacingGeometryRef,
        SurfacingInputRefs, SurfacingOperation, curves_on_meshes,
    },
    features::{
        add_registry::AddedFeature,
        arg_schema::{ArgTable, contract::fields_of},
        spec::prelude::*,
        surfacing_slices::{curve_input::CurveInputs, surface_repair::listed_numbers},
        wire_surfacing_refs::{finalize_surfacing_def, live_snapshot, surface_reference},
    },
    vec3,
};
use oblikovati_api::wire::featureargs::{self, KIND_MESH_CURVES, SurfacingEntityRef};
use serde_json::Value;

const OTHERS: &str = "others";
const DIRECTION: &str = "direction";
const EYE: &str = "eye";

pub(crate) const MESH_CURVE_ARGS: ArgTable = ArgTable {
    choice: &[("operation", &[ALONG, NORMAL, INTERSECT, BORDERS])],
    limited: &[
        ("tangentLineDistance", &[]),
        ("samplingFactor", &[]),
        ("featureCurve", &[]),
    ],
    ..ArgTable::of(fields_of::<featureargs::MeshCurves>)
};

/// Make curves from meshes of the part; example: `add_mesh_curves(doc, eval, &args)?`.
pub(crate) fn add_mesh_curves(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    args: &Value,
) -> AddedFeature {
    let kind = KIND_MESH_CURVES;
    let source = SourceArgs { args, kind };
    let operation = source.choice("operation", &OPERATIONS)?;
    only_own_keys(source, operation)?;
    let (tool, refs) = sources((doc, eval), source, operation)?;
    let is_linked = source.switch("linked", matches!(operation, ALONG | NORMAL))?;
    let made = curves_now((doc, eval), &tool, &refs)?;
    let refs = match is_linked {
        true => refs,
        false => SurfacingInputRefs::default(),
    };
    let recipe = Some(CurveEditRecipe::OnMesh { tool });
    let options = SurfacingEvalOptions::default();
    finalize_surfacing_def(doc, kind, made, refs, recipe, options)
}

fn curves_now(
    (doc, eval): Part<'_>,
    tool: &MeshCurveTool,
    refs: &SurfacingInputRefs,
) -> Result<SurfacingOperation, DomainError> {
    let evaluated = eval.evaluate(doc)?;
    let snapshot = live_snapshot(doc, &evaluated, &refs.sketch_curve_refs);
    let curves = curves_on_meshes(tool, refs, (&snapshot, doc.first_rolled_back()));
    Ok(SurfacingOperation::ProjectedCurves {
        curves: curves.map_err(|cause| wire_err(KIND_MESH_CURVES, cause))?,
        on_surface: false,
        parents: Vec::new(),
    })
}

fn only_own_keys(source: SourceArgs<'_>, operation: &str) -> Result<(), DomainError> {
    let own: &[&str] = match operation {
        ALONG => &[OTHERS, DIRECTION, EYE],
        NORMAL | INTERSECT => &[OTHERS],
        _ => &[BORDERS],
    };
    source.only(&[&["operation", "meshes", "linked"], own].concat())
}

type Part<'a> = (&'a mut PartDocument, &'a mut PartEvaluationService);

fn sources(
    (doc, eval): Part<'_>,
    source: SourceArgs<'_>,
    operation: &str,
) -> Result<(MeshCurveTool, SurfacingInputRefs), DomainError> {
    let mut body_refs = bodies((doc, eval), source, "meshes")?;
    let tool = tool(source, operation, body_refs.len())?;
    let mut refs = SurfacingInputRefs::default();
    match operation {
        ALONG | NORMAL => refs = source_curves((doc, eval), source)?,
        INTERSECT => body_refs.extend(bodies((doc, eval), source, OTHERS)?),
        _ => {}
    }
    refs.body_refs = different(source, body_refs)?;
    Ok((tool, refs))
}

fn tool(
    source: SourceArgs<'_>,
    operation: &str,
    meshes: usize,
) -> Result<MeshCurveTool, DomainError> {
    Ok(match operation {
        ALONG => rays(source)?,
        NORMAL => MeshCurveTool::ProjectNormal,
        INTERSECT => MeshCurveTool::Intersect { meshes },
        _ => MeshCurveTool::Borders {
            numbers: listed_numbers(source, BORDERS)?,
        },
    })
}

fn rays(source: SourceArgs<'_>) -> Result<MeshCurveTool, DomainError> {
    let label = format!("{} or {EYE}", source.label(DIRECTION));
    match (source.vector(DIRECTION)?, source.vector(EYE)?) {
        (Some(direction), None) if vec3::norm(direction) > 0.0 => {
            Ok(MeshCurveTool::ProjectAlong { direction })
        }
        (None, Some(eye)) => Ok(MeshCurveTool::ProjectFrom { eye }),
        (direction, eye) => Err(wire_err(
            format!("{label}: {direction:?}, {eye:?}"),
            "a direction with a length of more than 0, or a point, and not both",
        )),
    }
}

fn source_curves(
    (doc, eval): Part<'_>,
    source: SourceArgs<'_>,
) -> Result<SurfacingInputRefs, DomainError> {
    let mut curves = CurveInputs::new(doc, eval, source.args, source.kind);
    curves.listed_curves(OTHERS)?;
    let refs = curves.references()?;
    match refs.sketch_curve_refs.is_empty() {
        true => Err(wire_err(
            source.label(OTHERS),
            "references to curves of the part",
        )),
        false => Ok(refs),
    }
}

fn bodies(
    (doc, eval): Part<'_>,
    source: SourceArgs<'_>,
    key: &str,
) -> Result<Vec<SurfacingGeometryRef>, DomainError> {
    let given = source.args.get(key).cloned().unwrap_or(Value::Null);
    let label = format!("{} {given}", source.label(key));
    let given = serde_json::from_value::<Vec<SurfacingEntityRef>>(given);
    let given = given.unwrap_or_default();
    if given.is_empty() {
        return Err(wire_err(label, "one or more meshes or surfaces"));
    }
    let found = given
        .iter()
        .map(|item| surface_reference(doc, eval, item, &label));
    found.collect()
}

/// Each triangle of a mesh is a face, thus two selections can be on one mesh.
fn different(
    source: SourceArgs<'_>,
    bodies: Vec<SurfacingGeometryRef>,
) -> Result<Vec<SurfacingGeometryRef>, DomainError> {
    let mut features: Vec<_> = bodies.iter().map(|it| it.bound_feature_id()).collect();
    features.sort_unstable();
    match features.windows(2).any(|pair| pair[0] == pair[1]) {
        true => Err(wire_err(
            format!("{} or {OTHERS}", source.label("meshes")),
            "different meshes",
        )),
        false => Ok(bodies),
    }
}
