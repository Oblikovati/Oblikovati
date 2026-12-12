// SPDX-License-Identifier: GPL-2.0-only
//! Wire handlers for F07 surface continuity alignment, rebuild, fairing, and 3D curve editing (#4254, #4261).
//! All target surfaces and curves resolve via canonical `(FeatureId, ReferenceKey)` selectors,
//! record `reads()`, and supersede the consumed target body in place.

use crate::{
    document::PartDocument,
    eval::PartEvaluationService,
    feature::{
        part::PartFeatureDefinition,
        surfacing_feature::{
            SurfacingCurveKind, SurfacingGeometryRef, SurfacingInputRefs, SurfacingOperation,
        },
    },
    features::{
        wire_helpers::wire_err,
        wire_surfacing_refs::{
            collect_refs, finalize_with_refs, opt_bool, opt_f64, opt_name, opt_serde, opt_usize,
            resolve_required_curve, resolve_surface_field,
        },
    },
    surfacing::{
        ContinuityOrder,
        align_rebuild::{AlignSurfaceOptions, fair_curve_with_tangent_lock, rebuild_curve},
        curve_tools::{planarize_curve, reverse_curve},
        symmetry::SurfaceBoundaryEdge,
    },
};
use oblikovati_api::wire::featureargs::{
    KIND_ALIGN_SURFACE, KIND_FAIR_SURFACE, KIND_REBUILD_SURFACE,
};
use oblikovati_foundation::DomainError;
use serde_json::Value;

type ParsedSurfacing = (Option<String>, SurfacingOperation, SurfacingInputRefs);

/// Parse `features.add` for F07 continuity align, rebuild, fairing, and curve-edit kinds.
pub(crate) fn wire_add_surfacing_align(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    kind: &str,
    p: &Value,
) -> Result<(String, PartFeatureDefinition), DomainError> {
    let (requested, op, refs) = match kind {
        KIND_ALIGN_SURFACE => parse_align_surface(doc, eval, p)?,
        KIND_REBUILD_SURFACE => parse_rebuild_surface(doc, eval, p)?,
        KIND_FAIR_SURFACE => parse_fair_surface(doc, eval, p)?,
        "reverseCurve" => parse_reverse_curve(doc, eval, p)?,
        "rebuildCurve" => parse_rebuild_curve(doc, eval, p)?,
        "fairCurve" => parse_fair_curve(doc, eval, p)?,
        "planarizeCurve" => parse_planarize_curve(doc, eval, p)?,
        other => {
            return Err(wire_err(
                "surfacing align/rebuild kind",
                format!(
                    "alignSurface|rebuildSurface|fairSurface|reverseCurve|rebuildCurve|fairCurve|planarizeCurve, got {other:?}"
                ),
            ));
        }
    };
    finalize_with_refs(doc, kind, requested, op, refs)
}

fn parse_align_surface(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    p: &Value,
) -> Result<ParsedSurfacing, DomainError> {
    let master = resolve_surface_field(
        doc,
        eval,
        p,
        &["masterRef", "masterSurface"],
        "masterFeatureId",
        &["masterFaceKey", "masterBodyKey"],
        "alignSurface.master",
    )?;
    let slave = resolve_surface_field(
        doc,
        eval,
        p,
        &["slaveRef", "slaveSurface"],
        "slaveFeatureId",
        &["slaveFaceKey", "slaveBodyKey"],
        "alignSurface.slave",
    )?;
    let op = SurfacingOperation::AlignSurface {
        master_surface: master.patch,
        master_edge: opt_serde(p, "masterEdge").unwrap_or(SurfaceBoundaryEdge::UMax),
        slave_surface: slave.patch,
        slave_edge: opt_serde(p, "slaveEdge").unwrap_or(SurfaceBoundaryEdge::UMin),
        continuity: parse_continuity(p.get("continuity"))?,
        gap: opt_f64(p, "gap"),
        options: opt_serde::<AlignSurfaceOptions>(p, "options"),
    };
    let refs = SurfacingInputRefs {
        body_refs: collect_refs([master.geom_ref, slave.geom_ref]),
        ..Default::default()
    };
    Ok((opt_name(p), op, refs))
}

