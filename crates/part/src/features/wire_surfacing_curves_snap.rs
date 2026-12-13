// SPDX-License-Identifier: GPL-2.0-only
//! Endpoint-snap resolution, parametrization parsing, and normalized parameter helpers
//! shared by F03 surfacing curve wire handlers (`cvCurve`, `editPointCurve`, `blendCurve`) (#4250).

use crate::{
    document::PartDocument,
    eval::PartEvaluationService,
    feature::surfacing_feature::SurfacingGeometryRef,
    features::{
        wire_helpers::wire_err,
        wire_surfacing_refs::{
            eval_scalar_expr_or, is_empty_ref, parse_continuity_str, resolve_curve_input,
        },
    },
    surfacing::{
        BlendEndpointState, ContinuityOrder, CurveEnd, CurveSnapConstraint, KnotSpacing,
        NurbsCurve3D,
    },
    vec3,
};
use oblikovati_api::wire::featureargs::CurveEndpointSnap;
use oblikovati_foundation::DomainError;

/// Resolved curve endpoint snap constraint along with its associative target geometry ref.
pub(super) struct ResolvedCurveSnap {
    pub(super) constraint: CurveSnapConstraint,
    pub(super) geom_ref: Option<SurfacingGeometryRef>,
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
    if is_empty_ref(&snap.target) {
        return Err(wire_err(
            format!("{label}.target"),
            "non-empty SurfacingEntityRef (featureId, referenceKey, or sketchIndex)",
        ));
    }
    let resolved = resolve_curve_input(doc, eval, &snap.target, &format!("{label}.target"))?;
    let continuity = parse_snap_continuity(&snap.continuity, &format!("{label}.continuity"))?;
    let scale = parse_snap_scale(doc, &snap.scale, &format!("{label}.scale"))?;
    let state = resolve_snap_state(&resolved.curve, snap, anchor_pt, is_start, label)?;
    Ok(Some(ResolvedCurveSnap {
        constraint: CurveSnapConstraint {
            state,
            continuity,
            scale,
        },
        geom_ref: resolved.geom_ref,
    }))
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

fn resolve_snap_state(
    target: &NurbsCurve3D,
    snap: &CurveEndpointSnap,
    anchor_pt: [f64; 3],
    is_start: bool,
    label: &str,
) -> Result<BlendEndpointState, DomainError> {
    let mut state = match snap.at.trim().to_ascii_lowercase().as_str() {
        "" => extract_end_state(
            target,
            closest_target_end(target, anchor_pt, is_start),
            is_start,
        ),
        "start" => extract_end_state(target, CurveEnd::Start, is_start),
        "end" => extract_end_state(target, CurveEnd::End, is_start),
        "param" => {
            let u = parse_unit_param(snap.t.as_deref(), &format!("{label}.t"))?;
            let (t0, t1) = target.domain();
            BlendEndpointState::from_curve_at_param(target, t0 + u * (t1 - t0), false)
        }
        other => {
            return Err(wire_err(
                format!("{label}.at"),
                format!("start|end|param, got {other:?}"),
            ));
        }
    }
    .map_err(|e| wire_err(label, e))?;
    if snap.flip {
        state = state.flipped_tangent();
    }
    Ok(state)
}

fn extract_end_state(
    target: &NurbsCurve3D,
    end: CurveEnd,
    is_start: bool,
) -> Result<BlendEndpointState, String> {
    if is_start {
        BlendEndpointState::from_curve_start(target, end)
    } else {
        BlendEndpointState::from_curve_end(target, end)
    }
}

fn closest_target_end(target: &NurbsCurve3D, anchor_pt: [f64; 3], is_start: bool) -> CurveEnd {
    let (t0, t1) = target.domain();
    let d_start = vec3::dist(anchor_pt, target.eval(t0));
    let d_end = vec3::dist(anchor_pt, target.eval(t1));
    let tol = crate::tolerances::SINGULARITY_TOL;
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
