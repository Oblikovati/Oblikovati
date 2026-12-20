// SPDX-License-Identifier: GPL-2.0-only
//! Wire handlers for extended `body.*` (`edgeGeometry`, `calculateStrokes`, `rangeBox`,
//! `findUsingRay`, `rename`, `setVisible`) and `analysis.*` (`modelHealth`, `measure`,
//! `continuity`) served by `PartFeatureSlice` and `WorkspaceHost` (#4304).

use crate::{
    document::PartDocument,
    eval::{EvaluatedPart, PartEvaluationService},
    feature::{
        FeatureEvaluationStatus, FeatureHealthRecord,
        non_parametric_base::{BrepCurveModel, BsplineCurveModel},
        part::PartFeatureFailure,
    },
    features::{
        wire::build_feature_info,
        wire_continuity::handle_continuity,
        wire_ext::{decode_json, encode_json},
        wire_helpers::wire_err,
        wire_measure::handle_measure,
        wire_surfacing_inspect::resolve_body,
    },
    kernel::{
        EvaluationFailure, NamedSolid,
        body_queries::{BodyEdgeGeometryOutput, hex_key},
    },
};
use oblikovati_api::{
    types::{BSplineCurveDef, BrepCurveDef, Point},
    wire::{
        BodyEdgeGeometryArgs, BodyEdgeGeometryResult, BodyRangeBoxArgs, BodyRenameArgs,
        BodySetVisibleArgs, CalculateStrokesArgs, FeatureHealth, FeatureInfo, FindUsingRayArgs,
        METHOD_ANALYSIS_CONTINUITY, METHOD_ANALYSIS_MEASURE, METHOD_ANALYSIS_MODEL_HEALTH,
        METHOD_BODY_CALCULATE_STROKES, METHOD_BODY_EDGE_GEOMETRY, METHOD_BODY_FIND_USING_RAY,
        METHOD_BODY_RANGE_BOX, METHOD_BODY_RENAME, METHOD_BODY_SET_VISIBLE, METHOD_MODEL_TREE,
        ModelHealthResult, ModelTreeResult, OKResult,
    },
};
use oblikovati_foundation::DomainError;

/// Dispatch extended `body.*` and `analysis.*` wire methods on a live [`PartDocument`].
pub(super) fn try_dispatch_body_analysis(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    method: &str,
    json: &str,
) -> Option<Result<String, DomainError>> {
    Some(match method {
        METHOD_BODY_EDGE_GEOMETRY => handle_edge_geometry(doc, eval, json),
        METHOD_BODY_CALCULATE_STROKES => handle_calculate_strokes(doc, eval, json),
        METHOD_BODY_RANGE_BOX => handle_range_box(doc, eval, json),
        METHOD_BODY_FIND_USING_RAY => handle_find_using_ray(doc, eval, json),
        METHOD_BODY_RENAME => handle_body_rename(doc, eval, json),
        METHOD_BODY_SET_VISIBLE => handle_body_set_visible(doc, eval, json),
        METHOD_ANALYSIS_MODEL_HEALTH => handle_model_health(doc, eval),
        METHOD_ANALYSIS_MEASURE => handle_measure(doc, eval, json),
        METHOD_ANALYSIS_CONTINUITY => handle_continuity(doc, eval, json),
        METHOD_MODEL_TREE => handle_model_tree(doc, eval),
        _ => return None,
    })
}

fn handle_edge_geometry(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    json: &str,
) -> Result<String, DomainError> {
    let args: BodyEdgeGeometryArgs = decode_json(METHOD_BODY_EDGE_GEOMETRY, json)?;
    let evaluated = eval.evaluate(doc)?;
    let body_key = (!args.body_key.trim().is_empty()).then_some(args.body_key.as_str());
    let solid = resolve_body(&evaluated, args.body_index, body_key)?;
    let edge_key = require_non_empty_key(
        METHOD_BODY_EDGE_GEOMETRY,
        &args.edge_key,
        "edgeKey",
        "a non-empty edge reference key",
    )?;
    let out = solid
        .body_edge_geometry(
            evaluated.scope(),
            evaluated.document_guid(),
            edge_key,
            args.as_nurbs,
        )
        .map_err(|e| wire_err(METHOD_BODY_EDGE_GEOMETRY, e))?;
    encode_json(&to_wire_edge_geometry(&out))
}

pub(super) fn require_non_empty_key<'a>(
    method: &str,
    raw: &'a str,
    field: &str,
    expected: &str,
) -> Result<&'a str, DomainError> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return Err(wire_err(
            method,
            format!("{field} {raw:?}: expected {expected}"),
        ));
    }
    Ok(trimmed)
}