fn parse_rebuild_surface(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    p: &Value,
) -> Result<ParsedSurfacing, DomainError> {
    let (u_spans, v_spans) = parse_rebuild_spans(p)?;
    let base = resolve_surface_field(
        doc,
        eval,
        p,
        &["baseRef", "targetRef", "baseSurface"],
        "targetFeatureId",
        &["targetFaceKey", "targetBodyKey", "referenceKey", "bodyKey"],
        KIND_REBUILD_SURFACE,
    )?;
    let op = SurfacingOperation::RebuildSurface {
        base_surface: base.patch,
        u_degree: opt_usize(p, "uDegree")
            .or_else(|| opt_usize(p, "degreeU"))
            .unwrap_or(3),
        v_degree: opt_usize(p, "vDegree")
            .or_else(|| opt_usize(p, "degreeV"))
            .unwrap_or(3),
        u_spans,
        v_spans,
        non_rational: opt_bool(p, "nonRational").unwrap_or(false),
        max_deviation: opt_f64(p, "maxDeviation"),
    };
    let refs = SurfacingInputRefs {
        body_refs: collect_refs([base.geom_ref]),
        ..Default::default()
    };
    Ok((opt_name(p), op, refs))
}

fn parse_rebuild_spans(p: &Value) -> Result<(usize, usize), DomainError> {
    let u_spans = opt_usize(p, "uSpans")
        .or_else(|| opt_usize(p, "spansU"))
        .unwrap_or(0);
    let v_spans = opt_usize(p, "vSpans")
        .or_else(|| opt_usize(p, "spansV"))
        .unwrap_or(0);
    if u_spans == 0 || v_spans == 0 {
        return Err(wire_err(
            "rebuildSurface.spans",
            "uSpans >= 1 and vSpans >= 1",
        ));
    }
    Ok((u_spans, v_spans))
}

fn parse_fair_surface(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    p: &Value,
) -> Result<ParsedSurfacing, DomainError> {
    let smoothing_factor = parse_smoothing_factor(p)?;
    let base = resolve_surface_field(
        doc,
        eval,
        p,
        &["baseRef", "targetRef", "baseSurface"],
        "targetFeatureId",
        &["targetFaceKey", "targetBodyKey", "referenceKey", "bodyKey"],
        KIND_FAIR_SURFACE,
    )?;
    let op = SurfacingOperation::FairSurface {
        base_surface: base.patch,
        smoothing_factor,
        iterations: opt_usize(p, "iterations").unwrap_or(10),
        lock_boundary: opt_bool(p, "lockBoundary").unwrap_or(true),
        smooth_u: opt_bool(p, "smoothU").unwrap_or(true),
        smooth_v: opt_bool(p, "smoothV").unwrap_or(true),
        edge_influence: opt_f64(p, "edgeInfluence").unwrap_or(1.0),
    };
    let refs = SurfacingInputRefs {
        body_refs: collect_refs([base.geom_ref]),
        ..Default::default()
    };
    Ok((opt_name(p), op, refs))
}

fn parse_smoothing_factor(p: &Value) -> Result<f64, DomainError> {
    let factor = opt_f64(p, "smoothingFactor")
        .or_else(|| opt_f64(p, "strength"))
        .unwrap_or(0.5);
    if !factor.is_finite() || factor <= 0.0 || factor > 1.0 {
        return Err(wire_err(
            "fairSurface.smoothingFactor",
            "finite value in (0.0, 1.0]",
        ));
    }
    Ok(factor)
}

