// SPDX-License-Identifier: GPL-2.0-only
//! Endpoint-snap resolution, parametrization parsing, and normalized parameter helpers
//! shared by F03 surfacing curve wire handlers (`cvCurve`, `editPointCurve`, `blendCurve`) (#4250).

use crate::{
    document::PartDocument,
    eval::PartEvaluationService,
    feature::surfacing_feature::{
        CurveSnapAt, CurveSnapRecipe, SurfacingGeometryRef, SurfacingInputRefs,
    },
    features::{
        wire_helpers::wire_err,
        wire_surfacing_curves::limits::require_curved_parent,
        wire_surfacing_refs::{
            ResolvedCurveInput, eval_scalar_expr_or, is_empty_ref, parse_continuity_str,
            resolve_curve_input,
        },
    },
    surfacing::{
        BlendEndpointState, ContinuityOrder, CurveEnd, CurveSnapConstraint, KnotSpacing,
        NurbsCurve3D, curves_options::extract_snap_endpoint_state,
    },
    vec3,
};
use oblikovati_api::wire::featureargs::{CurveEndpointSnap, SurfacingEntityRef};
use oblikovati_foundation::DomainError;

/// Resolved curve endpoint snap constraint along with its associative target geometry ref and recipe.
pub(super) struct ResolvedCurveSnap {
    pub(super) constraint: CurveSnapConstraint,
    pub(super) geom_ref: Option<SurfacingGeometryRef>,
    pub(super) at: CurveSnapAt,
    pub(super) flip: bool,
}

impl ResolvedCurveSnap {
    fn new(
        constraint: CurveSnapConstraint,
        geom_ref: Option<SurfacingGeometryRef>,
        at: CurveSnapAt,
        flip: bool,
    ) -> Self {
        Self {
            constraint,
            geom_ref,
            at,
            flip,
        }
    }
}

/// Parse a canonical parametrization string (`"" | "chord"`, `"uniform"`, `"centripetal"`).
pub(super) fn parse_parametrization(raw: &str, label: &str) -> Result<KnotSpacing, DomainError> {
    match raw.trim().to_ascii_lowercase().as_str() {
        "" | "chord" => Ok(KnotSpacing::Chord),
        "uniform" => Ok(KnotSpacing::Uniform),
        "centripetal" => Ok(KnotSpacing::Centripetal),
        other => Err(wire_err(
            label,
            format!("uniform, chord, or centripetal, got {other:?}"),
        )),
    }
}

/// Validate a normalized curve parameter `t` in `0.0..=1.0` required for `"param"` mode.
pub(super) fn parse_unit_param(t_opt: Option<&f64>, label: &str) -> Result<f64, DomainError> {
    let Some(&t) = t_opt else {
        return Err(wire_err(
            label,
            "finite parameter in 0.0..=1.0 when mode is \"param\"",
        ));
    };
    if !t.is_finite() || !(0.0..=1.0).contains(&t) {
        return Err(wire_err(
            label,
            format!("finite parameter in 0.0..=1.0, got {t}"),
        ));
    }
    Ok(t)
}

/// Resolve both optional start and end endpoint snaps for a curve feature.
pub(super) fn resolve_snap_pair(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    start: Option<&CurveEndpointSnap>,
    end: Option<&CurveEndpointSnap>,
    pts: &[[f64; 3]],
    prefix: &str,
) -> Result<(Option<ResolvedCurveSnap>, Option<ResolvedCurveSnap>), DomainError> {
    let start_label = format!("{prefix}.startSnap");
    let end_label = format!("{prefix}.endSnap");
    let s = resolve_endpoint_snap(doc, eval, start, pts[0], true, &start_label)?;
    let e = resolve_endpoint_snap(doc, eval, end, pts[pts.len() - 1], false, &end_label)?;
    Ok((s, e))
}

/// Resolve an optional [`CurveEndpointSnap`] against the live Part document.
pub(super) fn resolve_endpoint_snap(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    snap_opt: Option<&CurveEndpointSnap>,
    anchor_pt: [f64; 3],
    is_start: bool,
    label: &str,
) -> Result<Option<ResolvedCurveSnap>, DomainError> {
    let Some(snap) = snap_opt else {
        return Ok(None);
    };
    let res = resolve_snap_target(doc, eval, &snap.target, label)?;
    let (c, at) = build_snap_constraint(doc, &res.curve, snap, anchor_pt, is_start, label)?;
    let parent = (&res.curve, res.geom_ref.as_ref());
    require_curved_parent(doc, parent, c.continuity, label)?;
    Ok(Some(ResolvedCurveSnap::new(c, res.geom_ref, at, snap.flip)))
}

fn build_snap_constraint(
    doc: &PartDocument,
    curve: &NurbsCurve3D,
    snap: &CurveEndpointSnap,
    anchor: [f64; 3],
    is_start: bool,
    label: &str,
) -> Result<(CurveSnapConstraint, CurveSnapAt), DomainError> {
    let (continuity, scale) = parse_snap_cont_and_scale(doc, snap, label)?;
    let at = parse_snap_at(curve, snap, anchor, is_start, label)?;
    let state = eval_snap_at_state(curve, at, is_start, snap.flip, label)?;
    Ok((
        CurveSnapConstraint {
            state,
            continuity,
            scale,
        },
        at,
    ))
}

fn parse_snap_cont_and_scale(
    doc: &PartDocument,
    snap: &CurveEndpointSnap,
    label: &str,
) -> Result<(ContinuityOrder, f64), DomainError> {
    let cont = parse_snap_continuity(&snap.continuity, &format!("{label}.continuity"))?;
    let scale = parse_snap_scale(doc, &snap.scale, &format!("{label}.scale"))?;
    Ok((cont, scale))
}

