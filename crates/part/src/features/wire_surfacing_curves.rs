// SPDX-License-Identifier: GPL-2.0-only
//! Wire handlers for canonical F03 3D NURBS curves (`cvCurve`, `editPointCurve`, `blendCurve`)
//! deserializing `oblikovati_api::wire::featureargs::{CvCurve, EditPointCurve, BlendCurve}`
//! (#4250, #4261).

#[path = "wire_surfacing_curves_limits.rs"]
pub(super) mod limits;

use self::limits::{require_curved_parent, require_degree_for_ends};
use crate::{
    document::PartDocument,
    eval::PartEvaluationService,
    feature::{
        part::PartFeatureDefinition,
        surfacing_feature::{
            CurveEditRecipe, CurveSnapRecipe, SurfacingCurveKind, SurfacingInputRefs,
            SurfacingOperation,
        },
    },
    features::{
        wire_helpers::wire_err,
        wire_surfacing_curves_snap::{
            ResolvedCurveSnap, collect_snap_refs_and_recipes, parse_parametrization,
            parse_unit_param, resolve_snap_pair, snap_derivative_rank,
        },
        wire_surfacing_refs::{
            ResolvedCurveInput, collect_refs, eval_scalar_expr_or, finalize_with_curve_recipe,
            is_empty_ref, parse_canonical_points, parse_continuity_str, resolve_curve_input,
        },
    },
    surfacing::{
        CurveSnapConstraint, EditPointInterpRequest, KnotSpacing, NurbsCurve3D,
        blend_curve::{BlendBetweenCurvesOptions, CurveEnd, build_blend_between_curves},
        curves_options::{build_cv_base_curve_opts, pin_endpoint_points},
    },
};
use oblikovati_api::wire::featureargs::{
    BlendCurve, CvCurve, EditPointCurve, KIND_BLEND_CURVE, KIND_CV_CURVE, KIND_EDIT_POINT_CURVE,
    SurfacingEntityRef,
};
use oblikovati_foundation::DomainError;
use serde_json::Value;

type BuiltCurvePayload = (NurbsCurve3D, SurfacingInputRefs, Option<CurveEditRecipe>);

struct CurveSnapRecipeMeta {
    is_edit_point: bool,
    base_points: Vec<[f64; 3]>,
    degree: usize,
    weights: Option<Vec<f64>>,
    knots: Option<Vec<f64>>,
    spacing: KnotSpacing,
    progressive_degree: bool,
}

impl CurveSnapRecipeMeta {
    fn as_request<'a>(
        &'a self,
        start_snap: Option<&'a CurveSnapConstraint>,
        end_snap: Option<&'a CurveSnapConstraint>,
    ) -> EditPointInterpRequest<'a> {
        EditPointInterpRequest {
            degree: self.degree,
            points: &self.base_points,
            knot_spacing: self.spacing,
            progressive_degree: self.progressive_degree,
            weights: self.weights.as_deref(),
            knots: self.knots.as_deref(),
            start_snap,
            end_snap,
        }
    }

    fn into_snapped_recipe(
        self,
        start_snap: Option<CurveSnapRecipe>,
        end_snap: Option<CurveSnapRecipe>,
    ) -> CurveEditRecipe {
        CurveEditRecipe::Snapped {
            is_edit_point: self.is_edit_point,
            base_points: self.base_points,
            degree: self.degree,
            weights: self.weights,
            knots: self.knots,
            spacing: self.spacing,
            progressive_degree: self.progressive_degree,
            start_snap,
            end_snap,
        }
    }
}

/// Parse `features.add` for canonical `cvCurve`.
pub(crate) fn wire_add_cv_curve(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    p: &Value,
) -> Result<(String, PartFeatureDefinition), DomainError> {
    let args: CvCurve =
        serde_json::from_value(p.clone()).map_err(|e| wire_err(KIND_CV_CURVE, e))?;
    let (curve, refs, recipe) = build_cv_nurbs(doc, eval, args)?;
    let op = SurfacingOperation::Curve3D {
        kind: SurfacingCurveKind::CvCurve,
        curve,
    };
    finalize_with_curve_recipe(doc, KIND_CV_CURVE, op, refs, recipe)
}

