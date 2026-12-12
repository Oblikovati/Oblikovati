// SPDX-License-Identifier: GPL-2.0-only
//! Wire handlers for F07 surface continuity alignment, rebuild, fairing, and 3D curve editing
//! deserializing canonical `oblikovati_api::wire::featureargs::{AlignSurface, RebuildSurface, FairSurface}`
//! (#4254, #4261).
//! All target surfaces and curves resolve via canonical `(FeatureId, ReferenceKey)` selectors,
//! record `reads()`, and supersede the consumed target body in place.

use crate::{
    document::PartDocument,
    eval::PartEvaluationService,
    feature::{
        part::PartFeatureDefinition,
        surfacing_feature::{
            CurveEditRecipe, SurfacingCurveKind, SurfacingGeometryRef, SurfacingInputRefs,
            SurfacingOperation,
        },
    },
    features::{
        wire_helpers::wire_err,
        wire_surfacing_refs::{
            ResolvedSurfaceInput, collect_refs, eval_length_expr, eval_scalar_expr,
            eval_scalar_expr_or, finalize_with_curve_recipe, opt_bool, opt_f64, opt_name,
            opt_serde, opt_usize, parse_continuity_str, resolve_canonical_target_surface,
            resolve_required_curve, resolve_surface_field, resolve_surface_input, single_body_refs,
        },
    },
    surfacing::{
        align_rebuild::{
            AlignModifyMode, AlignSurfaceOptions, fair_curve_with_tangent_lock, rebuild_curve,
        },
        curve_tools::{planarize_curve, reverse_curve},
        symmetry::SurfaceBoundaryEdge,
    },
};
use oblikovati_api::wire::featureargs::{
    AlignSurface, FairSurface, KIND_ALIGN_SURFACE, KIND_FAIR_SURFACE, KIND_REBUILD_SURFACE,
    RebuildSurface, SurfacingEntityRef,
};
use oblikovati_foundation::DomainError;
use serde_json::Value;

type ParsedSurfacing = (
    Option<String>,
    SurfacingOperation,
    SurfacingInputRefs,
    Option<CurveEditRecipe>,
);

/// Parse `features.add` for F07 continuity align, rebuild, fairing, and curve-edit kinds.
pub(crate) fn wire_add_surfacing_align(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    kind: &str,
    p: &Value,
) -> Result<(String, PartFeatureDefinition), DomainError> {
    let (requested, op, refs, recipe) = match kind {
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
    finalize_with_curve_recipe(doc, kind, requested, op, refs, recipe)
}

fn parse_align_surface(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    p: &Value,
) -> Result<ParsedSurfacing, DomainError> {
    let args: AlignSurface =
        serde_json::from_value(p.clone()).map_err(|e| wire_err(KIND_ALIGN_SURFACE, e))?;
    let master = resolve_align_side(doc, eval, p, &args, true)?;
    let slave = resolve_align_side(doc, eval, p, &args, false)?;
    let op = build_align_op(doc, p, &args, master.patch, slave.patch)?;
    let refs = SurfacingInputRefs {
        body_refs: collect_refs([master.geom_ref, slave.geom_ref]),
        ..Default::default()
    };
    Ok((opt_name(p), op, refs, None))
}

fn build_align_op(
    doc: &PartDocument,
    p: &Value,
    args: &AlignSurface,
    master_surface: crate::surfacing::primary_surfaces::NurbsSurfacePatch,
    slave_surface: crate::surfacing::primary_surfaces::NurbsSurfacePatch,
) -> Result<SurfacingOperation, DomainError> {
    Ok(SurfacingOperation::AlignSurface {
        master_surface,
        master_edge: parse_boundary_edge(
            &args.master_edge_key,
            p,
            "masterEdge",
            SurfaceBoundaryEdge::UMax,
        ),
        slave_surface,
        slave_edge: parse_boundary_edge(
            &args.slave_edge_key,
            p,
            "slaveEdge",
            SurfaceBoundaryEdge::UMin,
        ),
        continuity: parse_continuity_str(&args.continuity, "alignSurface.continuity")?,
        gap: opt_f64(p, "gap"),
        options: parse_align_options(doc, args, p)?,
    })
}

fn resolve_align_side(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    p: &Value,
    args: &AlignSurface,
    is_master: bool,
) -> Result<ResolvedSurfaceInput, DomainError> {
    let (fid, key, label) = align_side_id_and_key(args, is_master);
    if fid != 0 || !key.is_empty() {
        let sel = SurfacingEntityRef {
            feature_id: fid,
            reference_key: key.to_owned(),
            ..Default::default()
        };
        return resolve_surface_input(doc, eval, &sel, label);
    }
    let (refs, id_key, keys) = align_fallback_keys(is_master);
    resolve_surface_field(doc, eval, p, refs, id_key, keys, label)
}

fn align_side_id_and_key(args: &AlignSurface, is_master: bool) -> (u64, &str, &'static str) {
    if is_master {
        (
            args.master_feature_id,
            args.master_face_key.trim(),
            "alignSurface.master",
        )
    } else {
        (
            args.slave_feature_id,
            args.slave_face_key.trim(),
            "alignSurface.slave",
        )
    }
}

fn align_fallback_keys(
    is_master: bool,
) -> (
    &'static [&'static str],
    &'static str,
    &'static [&'static str],
) {
    if is_master {
        (
            &["masterRef", "masterSurface"],
            "masterFeatureId",
            &["masterFaceKey", "masterBodyKey"],
        )
    } else {
        (
            &["slaveRef", "slaveSurface"],
            "slaveFeatureId",
            &["slaveFaceKey", "slaveBodyKey"],
        )
    }
}