fn resolve_snap_target(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    target: &SurfacingEntityRef,
    label: &str,
) -> Result<ResolvedCurveInput, DomainError> {
    let target_label = format!("{label}.target");
    if is_empty_ref(target) {
        return Err(wire_err(
            target_label,
            "non-empty SurfacingEntityRef (featureId, referenceKey, or sketchIndex)",
        ));
    }
    resolve_curve_input(doc, eval, target, &target_label)
}

fn parse_snap_continuity(raw: &str, label: &str) -> Result<ContinuityOrder, DomainError> {
    if raw.trim().is_empty() {
        return Ok(ContinuityOrder::G0Position);
    }
    parse_continuity_str(raw, label)
}

fn parse_snap_scale(doc: &PartDocument, raw: &str, label: &str) -> Result<f64, DomainError> {
    let scale = eval_scalar_expr_or(doc, raw, 1.0, label)?;
    if !scale.is_finite() || scale <= crate::tolerances::SINGULARITY_TOL {
        return Err(wire_err(label, format!("finite scale > 0, got {scale}")));
    }
    Ok(scale)
}

fn parse_snap_at(
    target: &NurbsCurve3D,
    snap: &CurveEndpointSnap,
    anchor: [f64; 3],
    is_start: bool,
    label: &str,
) -> Result<CurveSnapAt, DomainError> {
    match snap.at.trim().to_ascii_lowercase().as_str() {
        "" => Ok(closest_snap_at(target, anchor, is_start)),
        "start" => Ok(CurveSnapAt::Start),
        "end" => Ok(CurveSnapAt::End),
        "param" => parse_snap_param(snap.t.as_deref(), label),
        other => Err(wire_err(
            format!("{label}.at"),
            format!("start|end|param, got {other:?}"),
        )),
    }
}

fn closest_snap_at(target: &NurbsCurve3D, anchor: [f64; 3], is_start: bool) -> CurveSnapAt {
    curve_end_to_snap_at(closest_target_end(target, anchor, is_start))
}

fn parse_snap_param(t_opt: Option<&f64>, label: &str) -> Result<CurveSnapAt, DomainError> {
    parse_unit_param(t_opt, &format!("{label}.t")).map(CurveSnapAt::Param)
}

fn curve_end_to_snap_at(end: CurveEnd) -> CurveSnapAt {
    match end {
        CurveEnd::Start => CurveSnapAt::Start,
        CurveEnd::End => CurveSnapAt::End,
    }
}

fn eval_snap_at_state(
    target: &NurbsCurve3D,
    at: CurveSnapAt,
    is_start: bool,
    flip: bool,
    label: &str,
) -> Result<BlendEndpointState, DomainError> {
    let (end, param) = match at {
        CurveSnapAt::Start => (Some(CurveEnd::Start), None),
        CurveSnapAt::End => (Some(CurveEnd::End), None),
        CurveSnapAt::Param(u) => (None, Some(u)),
    };
    extract_snap_endpoint_state(target, end, param, is_start, flip).map_err(|e| wire_err(label, e))
}

fn closest_target_end(target: &NurbsCurve3D, anchor_pt: [f64; 3], is_start: bool) -> CurveEnd {
    let (t0, t1) = target.domain();
    let d_start = vec3::dist(anchor_pt, target.eval(t0));
    let d_end = vec3::dist(anchor_pt, target.eval(t1));
    let tol = crate::tolerances::CONFUSION_TOL;
    if is_start {
        if d_start + tol < d_end {
            CurveEnd::Start
        } else {
            CurveEnd::End
        }
    } else if d_end + tol < d_start {
        CurveEnd::End
    } else {
        CurveEnd::Start
    }
}

/// Collect `sketch_curve_refs` and matching [`CurveSnapRecipe`] indices for start/end snaps.
pub(super) fn collect_snap_refs_and_recipes(
    start: Option<ResolvedCurveSnap>,
    end: Option<ResolvedCurveSnap>,
) -> (
    SurfacingInputRefs,
    Option<CurveSnapRecipe>,
    Option<CurveSnapRecipe>,
) {
    let mut curve_refs = Vec::new();
    let start_recipe = push_snap_ref(&mut curve_refs, start);
    let end_recipe = push_snap_ref(&mut curve_refs, end);
    let refs = SurfacingInputRefs {
        sketch_curve_refs: curve_refs,
        ..Default::default()
    };
    (refs, start_recipe, end_recipe)
}

fn push_snap_ref(
    refs: &mut Vec<SurfacingGeometryRef>,
    snap: Option<ResolvedCurveSnap>,
) -> Option<CurveSnapRecipe> {
    let s = snap?;
    let geom_ref = s.geom_ref?;
    let target_ref_index = refs.len();
    refs.push(geom_ref);
    Some(CurveSnapRecipe {
        target_ref_index,
        at: s.at,
        continuity: s.constraint.continuity,
        scale: s.constraint.scale,
        flip: s.flip,
    })
}

/// Map a [`ContinuityOrder`] to its derivative count (`0` for G0 .. `3` for G3).
pub(super) fn snap_derivative_rank(snap: Option<&ResolvedCurveSnap>) -> usize {
    let Some(s) = snap else {
        return 0;
    };
    match s.constraint.continuity {
        ContinuityOrder::FreeBoundary | ContinuityOrder::G0Position => 0,
        ContinuityOrder::G1Tangent | ContinuityOrder::ImpliedTangent => 1,
        ContinuityOrder::G2Curvature | ContinuityOrder::ImpliedCurvature => 2,
        ContinuityOrder::G3CurvatureRate => 3,
    }
}
