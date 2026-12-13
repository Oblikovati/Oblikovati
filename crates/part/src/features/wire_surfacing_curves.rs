// SPDX-License-Identifier: GPL-2.0-only
//! Wire handlers for canonical F03 3D NURBS curves (`cvCurve`, `editPointCurve`, `blendCurve`)
//! deserializing `oblikovati_api::wire::featureargs::{CvCurve, EditPointCurve, BlendCurve}`
//! (#4250, #4261).

use crate::{
    document::PartDocument,
    eval::PartEvaluationService,
    feature::{
        part::PartFeatureDefinition,
        surfacing_feature::{
            CurveEditRecipe, SurfacingCurveKind, SurfacingInputRefs, SurfacingOperation,
        },
    },
    features::{
        wire_helpers::wire_err,
        wire_surfacing_curves_snap::{
            ResolvedCurveSnap, parse_parametrization, parse_unit_param, resolve_snap_pair,
            snap_derivative_rank,
        },
        wire_surfacing_refs::{
            collect_refs, eval_scalar_expr_or, finalize_with_curve_recipe, is_empty_ref,
            parse_canonical_points, parse_continuity_str, resolve_curve_input,
        },
    },
    surfacing::{
        NurbsCurve3D,
        blend_curve::{BlendBetweenCurvesOptions, CurveEnd, build_blend_between_curves},
    },
};
use oblikovati_api::wire::featureargs::{
    BlendCurve, CvCurve, EditPointCurve, KIND_BLEND_CURVE, KIND_CV_CURVE, KIND_EDIT_POINT_CURVE,
    SurfacingEntityRef,
};
use oblikovati_foundation::DomainError;
use serde_json::Value;

/// Parse `features.add` for canonical `cvCurve`.
pub(crate) fn wire_add_cv_curve(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    p: &Value,
) -> Result<(String, PartFeatureDefinition), DomainError> {
    let args: CvCurve =
        serde_json::from_value(p.clone()).map_err(|e| wire_err(KIND_CV_CURVE, e))?;
    let (curve, refs) = build_cv_nurbs(doc, eval, args)?;
    let op = SurfacingOperation::Curve3D {
        kind: SurfacingCurveKind::CvCurve,
        curve,
    };
    finalize_with_curve_recipe(doc, KIND_CV_CURVE, None, op, refs, None)
}

fn build_cv_nurbs(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    args: CvCurve,
) -> Result<(NurbsCurve3D, SurfacingInputRefs), DomainError> {
    let mut pts = parse_canonical_points(args.points, "cvCurve.points")?;
    if pts.len() < 2 {
        return Err(wire_err(KIND_CV_CURVE, "at least 2 points"));
    }
    let spacing = parse_parametrization(&args.parametrization, "cvCurve.parametrization")?;
    let (start_snap, end_snap) = resolve_snap_pair(
        doc,
        eval,
        args.start_snap.as_deref(),
        args.end_snap.as_deref(),
        &pts,
        "cvCurve",
    )?;
    pin_cv_endpoints(&mut pts, start_snap.as_ref(), end_snap.as_ref());
    let base = build_cv_base_curve(
        args.degree,
        pts,
        args.weights.filter(|w| !w.is_empty()),
        args.knots.filter(|k| !k.is_empty()),
        spacing,
        args.progressive_degree,
    )?;
    let curve = base
        .with_endpoint_snaps(
            start_snap.as_ref().map(|s| &s.constraint),
            end_snap.as_ref().map(|s| &s.constraint),
        )
        .map_err(|e| wire_err(KIND_CV_CURVE, e))?;
    Ok((curve, snap_pair_refs(start_snap, end_snap)))
}

fn pin_cv_endpoints(
    pts: &mut [[f64; 3]],
    start: Option<&ResolvedCurveSnap>,
    end: Option<&ResolvedCurveSnap>,
) {
    if let Some(s) = start {
        pts[0] = s.constraint.state.point;
    }
    if let Some(e) = end {
        let last = pts.len() - 1;
        pts[last] = e.constraint.state.point;
    }
}

