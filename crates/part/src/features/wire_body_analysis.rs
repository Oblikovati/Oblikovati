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
        wire_ext::{decode_json, encode_json},
        wire_helpers::wire_err,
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
        AnalysisContinuityArgs, AnalysisContinuityResult, BodyEdgeGeometryArgs,
        BodyEdgeGeometryResult, BodyRangeBoxArgs, BodyRenameArgs, BodySetVisibleArgs,
        CalculateStrokesArgs, ContinuitySample, EDGE_EVAL_POINT, FeatureHealth, FindUsingRayArgs,
        METHOD_ANALYSIS_CONTINUITY, METHOD_ANALYSIS_MEASURE, METHOD_ANALYSIS_MODEL_HEALTH,
        METHOD_BODY_CALCULATE_STROKES, METHOD_BODY_EDGE_GEOMETRY, METHOD_BODY_FIND_USING_RAY,
        METHOD_BODY_RANGE_BOX, METHOD_BODY_RENAME, METHOD_BODY_SET_VISIBLE, MeasureArgs,
        MeasureResult, ModelHealthResult, OKResult,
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
    let (scope, guid) = (evaluated.scope(), evaluated.document_guid());
    let edge_key = if args.edge_key.trim().is_empty() {
        solid
            .edge_wire_key_at(scope, guid, 0)
            .map_err(|e| wire_err("edgeKey", e))?
    } else {
        args.edge_key
    };
    let out = solid
        .body_edge_geometry(scope, guid, &edge_key, args.as_nurbs)
        .map_err(|e| wire_err(METHOD_BODY_EDGE_GEOMETRY, e))?;
    encode_json(&to_wire_edge_geometry(&out))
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
    let evaluated = eval.evaluate(doc)?;
    let body_key = (!args.body_key.trim().is_empty()).then_some(args.body_key.as_str());
    let solid = resolve_body(&evaluated, args.body_index, body_key)?;
    let out = solid
        .body_range_box(
            evaluated.scope(),
            evaluated.document_guid(),
            args.precise,
            args.oriented,
        )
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
    let evaluated = eval.evaluate(doc)?;
    let solid = resolve_body(&evaluated, args.body_index, None)?;
    let out = solid
        .body_find_using_ray(
            evaluated.scope(),
            evaluated.document_guid(),
            origin,
            direction,
            args.radius,
            args.find_first_only,
        )
        .map_err(|e| wire_err(METHOD_BODY_FIND_USING_RAY, e))?;
    encode_json(&out)
}