fn build_cv_nurbs(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    mut args: CvCurve,
) -> Result<BuiltCurvePayload, DomainError> {
    let pts = parse_min_curve_points(args.points.take(), "cvCurve.points", KIND_CV_CURVE)?;
    let spacing = parse_parametrization(&args.parametrization, "cvCurve.parametrization")?;
    let (s, e) = (args.start_snap.as_deref(), args.end_snap.as_deref());
    let snaps = resolve_snap_pair(doc, eval, s, e, &pts, "cvCurve")?;
    let deg = resolve_curve_degree(args.degree, pts.len(), "cvCurve.degree")?;
    let meta = build_cv_meta(pts, deg, spacing, args);
    let curve = build_snapped_cv(&meta, snaps.0.as_ref(), snaps.1.as_ref())?;
    let (refs, recipe) = pack_snapped_recipe(meta, snaps.0, snaps.1);
    Ok((curve, refs, recipe))
}

fn build_cv_meta(
    base_points: Vec<[f64; 3]>,
    degree: usize,
    spacing: KnotSpacing,
    args: CvCurve,
) -> CurveSnapRecipeMeta {
    CurveSnapRecipeMeta {
        is_edit_point: false,
        base_points,
        degree,
        weights: args.weights.filter(|w| !w.is_empty()),
        knots: args.knots.filter(|k| !k.is_empty()),
        spacing,
        progressive_degree: args.progressive_degree,
    }
}

fn build_snapped_cv(
    meta: &CurveSnapRecipeMeta,
    start: Option<&ResolvedCurveSnap>,
    end: Option<&ResolvedCurveSnap>,
) -> Result<NurbsCurve3D, DomainError> {
    let req = meta.as_request(start.map(|s| &s.constraint), end.map(|e| &e.constraint));
    let mut pts = meta.base_points.clone();
    pin_endpoint_points(&mut pts, req.start_snap, req.end_snap);
    let base = build_cv_base_curve_opts(pts, &req).map_err(|e| wire_err(KIND_CV_CURVE, e))?;
    base.with_endpoint_snaps(req.start_snap, req.end_snap)
        .map_err(|e| wire_err(KIND_CV_CURVE, e))
}

/// Parse `features.add` for canonical `editPointCurve`.
pub(crate) fn wire_add_edit_point_curve(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    p: &Value,
) -> Result<(String, PartFeatureDefinition), DomainError> {
    let args: EditPointCurve =
        serde_json::from_value(p.clone()).map_err(|e| wire_err(KIND_EDIT_POINT_CURVE, e))?;
    let (curve, refs, recipe) = build_edit_point_nurbs(doc, eval, args)?;
    let op = SurfacingOperation::Curve3D {
        kind: SurfacingCurveKind::EditPointCurve,
        curve,
    };
    finalize_with_curve_recipe(doc, KIND_EDIT_POINT_CURVE, op, refs, recipe)
}

fn build_edit_point_nurbs(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    mut args: EditPointCurve,
) -> Result<BuiltCurvePayload, DomainError> {
    let pts = parse_min_curve_points(
        args.points.take(),
        "editPointCurve.points",
        KIND_EDIT_POINT_CURVE,
    )?;
    let spacing = parse_parametrization(&args.parametrization, "editPointCurve.parametrization")?;
    let (s, e) = (args.start_snap.as_deref(), args.end_snap.as_deref());
    let snaps = resolve_snap_pair(doc, eval, s, e, &pts, "editPointCurve")?;
    let deg = resolve_ep_degree(args.degree, pts.len(), &snaps)?;
    let meta = build_ep_meta(pts, deg, spacing, args);
    let curve = build_snapped_ep(&meta, snaps.0.as_ref(), snaps.1.as_ref())?;
    let (refs, recipe) = pack_snapped_recipe(meta, snaps.0, snaps.1);
    Ok((curve, refs, recipe))
}

fn resolve_ep_degree(
    raw_deg: i64,
    n_pts: usize,
    snaps: &(Option<ResolvedCurveSnap>, Option<ResolvedCurveSnap>),
) -> Result<usize, DomainError> {
    let extra = snap_derivative_rank(snaps.0.as_ref()) + snap_derivative_rank(snaps.1.as_ref());
    let ends = [snaps.0.as_ref(), snaps.1.as_ref()];
    require_degree_for_ends(raw_deg, ends, "editPointCurve.degree")?;
    resolve_curve_degree(raw_deg, n_pts + extra, "editPointCurve.degree")
}