fn build_cv_base_curve(
    raw_degree: i64,
    pts: Vec<[f64; 3]>,
    weights: Option<Vec<f64>>,
    knots: Option<Vec<f64>>,
    spacing: crate::surfacing::KnotSpacing,
    progressive_degree: bool,
) -> Result<NurbsCurve3D, DomainError> {
    let deg = resolve_curve_degree(raw_degree, pts.len(), "cvCurve.degree")?;
    let built = match knots {
        Some(k) => {
            let eff_deg = if progressive_degree {
                deg.min(pts.len() - 1).max(1)
            } else {
                deg
            };
            NurbsCurve3D::from_explicit(eff_deg, pts, weights, k)
        }
        None => NurbsCurve3D::from_cvs_with_options(deg, pts, weights, spacing, progressive_degree),
    };
    built.map_err(|e| wire_err(KIND_CV_CURVE, e))
}

/// Parse `features.add` for canonical `editPointCurve`.
pub(crate) fn wire_add_edit_point_curve(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    p: &Value,
) -> Result<(String, PartFeatureDefinition), DomainError> {
    let args: EditPointCurve =
        serde_json::from_value(p.clone()).map_err(|e| wire_err(KIND_EDIT_POINT_CURVE, e))?;
    let (curve, refs) = build_edit_point_nurbs(doc, eval, args)?;
    let op = SurfacingOperation::Curve3D {
        kind: SurfacingCurveKind::EditPointCurve,
        curve,
    };
    finalize_with_curve_recipe(doc, KIND_EDIT_POINT_CURVE, None, op, refs, None)
}

fn build_edit_point_nurbs(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    args: EditPointCurve,
) -> Result<(NurbsCurve3D, SurfacingInputRefs), DomainError> {
    let pts = parse_canonical_points(args.points, "editPointCurve.points")?;
    if pts.len() < 2 {
        return Err(wire_err(KIND_EDIT_POINT_CURVE, "at least 2 points"));
    }
    let spacing = parse_parametrization(&args.parametrization, "editPointCurve.parametrization")?;
    let (start_snap, end_snap) = resolve_snap_pair(
        doc,
        eval,
        args.start_snap.as_deref(),
        args.end_snap.as_deref(),
        &pts,
        "editPointCurve",
    )?;
    let extra = snap_derivative_rank(start_snap.as_ref()) + snap_derivative_rank(end_snap.as_ref());
    let deg = resolve_curve_degree(args.degree, pts.len() + extra, "editPointCurve.degree")?;
    let weights = args.weights.filter(|w| !w.is_empty());
    let knots = args.knots.filter(|k| !k.is_empty());
    let curve = NurbsCurve3D::interpolate_edit_points_with_snaps(
        deg,
        &pts,
        spacing,
        args.progressive_degree,
        weights.as_deref(),
        knots.as_deref(),
        start_snap.as_ref().map(|s| &s.constraint),
        end_snap.as_ref().map(|s| &s.constraint),
    )
    .map_err(|e| wire_err(KIND_EDIT_POINT_CURVE, e))?;
    Ok((curve, snap_pair_refs(start_snap, end_snap)))
}

fn snap_pair_refs(
    start: Option<ResolvedCurveSnap>,
    end: Option<ResolvedCurveSnap>,
) -> SurfacingInputRefs {
    curve_pair_refs(start.and_then(|s| s.geom_ref), end.and_then(|e| e.geom_ref))
}

fn resolve_curve_degree(raw: i64, point_count: usize, label: &str) -> Result<usize, DomainError> {
    if raw < 0 {
        return Err(wire_err(label, format!("non-negative degree, got {raw}")));
    }
    if raw == 0 {
        return Ok(3.min(point_count - 1));
    }
    usize::try_from(raw).map_err(|_| wire_err(label, format!("valid degree, got {raw}")))
}

/// Parse `features.add` for canonical `blendCurve`.
pub(crate) fn wire_add_blend_curve(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    p: &Value,
) -> Result<(String, PartFeatureDefinition), DomainError> {
    let args: BlendCurve =
        serde_json::from_value(p.clone()).map_err(|e| wire_err(KIND_BLEND_CURVE, e))?;
    let a = resolve_blend_curve_ref(doc, eval, &args.curve_a, "blendCurve.curveA")?;
    let b = resolve_blend_curve_ref(doc, eval, &args.curve_b, "blendCurve.curveB")?;
    let opts = parse_blend_options(doc, &args)?;
    let op = build_blend_curve_op(&a.curve, &b.curve, &opts)?;
    let refs = curve_pair_refs(a.geom_ref, b.geom_ref);
    let recipe = Some(CurveEditRecipe::Blend { options: opts });
    finalize_with_curve_recipe(doc, KIND_BLEND_CURVE, None, op, refs, recipe)
}