fn handle_calculate_strokes(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    json: &str,
) -> Result<String, DomainError> {
    let args: CalculateStrokesArgs = decode_json(METHOD_BODY_CALCULATE_STROKES, json)?;
    let evaluated = eval.evaluate(doc)?;
    let solid = resolve_body(&evaluated, args.body_index, None)?;
    let tol = if args.tolerance.is_finite() && args.tolerance > 0.0 {
        args.tolerance
    } else {
        0.01
    };
    let out = solid
        .body_calculate_strokes(evaluated.scope(), evaluated.document_guid(), tol)
        .map_err(|e| wire_err(METHOD_BODY_CALCULATE_STROKES, e))?;
    encode_json(&out)
}

fn handle_range_box(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    json: &str,
) -> Result<String, DomainError> {
    let args: BodyRangeBoxArgs = decode_json(METHOD_BODY_RANGE_BOX, json)?;
    let ev = eval.evaluate(doc)?;
    let body_key = (!args.body_key.trim().is_empty()).then_some(args.body_key.as_str());
    let solid = resolve_body(&ev, args.body_index, body_key)?;
    let out = solid
        .body_range_box(ev.scope(), ev.document_guid(), args.precise, args.oriented)
        .map_err(|e| wire_err(METHOD_BODY_RANGE_BOX, e))?;
    encode_json(&out)
}

fn handle_find_using_ray(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    json: &str,
) -> Result<String, DomainError> {
    let args: FindUsingRayArgs = decode_json(METHOD_BODY_FIND_USING_RAY, json)?;
    let origin = require_xyz(args.origin.as_deref(), "origin")?;
    let direction = require_xyz(args.direction.as_deref(), "direction")?;
    let ev = eval.evaluate(doc)?;
    let solid = resolve_body(&ev, args.body_index, None)?;
    encode_json(&eval_ray_hits(solid, &ev, origin, direction, &args)?)
}

fn eval_ray_hits(
    solid: &NamedSolid,
    ev: &EvaluatedPart,
    origin: [f64; 3],
    dir: [f64; 3],
    a: &FindUsingRayArgs,
) -> Result<oblikovati_api::wire::FindUsingRayResult, DomainError> {
    solid
        .body_find_using_ray(
            ev.scope(),
            ev.document_guid(),
            origin,
            dir,
            a.radius,
            a.find_first_only,
        )
        .map_err(|e| wire_err(METHOD_BODY_FIND_USING_RAY, e))
}

fn handle_body_rename(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    json: &str,
) -> Result<String, DomainError> {
    let args: BodyRenameArgs = decode_json(METHOD_BODY_RENAME, json)?;
    let trimmed = args.name.trim();
    if trimmed.is_empty() {
        return Err(wire_err(
            METHOD_BODY_RENAME,
            format!("name {:?}: expected a non-empty body name", args.name),
        ));
    }
    let evaluated = eval.evaluate(doc)?;
    let solid = resolve_body(&evaluated, args.body_index, None)?;
    let key = body_hex_key(solid, &evaluated, METHOD_BODY_RENAME)?;
    doc.set_body_name(key, trimmed);
    encode_json(&OKResult { ok: true })
}

fn handle_body_set_visible(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    json: &str,
) -> Result<String, DomainError> {
    let args: BodySetVisibleArgs = decode_json(METHOD_BODY_SET_VISIBLE, json)?;
    let evaluated = eval.evaluate(doc)?;
    let solid = resolve_body(&evaluated, args.body_index, None)?;
    let key = body_hex_key(solid, &evaluated, METHOD_BODY_SET_VISIBLE)?;
    doc.set_body_visible(key, args.visible);
    encode_json(&OKResult { ok: true })
}

fn handle_model_health(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
) -> Result<String, DomainError> {
    let evaluated = eval.evaluate(doc)?;
    let mut unhealthy = Vec::new();
    for rec in evaluated.health() {
        if let Some(item) = to_unhealthy_feature(doc, rec) {
            unhealthy.push(item);
        }
    }
    let overall = if unhealthy.is_empty() { "ok" } else { "sick" };
    encode_json(&ModelHealthResult {
        overall: overall.to_owned(),
        sick_count: unhealthy.len() as i64,
        unhealthy: (!unhealthy.is_empty()).then_some(unhealthy),
    })
}