fn build_ep_meta(
    base_points: Vec<[f64; 3]>,
    degree: usize,
    spacing: KnotSpacing,
    args: EditPointCurve,
) -> CurveSnapRecipeMeta {
    CurveSnapRecipeMeta {
        is_edit_point: true,
        base_points,
        degree,
        weights: args.weights.filter(|w| !w.is_empty()),
        knots: args.knots.filter(|k| !k.is_empty()),
        spacing,
        progressive_degree: args.progressive_degree,
    }
}

fn build_snapped_ep(
    meta: &CurveSnapRecipeMeta,
    start: Option<&ResolvedCurveSnap>,
    end: Option<&ResolvedCurveSnap>,
) -> Result<NurbsCurve3D, DomainError> {
    let req = meta.as_request(start.map(|s| &s.constraint), end.map(|e| &e.constraint));
    NurbsCurve3D::interpolate_edit_points_with_snaps(&req)
        .map_err(|e| wire_err(KIND_EDIT_POINT_CURVE, e))
}

/// The recipe keeps the points; the curve of an edit-point feature does not have them.
fn pack_snapped_recipe(
    meta: CurveSnapRecipeMeta,
    start: Option<ResolvedCurveSnap>,
    end: Option<ResolvedCurveSnap>,
) -> (SurfacingInputRefs, Option<CurveEditRecipe>) {
    let (refs, start_snap, end_snap) = collect_snap_refs_and_recipes(start, end);
    (refs, Some(meta.into_snapped_recipe(start_snap, end_snap)))
}

fn parse_min_curve_points(
    raw: Option<Vec<Option<Vec<f64>>>>,
    label: &str,
    kind: &str,
) -> Result<Vec<[f64; 3]>, DomainError> {
    let pts = parse_canonical_points(raw, label)?;
    if pts.len() < 2 {
        return Err(wire_err(kind, "at least 2 points"));
    }
    Ok(pts)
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
    require_curved_parents(doc, [&a, &b], &opts)?;
    let op = build_blend_curve_op(&a.curve, &b.curve, &opts)?;
    let refs = curve_pair_refs(a.geom_ref, b.geom_ref);
    let recipe = Some(CurveEditRecipe::Blend { options: opts });
    finalize_with_curve_recipe(doc, KIND_BLEND_CURVE, op, refs, recipe)
}

fn require_curved_parents(
    doc: &PartDocument,
    [a, b]: [&ResolvedCurveInput; 2],
    options: &BlendBetweenCurvesOptions,
) -> Result<(), DomainError> {
    let start = options.effective_start_continuity();
    let end = options.effective_end_continuity();
    let first = (&a.curve, a.geom_ref.as_ref());
    require_curved_parent(doc, first, start, "blendCurve.continuityA")?;
    let second = (&b.curve, b.geom_ref.as_ref());
    require_curved_parent(doc, second, end, "blendCurve.continuityB")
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
) -> Result<ResolvedCurveInput, DomainError> {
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
    let (a, b) = parse_blend_end_pair(args)?;
    let mut opts = BlendBetweenCurvesOptions {
        start_continuity: Some(ca),
        end_continuity: Some(cb),
        start_scale: Some(sa),
        end_scale: Some(sb),
        flip_start: args.flip_a,
        flip_end: args.flip_b,
        ..Default::default()
    };
    (opts.end_a, opts.param_a, opts.end_b, opts.param_b) = (a.0, a.1, b.0, b.1);
    Ok(opts)
}

type BlendEndSpec = (Option<CurveEnd>, Option<f64>);

fn parse_blend_end_pair(args: &BlendCurve) -> Result<(BlendEndSpec, BlendEndSpec), DomainError> {
    let a = parse_blend_end(
        &args.at_a,
        args.ta.as_deref(),
        "blendCurve.atA",
        "blendCurve.tA",
    )?;
    let b = parse_blend_end(
        &args.at_b,
        args.tb.as_deref(),
        "blendCurve.atB",
        "blendCurve.tB",
    )?;
    Ok((a, b))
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
) -> Result<BlendEndSpec, DomainError> {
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