fn build_blend_curve_op(
    a: &NurbsCurve3D,
    b: &NurbsCurve3D,
    opts: &BlendBetweenCurvesOptions,
) -> Result<SurfacingOperation, DomainError> {
    let built =
        build_blend_between_curves(a, b, opts).map_err(|e| wire_err(KIND_BLEND_CURVE, e))?;
    Ok(SurfacingOperation::Curve3D {
        kind: SurfacingCurveKind::BlendCurve,
        curve: built.curve,
    })
}

fn curve_pair_refs(
    a: Option<crate::feature::surfacing_feature::SurfacingGeometryRef>,
    b: Option<crate::feature::surfacing_feature::SurfacingGeometryRef>,
) -> SurfacingInputRefs {
    SurfacingInputRefs {
        sketch_curve_refs: collect_refs([a, b]),
        ..Default::default()
    }
}

fn resolve_blend_curve_ref(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    selector: &SurfacingEntityRef,
    label: &str,
) -> Result<crate::features::wire_surfacing_refs::ResolvedCurveInput, DomainError> {
    if is_empty_ref(selector) {
        return Err(wire_err(
            label,
            "non-empty SurfacingEntityRef (featureId, referenceKey, or sketchIndex)",
        ));
    }
    resolve_curve_input(doc, eval, selector, label)
}

fn parse_blend_options(
    doc: &PartDocument,
    args: &BlendCurve,
) -> Result<BlendBetweenCurvesOptions, DomainError> {
    let (ca, cb) = parse_blend_continuities(args)?;
    let (sa, sb) = parse_blend_scales(doc, args)?;
    let (end_a, param_a) = parse_blend_end(
        &args.at_a,
        args.ta.as_deref(),
        "blendCurve.atA",
        "blendCurve.tA",
    )?;
    let (end_b, param_b) = parse_blend_end(
        &args.at_b,
        args.tb.as_deref(),
        "blendCurve.atB",
        "blendCurve.tB",
    )?;
    Ok(BlendBetweenCurvesOptions {
        continuity: None,
        scale: None,
        start_continuity: Some(ca),
        end_continuity: Some(cb),
        start_scale: Some(sa),
        end_scale: Some(sb),
        flip_start: args.flip_a,
        flip_end: args.flip_b,
        end_a,
        end_b,
        param_a,
        param_b,
    })
}

fn parse_blend_continuities(
    args: &BlendCurve,
) -> Result<
    (
        crate::surfacing::ContinuityOrder,
        crate::surfacing::ContinuityOrder,
    ),
    DomainError,
> {
    let ca = parse_continuity_str(&args.continuity_a, "blendCurve.continuityA")?;
    let cb = parse_continuity_str(&args.continuity_b, "blendCurve.continuityB")?;
    Ok((ca, cb))
}

fn parse_blend_scales(doc: &PartDocument, args: &BlendCurve) -> Result<(f64, f64), DomainError> {
    let sa = eval_scalar_expr_or(doc, &args.scale_a, 1.0, "blendCurve.scaleA")?;
    let sb = eval_scalar_expr_or(doc, &args.scale_b, 1.0, "blendCurve.scaleB")?;
    Ok((sa, sb))
}

fn parse_blend_end(
    raw: &str,
    t_opt: Option<&f64>,
    at_label: &str,
    t_label: &str,
) -> Result<(Option<CurveEnd>, Option<f64>), DomainError> {
    match raw.trim().to_ascii_lowercase().as_str() {
        "" => Ok((None, None)),
        "start" => Ok((Some(CurveEnd::Start), None)),
        "end" => Ok((Some(CurveEnd::End), None)),
        "param" => Ok((None, Some(parse_unit_param(t_opt, t_label)?))),
        other => Err(wire_err(
            at_label,
            format!("start|end|param, got {other:?}"),
        )),
    }
}
