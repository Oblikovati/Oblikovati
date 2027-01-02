// SPDX-License-Identifier: GPL-2.0-only
//! Read the `features.add` arguments of a Sweep.
use crate::{
    document::PartDocument,
    eval::PartEvaluationService,
    feature::{
        part::PartFeatureDefinition,
        sketch_prism::PrismBoolean,
        sketch_sweep::{SketchSweepDefinition, SketchSweepError, resolve_sweep_path_by_index},
    },
    features::{
        feature_args::{body_operation_target, contract_args, datum_angle, profile_args},
        wire_helpers::{json_bool, json_name, wire_err},
    },
};
use oblikovati_api::wire::featureargs::{self, Sweep};
use oblikovati_foundation::DomainError;
use serde_json::Value;

type Built = Result<SketchSweepDefinition, DomainError>;

/// Make a Sweep from its contract arguments and the optional `surface` output flag.
pub(crate) fn wire_add(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    v: &Value,
) -> Result<(String, PartFeatureDefinition), DomainError> {
    let args: Sweep = contract_args(v, featureargs::KIND_SWEEP)?;
    require_path_sweep(&args)?;
    let target = body_operation_target(doc, eval, v, "sweep")?;
    let def = build_sweep_definition(doc, v, &args, target)?;
    let base = if def.recipe().surface {
        "SweepSrf"
    } else {
        "Sweep"
    };
    Ok((
        json_name(v, base),
        PartFeatureDefinition::SketchSweep(Box::new(def)),
    ))
}

fn build_sweep_definition(
    doc: &PartDocument,
    v: &Value,
    args: &Sweep,
    target: Option<(PrismBoolean, Vec<u8>)>,
) -> Built {
    let profile = profile_args(doc, v, None)?;
    let snapshot = doc.to_eval_snapshot();
    let (path_sketch, path) =
        resolve_sweep_path_by_index(&snapshot, args.path_sketch_index, args.path_index)
            .map_err(refused)?;
    let def = SketchSweepDefinition::new(profile.sketch, profile.selection, path_sketch, path)
        .map_err(refused)?;
    let def = with_section_control(doc, def, v, args)?;
    with_output(def, v, target)?
        .with_thin_feature(profile.thin)
        .map_err(refused)
}

fn refused(cause: SketchSweepError) -> DomainError {
    wire_err("sweep", cause)
}

/// Refuse the guide, station, and tool-body forms; the sweep engine follows one path.
fn require_path_sweep(args: &Sweep) -> Result<(), DomainError> {
    if let Some(key) = first_unsupported_sweep_arg(args) {
        let exp =
            "a sweep along one sketch path; a guide, a station, or a tool body is not available";
        return Err(wire_err(format!("sweep {key}"), exp));
    }
    Ok(())
}

fn first_unsupported_sweep_arg(args: &Sweep) -> Option<&'static str> {
    let checks = [
        (
            "definitionType",
            !matches!(args.definition_type.as_str(), "" | "path"),
        ),
        ("alignVector", args.align_vector.is_some()),
        ("twistStations", args.twist_stations.is_some()),
        ("railSketchIndex", args.rail_sketch_index != 0),
        ("railIndex", args.rail_index != 0),
        ("scaling", !args.scaling.is_empty()),
        ("guideFaceKey", !args.guide_face_key.is_empty()),
        ("toolBodyIndex", args.tool_body_index.is_some()),
        ("pathPoints", args.path_points.is_some()),
        ("rail2", args.rail2.is_some()),
        ("boundaryContinuity", !args.boundary_continuity.is_empty()),
        ("parallel", args.parallel),
    ];
    checks.into_iter().find_map(|(k, used)| used.then_some(k))
}

fn with_section_control(
    doc: &PartDocument,
    mut def: SketchSweepDefinition,
    v: &Value,
    args: &Sweep,
) -> Built {
    let (taper, twist) = (datum_angle(doc, v, "taper")?, datum_angle(doc, v, "twist")?);
    if is_fixed(&args.orientation)? {
        if taper.is_some() || twist.is_some() {
            let msg = format!("sweep taper {:?} twist {:?}", args.taper, args.twist);
            return Err(wire_err(msg, "no taper and no twist for a fixed section"));
        }
        return Ok(def.with_fixed_orientation());
    }
    if let Some(t) = taper {
        def = def.with_taper(t).map_err(refused)?;
    }
    twist.map_or(Ok(def.clone()), |tw| def.with_twist(tw).map_err(refused))
}

fn is_fixed(orientation: &str) -> Result<bool, DomainError> {
    match orientation {
        "" | "normalToPath" => Ok(false),
        "parallelToOriginalProfile" => Ok(true),
        other => Err(wire_err(
            format!("sweep orientation {other:?}"),
            "normalToPath or parallelToOriginalProfile",
        )),
    }
}

fn with_output(
    def: SketchSweepDefinition,
    v: &Value,
    target: Option<(PrismBoolean, Vec<u8>)>,
) -> Built {
    match (json_bool(v, "surface").unwrap_or(false), target) {
        (true, Some((operation, _))) => Err(wire_err(
            format!("sweep operation {operation}"),
            "no operation for a surface output",
        )),
        (surface, None) => Ok(def.with_surface_output(surface)),
        (false, Some((operation, key))) => def.with_boolean_target(operation, key).map_err(refused),
    }
}
