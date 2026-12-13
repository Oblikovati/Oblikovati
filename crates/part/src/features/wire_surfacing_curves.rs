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
        wire_surfacing_refs::{
            collect_refs, eval_scalar_expr_or, finalize_with_curve_recipe, is_empty_ref,
            parse_canonical_points, parse_continuity_str, resolve_curve_input,
        },
    },
    surfacing::{
        KnotSpacing, NurbsCurve3D,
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
    _eval: &mut PartEvaluationService,
    p: &Value,
) -> Result<(String, PartFeatureDefinition), DomainError> {
    let args: CvCurve =
        serde_json::from_value(p.clone()).map_err(|e| wire_err(KIND_CV_CURVE, e))?;
    let op = SurfacingOperation::Curve3D {
        kind: SurfacingCurveKind::CvCurve,
        curve: build_cv_nurbs(args)?,
    };
    finalize_with_curve_recipe(doc, KIND_CV_CURVE, None, op, Default::default(), None)
}

fn build_cv_nurbs(args: CvCurve) -> Result<NurbsCurve3D, DomainError> {
    let pts = parse_canonical_points(args.points, "cvCurve.points")?;
    if pts.len() < 2 {
        return Err(wire_err(KIND_CV_CURVE, "at least 2 points"));
    }
    let deg = resolve_curve_degree(args.degree, pts.len(), "cvCurve.degree")?;
    match args.knots.filter(|k| !k.is_empty()) {
        Some(k) => NurbsCurve3D::from_explicit(deg, pts, args.weights, k)
            .map_err(|e| wire_err(KIND_CV_CURVE, e)),
        None => {
            NurbsCurve3D::from_cvs(deg, pts, args.weights).map_err(|e| wire_err(KIND_CV_CURVE, e))
        }
    }
}

/// Parse `features.add` for canonical `editPointCurve`.
pub(crate) fn wire_add_edit_point_curve(
    doc: &mut PartDocument,
    _eval: &mut PartEvaluationService,
    p: &Value,
) -> Result<(String, PartFeatureDefinition), DomainError> {
    let args: EditPointCurve =
        serde_json::from_value(p.clone()).map_err(|e| wire_err(KIND_EDIT_POINT_CURVE, e))?;
    let op = SurfacingOperation::Curve3D {
        kind: SurfacingCurveKind::EditPointCurve,
        curve: build_edit_point_nurbs(args)?,
    };
    finalize_with_curve_recipe(
        doc,
        KIND_EDIT_POINT_CURVE,
        None,
        op,
        Default::default(),
        None,
    )
}

fn build_edit_point_nurbs(args: EditPointCurve) -> Result<NurbsCurve3D, DomainError> {
    let pts = parse_canonical_points(args.points, "editPointCurve.points")?;
    if pts.len() < 2 {
        return Err(wire_err(KIND_EDIT_POINT_CURVE, "at least 2 points"));
    }
    let deg = resolve_curve_degree(args.degree, pts.len(), "editPointCurve.degree")?;
    let spacing = parse_parametrization(&args.parametrization)?;
    let curve = NurbsCurve3D::interpolate_edit_points_with_options(
        deg,
        &pts,
        spacing,
        args.progressive_degree,
    )
    .map_err(|e| wire_err(KIND_EDIT_POINT_CURVE, e))?;
    apply_edit_point_overrides(curve, args.weights, args.knots)
}

fn parse_parametrization(raw: &str) -> Result<KnotSpacing, DomainError> {
    match raw.trim().to_ascii_lowercase().as_str() {
        "" | "chord" => Ok(KnotSpacing::Chord),
        "uniform" => Ok(KnotSpacing::Uniform),
        "centripetal" => Ok(KnotSpacing::Centripetal),
        other => Err(wire_err(
            "editPointCurve.parametrization",
            format!("uniform, chord, or centripetal, got {other:?}"),
        )),
    }
}

fn apply_edit_point_overrides(
    curve: NurbsCurve3D,
    weights: Option<Vec<f64>>,
    knots: Option<Vec<f64>>,
) -> Result<NurbsCurve3D, DomainError> {
    let weights = weights.filter(|w| !w.is_empty());
    let knots = knots.filter(|k| !k.is_empty());
    if weights.is_none() && knots.is_none() {
        return Ok(curve);
    }
    let final_knots = knots.unwrap_or(curve.knots);
    NurbsCurve3D::from_explicit(curve.degree, curve.control_points, weights, final_knots)
        .map_err(|e| wire_err(KIND_EDIT_POINT_CURVE, e))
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
    Ok(BlendBetweenCurvesOptions {
        continuity: None,
        scale: None,
        start_continuity: Some(ca),
        end_continuity: Some(cb),
        start_scale: Some(sa),
        end_scale: Some(sb),
        flip_start: args.flip_a,
        flip_end: args.flip_b,
        end_a: parse_blend_end(&args.at_a, "blendCurve.atA")?,
        end_b: parse_blend_end(&args.at_b, "blendCurve.atB")?,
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

fn parse_blend_end(raw: &str, label: &str) -> Result<Option<CurveEnd>, DomainError> {
    match raw.trim().to_ascii_lowercase().as_str() {
        "" => Ok(None),
        "start" => Ok(Some(CurveEnd::Start)),
        "end" => Ok(Some(CurveEnd::End)),
        other => Err(wire_err(label, format!("start|end, got {other:?}"))),
    }
}