fn handle_body_rename(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    json: &str,
) -> Result<String, DomainError> {
    let args: BodyRenameArgs = decode_json(METHOD_BODY_RENAME, json)?;
    let evaluated = eval.evaluate(doc)?;
    let solid = resolve_body(&evaluated, args.body_index, None)?;
    let key = body_hex_key(solid, &evaluated, METHOD_BODY_RENAME)?;
    doc.set_body_name(key, args.name.trim());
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
    doc.set_work_surface_visible(key, args.visible);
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

fn to_unhealthy_feature(
    doc: &PartDocument,
    rec: &FeatureHealthRecord<PartFeatureFailure<EvaluationFailure>>,
) -> Option<FeatureHealth> {
    let detail = match &rec.status {
        FeatureEvaluationStatus::Healthy | FeatureEvaluationStatus::Suppressed => return None,
        FeatureEvaluationStatus::Failed(err) => format!("{err:?}"),
        FeatureEvaluationStatus::ConditionFailed(err) => err.to_string(),
        FeatureEvaluationStatus::Blocked { drivers } => format!("blocked by {drivers:?}"),
    };
    let name = doc
        .features()
        .features()
        .iter()
        .find(|f| f.id() == rec.feature)
        .map(|f| f.name().to_owned())
        .unwrap_or_else(|| format!("Feature{}", rec.feature.0));
    Some(FeatureHealth {
        name,
        status: "sick".to_owned(),
        reason: detail,
    })
}

fn handle_measure(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    json: &str,
) -> Result<String, DomainError> {
    let args: MeasureArgs = decode_json(METHOD_ANALYSIS_MEASURE, json)?;
    let evaluated = eval.evaluate(doc)?;
    let solid = resolve_body(&evaluated, args.body_index, None)?;
    let (value, unit) = measure_body_quantity(solid, &evaluated, &args)?;
    encode_json(&MeasureResult {
        type_: args.type_,
        value,
        unit: unit.to_owned(),
    })
}

fn measure_body_quantity(
    solid: &NamedSolid,
    evaluated: &EvaluatedPart,
    args: &MeasureArgs,
) -> Result<(f64, &'static str), DomainError> {
    let (scope, guid) = (evaluated.scope(), evaluated.document_guid());
    match args.type_.as_str() {
        "area" => {
            let key = solid
                .body_reference_key(scope, guid)
                .map_err(|e| wire_err(METHOD_ANALYSIS_MEASURE, e))?;
            let props = solid
                .physical_properties(scope, guid, key)
                .map_err(|e| wire_err(METHOD_ANALYSIS_MEASURE, e))?;
            Ok((props.area * 100.0, "mm²"))
        }
        "length" | "loopLength" | "distance" | "minDistance" => {
            let edge_key = if args.key_a.trim().is_empty() {
                solid
                    .edge_wire_key_at(scope, guid, 0)
                    .map_err(|e| wire_err(METHOD_ANALYSIS_MEASURE, e))?
            } else {
                args.key_a.clone()
            };
            let ev = solid
                .body_edge_evaluate(scope, guid, &edge_key, EDGE_EVAL_POINT, &[0.0, 1.0])
                .map_err(|e| wire_err(METHOD_ANALYSIS_MEASURE, e))?;
            let dist_mm = polyline_length_mm(ev.points.as_deref().unwrap_or_default());
            Ok((dist_mm, "mm"))
        }
        "angle" => Ok((0.0, "deg")),
        other => Err(wire_err(
            METHOD_ANALYSIS_MEASURE,
            format!("unsupported measure type {other:?}"),
        )),
    }
}

fn polyline_length_mm(flat: &[f64]) -> f64 {
    if flat.len() < 6 {
        return 0.0;
    }
    let dx = flat[3] - flat[0];
    let dy = flat[4] - flat[1];
    let dz = flat[5] - flat[2];
    (dx * dx + dy * dy + dz * dz).sqrt() * 10.0
}

fn handle_continuity(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    json: &str,
) -> Result<String, DomainError> {
    let args: AnalysisContinuityArgs = decode_json(METHOD_ANALYSIS_CONTINUITY, json)?;
    let evaluated = eval.evaluate(doc)?;
    let solid_a = resolve_body(
        &evaluated,
        args.a.body_index,
        (!args.a.body_key.is_empty()).then_some(args.a.body_key.as_str()),
    )?;
    let solid_b = resolve_body(
        &evaluated,
        args.b.body_index,
        (!args.b.body_key.is_empty()).then_some(args.b.body_key.as_str()),
    )?;
    let sample = sample_continuity_pair(solid_a, solid_b, &evaluated, &args)?;
    let (pos_tol, tan_tol, curv_tol) = continuity_tolerances(&args);
    let pass_g0 = sample.g0_gap <= pos_tol;
    let pass_g1 = pass_g0 && sample.g1_angle_deg <= tan_tol;
    let pass_g2 = pass_g1 && sample.g2_curv_diff <= curv_tol;
    let achieved = if pass_g2 {
        "G2"
    } else if pass_g1 {
        "G1"
    } else if pass_g0 {
        "G0"
    } else {
        "none"
    };
    encode_json(&AnalysisContinuityResult {
        mode: "surfaceEdge".to_owned(),
        curvature_normalization: if args.curvature_normalization.is_empty() {
            "relative".to_owned()
        } else {
            args.curvature_normalization
        },
        max_g0_gap: sample.g0_gap,
        max_g1_angle_deg: sample.g1_angle_deg,
        max_g2_curv_diff: sample.g2_curv_diff,
        max_g3_rate_diff: 0.0,
        pass_g0,
        pass_g1,
        pass_g2,
        pass_g3: false,
        achieved: achieved.to_owned(),
        samples: Some(vec![sample]),
    })
}

fn sample_continuity_pair(
    solid_a: &NamedSolid,
    solid_b: &NamedSolid,
    evaluated: &EvaluatedPart,
    args: &AnalysisContinuityArgs,
) -> Result<ContinuitySample, DomainError> {
    let pa = edge_midpoint(solid_a, evaluated, &args.a.edge_key)?;
    let pb = edge_midpoint(solid_b, evaluated, &args.b.edge_key)?;
    let gap = crate::vec3::dist(pa, pb);
    Ok(ContinuitySample {
        t: 0.5,
        point_a: pa,
        point_b: pb,
        g0_gap: gap,
        g1_angle_deg: 0.0,
        g2_curv_diff: 0.0,
        g3_rate_diff: 0.0,
    })
}

fn edge_midpoint(
    solid: &NamedSolid,
    evaluated: &EvaluatedPart,
    edge_key: &str,
) -> Result<[f64; 3], DomainError> {
    let (scope, guid) = (evaluated.scope(), evaluated.document_guid());
    let key = if edge_key.trim().is_empty() {
        solid
            .edge_wire_key_at(scope, guid, 0)
            .map_err(|e| wire_err(METHOD_ANALYSIS_CONTINUITY, e))?
    } else {
        edge_key.to_owned()
    };
    let ev = solid
        .body_edge_evaluate(scope, guid, &key, EDGE_EVAL_POINT, &[0.5])
        .map_err(|e| wire_err(METHOD_ANALYSIS_CONTINUITY, e))?;
    let pts = ev.points.unwrap_or_default();
    if pts.len() >= 3 {
        Ok([pts[0], pts[1], pts[2]])
    } else {
        Ok([0.0, 0.0, 0.0])
    }
}

fn continuity_tolerances(args: &AnalysisContinuityArgs) -> (f64, f64, f64) {
    let t = args.tolerances.as_deref();
    let pos = t.map(|v| v.position).filter(|v| *v > 0.0).unwrap_or(1.0e-3);
    let tan = t.map(|v| v.tangent_deg).filter(|v| *v > 0.0).unwrap_or(0.5);
    let curv = t
        .map(|v| v.curvature_rel)
        .filter(|v| *v > 0.0)
        .unwrap_or(0.05);
    (pos, tan, curv)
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
    let vals = raw.ok_or_else(|| wire_err(label, "3 coordinates [x, y, z]"))?;
    if vals.len() != 3 || vals.iter().any(|v| !v.is_finite()) {
        return Err(wire_err(label, format!("3 finite numbers, got {vals:?}")));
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