fn parse_boundary_edge(
    canonical_key: &str,
    p: &Value,
    fallback_key: &str,
    default: SurfaceBoundaryEdge,
) -> SurfaceBoundaryEdge {
    match canonical_key.trim() {
        "uMin" | "umin" => SurfaceBoundaryEdge::UMin,
        "uMax" | "umax" => SurfaceBoundaryEdge::UMax,
        "vMin" | "vmin" => SurfaceBoundaryEdge::VMin,
        "vMax" | "vmax" => SurfaceBoundaryEdge::VMax,
        _ => opt_serde(p, fallback_key).unwrap_or(default),
    }
}

fn parse_align_options(
    doc: &PartDocument,
    args: &AlignSurface,
    p: &Value,
) -> Result<Option<AlignSurfaceOptions>, DomainError> {
    let has_canonical = !args.modify_mode.trim().is_empty()
        || !args.tangent_scale.trim().is_empty()
        || !args.curvature_scale.trim().is_empty();
    if !has_canonical {
        return Ok(opt_serde(p, "options"));
    }
    let modify = parse_modify_mode(&args.modify_mode)?;
    let tangent_scale =
        eval_scalar_expr_or(doc, &args.tangent_scale, 1.0, "alignSurface.tangentScale")?;
    let curvature_scale = eval_scalar_expr_or(
        doc,
        &args.curvature_scale,
        1.0,
        "alignSurface.curvatureScale",
    )?;
    Ok(Some(AlignSurfaceOptions {
        modify,
        tangent_scale,
        curvature_scale,
    }))
}

fn parse_modify_mode(raw: &str) -> Result<AlignModifyMode, DomainError> {
    match raw.trim().to_ascii_lowercase().as_str() {
        "" | "edge" => Ok(AlignModifyMode::Edge),
        "project" | "interior" => Ok(AlignModifyMode::Project),
        other => Err(wire_err(
            "alignSurface.modifyMode",
            format!("edge|project|interior, got {other:?}"),
        )),
    }
}

fn parse_rebuild_surface(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    p: &Value,
) -> Result<ParsedSurfacing, DomainError> {
    let args: RebuildSurface =
        serde_json::from_value(p.clone()).map_err(|e| wire_err(KIND_REBUILD_SURFACE, e))?;
    let (u_spans, v_spans) = validate_rebuild_spans(args.spans_u, args.spans_v)?;
    let (u_degree, v_degree) = (
        parse_rebuild_degree(args.degree_u, "rebuildSurface.degreeU")?,
        parse_rebuild_degree(args.degree_v, "rebuildSurface.degreeV")?,
    );
    let max_deviation = parse_opt_length(doc, &args.max_deviation, "rebuildSurface.maxDeviation")?;
    let base = resolve_canonical_target_surface(
        doc,
        eval,
        p,
        args.target_feature_id,
        &args.target_face_key,
        "",
        KIND_REBUILD_SURFACE,
    )?;
    let op = SurfacingOperation::RebuildSurface {
        base_surface: base.patch,
        u_degree,
        v_degree,
        u_spans,
        v_spans,
        non_rational: args.non_rational,
        max_deviation,
    };
    Ok((opt_name(p), op, single_body_refs(base.geom_ref), None))
}