fn parse_reverse_curve(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    p: &Value,
) -> Result<ParsedSurfacing, DomainError> {
    let resolved = resolve_required_curve(doc, eval, p, &["curveRef", "curve"], "reverseCurve")?;
    let op = SurfacingOperation::Curve3D {
        kind: SurfacingCurveKind::ReverseCurve,
        curve: reverse_curve(&resolved.curve),
    };
    Ok((opt_name(p), op, single_curve_refs(resolved.geom_ref)))
}

fn parse_rebuild_curve(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    p: &Value,
) -> Result<ParsedSurfacing, DomainError> {
    let resolved = resolve_required_curve(doc, eval, p, &["curveRef", "curve"], "rebuildCurve")?;
    let degree = opt_usize(p, "degree")
        .ok_or_else(|| wire_err("rebuildCurve.degree", "positive integer degree"))?;
    let spans = opt_usize(p, "spans")
        .ok_or_else(|| wire_err("rebuildCurve.spans", "positive integer spans"))?;
    let rebuilt =
        rebuild_curve(&resolved.curve, degree, spans).map_err(|e| wire_err("rebuildCurve", e))?;
    let op = SurfacingOperation::Curve3D {
        kind: SurfacingCurveKind::RebuildCurve,
        curve: rebuilt.curve,
    };
    Ok((opt_name(p), op, single_curve_refs(resolved.geom_ref)))
}

fn parse_fair_curve(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    p: &Value,
) -> Result<ParsedSurfacing, DomainError> {
    let resolved = resolve_required_curve(doc, eval, p, &["curveRef", "curve"], "fairCurve")?;
    let factor = opt_f64(p, "smoothingFactor").unwrap_or(0.5);
    let iterations = opt_usize(p, "iterations").unwrap_or(10);
    let lock = opt_bool(p, "lockEndTangents").unwrap_or(false);
    let faired = fair_curve_with_tangent_lock(&resolved.curve, factor, iterations, lock)
        .map_err(|e| wire_err("fairCurve", e))?;
    let op = SurfacingOperation::Curve3D {
        kind: SurfacingCurveKind::FairCurve,
        curve: faired,
    };
    Ok((opt_name(p), op, single_curve_refs(resolved.geom_ref)))
}

fn parse_planarize_curve(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    p: &Value,
) -> Result<ParsedSurfacing, DomainError> {
    let resolved = resolve_required_curve(doc, eval, p, &["curveRef", "curve"], "planarizeCurve")?;
    let origin = opt_serde(p, "planeOrigin");
    let normal = opt_serde(p, "planeNormal");
    let flat = planarize_curve(&resolved.curve, origin, normal)
        .map_err(|e| wire_err("planarizeCurve", e))?;
    let op = SurfacingOperation::Curve3D {
        kind: SurfacingCurveKind::PlanarizeCurve,
        curve: flat,
    };
    Ok((opt_name(p), op, single_curve_refs(resolved.geom_ref)))
}

fn single_curve_refs(geom_ref: Option<SurfacingGeometryRef>) -> SurfacingInputRefs {
    SurfacingInputRefs {
        sketch_curve_refs: collect_refs([geom_ref]),
        ..Default::default()
    }
}

fn parse_continuity(val: Option<&Value>) -> Result<ContinuityOrder, DomainError> {
    let Some(v) = val.filter(|v| !v.is_null()) else {
        return Ok(ContinuityOrder::G1Tangent);
    };
    if let Ok(parsed) = serde_json::from_value::<ContinuityOrder>(v.clone()) {
        return Ok(parsed);
    }
    match v.as_str().map(str::trim).unwrap_or("") {
        "g0" | "G0" => Ok(ContinuityOrder::G0Position),
        "g1" | "G1" => Ok(ContinuityOrder::G1Tangent),
        "g2" | "G2" => Ok(ContinuityOrder::G2Curvature),
        "g3" | "G3" => Ok(ContinuityOrder::G3CurvatureRate),
        other => Err(wire_err(
            "alignSurface.continuity",
            format!("g0|g1|g2|g3, got {other:?}"),
        )),
    }
}