fn handle_model_tree(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
) -> Result<String, DomainError> {
    use oblikovati_foundation::Document as _;
    let evaluated = eval.evaluate(doc)?;
    let parameters = collect_parameter_names(doc);
    let features = collect_tree_features(doc, &evaluated)?;
    let bodies = evaluated.evaluation().ordered_body_slots().count() as i64;
    encode_json(&ModelTreeResult {
        document: doc.base().metadata().display_name.clone(),
        parameters: Some(parameters),
        sketches: doc.sketches().sketches().len() as i64,
        features: Some(features),
        bodies,
    })
}

fn collect_parameter_names(doc: &PartDocument) -> Vec<String> {
    let sheet = doc.parameters();
    sheet
        .ids()
        .iter()
        .filter_map(|id| sheet.get(*id))
        .map(|st| st.name.clone())
        .collect()
}

fn collect_tree_features(
    doc: &PartDocument,
    evaluated: &EvaluatedPart,
) -> Result<Vec<FeatureInfo>, DomainError> {
    doc.features()
        .features()
        .iter()
        .map(|f| build_feature_info(doc, evaluated, f.id(), f.name(), f.definition()))
        .collect()
}

fn to_unhealthy_feature(
    doc: &PartDocument,
    rec: &FeatureHealthRecord<PartFeatureFailure<EvaluationFailure>>,
) -> Option<FeatureHealth> {
    let reason = health_failure_reason(&rec.status)?;
    let name = feature_display_name(doc, rec.feature);
    Some(FeatureHealth {
        name,
        status: "sick".to_owned(),
        reason,
    })
}

fn health_failure_reason(
    status: &FeatureEvaluationStatus<PartFeatureFailure<EvaluationFailure>>,
) -> Option<String> {
    match status {
        FeatureEvaluationStatus::Healthy | FeatureEvaluationStatus::Suppressed => None,
        FeatureEvaluationStatus::Failed(err) => Some(format!("{err:?}")),
        FeatureEvaluationStatus::ConditionFailed(err) => Some(err.to_string()),
        FeatureEvaluationStatus::Blocked { drivers } => Some(format!("blocked by {drivers:?}")),
    }
}

fn feature_display_name(doc: &PartDocument, id: crate::feature::FeatureId) -> String {
    doc.features()
        .features()
        .iter()
        .find(|f| f.id() == id)
        .map(|f| f.name().to_owned())
        .unwrap_or_else(|| format!("Feature{}", id.0))
}

fn body_hex_key(
    solid: &NamedSolid,
    evaluated: &EvaluatedPart,
    method: &str,
) -> Result<String, DomainError> {
    let raw = solid
        .body_reference_key(evaluated.scope(), evaluated.document_guid())
        .map_err(|e| wire_err(method, e))?;
    Ok(hex_key(raw))
}

fn require_xyz(raw: Option<&[f64]>, label: &str) -> Result<[f64; 3], DomainError> {
    let vals = raw.ok_or_else(|| {
        wire_err(
            label,
            format!("got {raw:?}: expected 3 finite coordinates [x, y, z]"),
        )
    })?;
    if vals.len() != 3 || vals.iter().any(|v| !v.is_finite()) {
        return Err(wire_err(
            label,
            format!("got {vals:?}: expected 3 finite coordinates [x, y, z]"),
        ));
    }
    Ok([vals[0], vals[1], vals[2]])
}

fn to_wire_edge_geometry(src: &BodyEdgeGeometryOutput) -> BodyEdgeGeometryResult {
    BodyEdgeGeometryResult {
        curve: curve_to_wire(&src.curve),
        param_range: src.param_range,
        reversed: src.reversed,
        form: src.form.clone().unwrap_or_default(),
    }
}

fn curve_to_wire(src: &BrepCurveModel) -> BrepCurveDef {
    BrepCurveDef {
        kind: src.kind.clone(),
        points: src.points.clone(),
        center: src.center.clone(),
        normal: src.normal.clone(),
        ref_dir: src.ref_dir.clone(),
        radius: src.radius,
        start_angle: src.start_angle,
        sweep_angle: src.sweep_angle,
        b_spline: src
            .bspline
            .as_ref()
            .map(|b| Box::new(bspline_curve_to_wire(b))),
    }
}

fn bspline_curve_to_wire(src: &BsplineCurveModel) -> BSplineCurveDef {
    let poles = src
        .poles
        .iter()
        .map(|p| Point {
            x: p.x,
            y: p.y,
            z: p.z,
        })
        .collect();
    BSplineCurveDef {
        degree: i64::from(src.degree),
        poles: Some(poles),
        weights: src.weights.clone(),
        knots: Some(src.knots.clone()),
        periodic: src.periodic,
    }
}