fn validate_rebuild_spans(spans_u: i64, spans_v: i64) -> Result<(usize, usize), DomainError> {
    if spans_u < 1 || spans_v < 1 {
        return Err(wire_err(
            "rebuildSurface.spans",
            format!("spansU >= 1 and spansV >= 1, got ({spans_u}, {spans_v})"),
        ));
    }
    Ok((spans_u as usize, spans_v as usize))
}

fn parse_rebuild_degree(raw: i64, label: &str) -> Result<usize, DomainError> {
    if raw < 0 {
        return Err(wire_err(label, format!("non-negative degree, got {raw}")));
    }
    Ok(if raw == 0 { 3 } else { raw as usize })
}

fn parse_opt_length(
    doc: &PartDocument,
    raw: &str,
    label: &str,
) -> Result<Option<f64>, DomainError> {
    if raw.trim().is_empty() {
        return Ok(None);
    }
    eval_length_expr(doc, raw, label).map(Some)
}

fn parse_fair_surface(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    p: &Value,
) -> Result<ParsedSurfacing, DomainError> {
    let args: FairSurface =
        serde_json::from_value(p.clone()).map_err(|e| wire_err(KIND_FAIR_SURFACE, e))?;
    let base = resolve_canonical_target_surface(
        doc,
        eval,
        p,
        args.target_feature_id,
        &args.target_face_key,
        "",
        KIND_FAIR_SURFACE,
    )?;
    let op = build_fair_op(doc, p, &args, base.patch)?;
    Ok((opt_name(p), op, single_body_refs(base.geom_ref), None))
}

fn build_fair_op(
    doc: &PartDocument,
    p: &Value,
    args: &FairSurface,
    base_surface: crate::surfacing::primary_surfaces::NurbsSurfacePatch,
) -> Result<SurfacingOperation, DomainError> {
    Ok(SurfacingOperation::FairSurface {
        base_surface,
        smoothing_factor: parse_fair_smoothing(doc, args, p)?,
        iterations: parse_fair_iterations(args.iterations)?,
        lock_boundary: if p.get("lockBoundary").is_some() {
            args.lock_boundary
        } else {
            true
        },
        smooth_u: args.smooth_u.as_deref().copied().unwrap_or(true),
        smooth_v: args.smooth_v.as_deref().copied().unwrap_or(true),
        edge_influence: eval_scalar_expr_or(
            doc,
            &args.edge_influence,
            1.0,
            "fairSurface.edgeInfluence",
        )?,
    })
}

fn parse_fair_smoothing(
    doc: &PartDocument,
    args: &FairSurface,
    p: &Value,
) -> Result<f64, DomainError> {
    let factor = if !args.smoothing_factor.trim().is_empty() {
        eval_scalar_expr(doc, &args.smoothing_factor, "fairSurface.smoothingFactor")?
    } else if p.get("strength").filter(|v| !v.is_null()).is_some() {
        args.strength
    } else {
        0.5
    };
    if !factor.is_finite() || factor <= 0.0 || factor > 1.0 {
        return Err(wire_err(
            "fairSurface.smoothingFactor",
            format!("finite value in (0.0, 1.0], got {factor}"),
        ));
    }
    Ok(factor)
}

fn parse_fair_iterations(raw: i64) -> Result<usize, DomainError> {
    if raw < 0 {
        return Err(wire_err(
            "fairSurface.iterations",
            format!("non-negative integer, got {raw}"),
        ));
    }
    Ok(if raw == 0 { 10 } else { raw as usize })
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
    Ok((opt_name(p), op, single_curve_refs(resolved.geom_ref), None))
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
    let recipe = CurveEditRecipe::Rebuild { degree, spans };
    Ok((
        opt_name(p),
        op,
        single_curve_refs(resolved.geom_ref),
        Some(recipe),
    ))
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
    let recipe = CurveEditRecipe::Fair {
        smoothing_factor: factor,
        iterations,
        lock_end_tangents: lock,
    };
    Ok((
        opt_name(p),
        op,
        single_curve_refs(resolved.geom_ref),
        Some(recipe),
    ))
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
    let recipe = CurveEditRecipe::Planarize {
        plane_origin: origin,
        plane_normal: normal,
    };
    Ok((
        opt_name(p),
        op,
        single_curve_refs(resolved.geom_ref),
        Some(recipe),
    ))
}

fn single_curve_refs(geom_ref: Option<SurfacingGeometryRef>) -> SurfacingInputRefs {
    SurfacingInputRefs {
        sketch_curve_refs: collect_refs([geom_ref]),
        ..Default::default()
    }
}
