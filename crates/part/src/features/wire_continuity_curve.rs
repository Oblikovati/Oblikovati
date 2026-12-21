// SPDX-License-Identifier: GPL-2.0-only
//! Curve-endpoint continuity sampling and shared continuity math helpers (#4304).

use super::wire_helpers::wire_err;
use crate::{
    eval::EvaluatedPart,
    kernel::{
        NamedSolid,
        body_queries::{EDGE_EVAL_CURVATURE, EDGE_EVAL_POINT},
    },
    tolerances::SINGULARITY_TOL,
    vec3::{dist, dot},
};
use oblikovati_api::wire::{
    AnalysisContinuityArgs, CURVATURE_NORM_MAX, CURVATURE_NORM_RELATIVE, CURVATURE_NORM_SUM,
    ContinuitySample, METHOD_ANALYSIS_CONTINUITY,
};
use oblikovati_foundation::DomainError;

#[derive(Clone, Copy)]
pub(super) enum CurvatureNormMode {
    Max,
    Sum,
    Relative,
}

impl CurvatureNormMode {
    pub(super) fn parse(raw: &str) -> Result<(Self, &'static str), DomainError> {
        match raw.trim() {
            "" | CURVATURE_NORM_RELATIVE => Ok((Self::Relative, CURVATURE_NORM_RELATIVE)),
            CURVATURE_NORM_MAX => Ok((Self::Max, CURVATURE_NORM_MAX)),
            CURVATURE_NORM_SUM => Ok((Self::Sum, CURVATURE_NORM_SUM)),
            other => Err(wire_err(
                METHOD_ANALYSIS_CONTINUITY,
                format!(
                    "curvatureNormalization {other:?}: expected \"relative\", \"max\", or \"sum\""
                ),
            )),
        }
    }

    pub(super) fn diff(self, ka: f64, kb: f64) -> f64 {
        let num = (ka - kb).abs();
        if ka.abs() <= SINGULARITY_TOL && kb.abs() <= SINGULARITY_TOL {
            return 0.0;
        }
        let denom = match self {
            Self::Max => ka.abs().max(kb.abs()),
            Self::Sum => ka.abs() + kb.abs(),
            Self::Relative => ka.abs(),
        };
        if denom <= SINGULARITY_TOL {
            num
        } else {
            num / denom
        }
    }
}

pub(super) fn sample_curve_endpoints(
    solid_a: &NamedSolid,
    solid_b: &NamedSolid,
    evaluated: &EvaluatedPart,
    args: &AnalysisContinuityArgs,
    norm: CurvatureNormMode,
) -> Result<ContinuitySample, DomainError> {
    let ea = resolve_edge_key(solid_a, evaluated, &args.a.edge_key)?;
    let eb = resolve_edge_key(solid_b, evaluated, &args.b.edge_key)?;
    let ((ta, a_end), (tb, b_start)) = choose_endpoints(
        (solid_a, &ea, &args.a.endpoint),
        (solid_b, &eb, &args.b.endpoint),
        evaluated,
    )?;
    let jet_a = eval_curve_jet(solid_a, evaluated, &ea, ta, a_end)?;
    let jet_b = eval_curve_jet(solid_b, evaluated, &eb, tb, b_start)?;
    Ok(build_curve_sample(ta, jet_a, jet_b, norm))
}

fn build_curve_sample(
    t: f64,
    (point_a, dir_a, ka): ([f64; 3], [f64; 3], f64),
    (point_b, dir_b, kb): ([f64; 3], [f64; 3], f64),
    norm: CurvatureNormMode,
) -> ContinuitySample {
    ContinuitySample {
        t,
        point_a,
        point_b,
        g0_gap: dist(point_a, point_b),
        g1_angle_deg: angle_between_deg(dir_a, dir_b),
        g2_curv_diff: norm.diff(ka, kb),
        g3_rate_diff: 0.0,
    }
}

type EndpointPair = ((f64, bool), (f64, bool));

fn choose_endpoints(
    (sa, ea, end_a): (&NamedSolid, &str, &str),
    (sb, eb, end_b): (&NamedSolid, &str, &str),
    ev: &EvaluatedPart,
) -> Result<EndpointPair, DomainError> {
    let ((ra, pa), fa) = (edge_end_points(sa, ev, ea)?, parse_endpoint_side(end_a)?);
    let ((rb, pb), fb) = (edge_end_points(sb, ev, eb)?, parse_endpoint_side(end_b)?);
    let mut best = ((ra[1], true), (rb[0], true), f64::INFINITY);
    for (ia, ib) in [(0, 0), (0, 1), (1, 0), (1, 1)] {
        if fa.is_none_or(|w| w == (ia == 1)) && fb.is_none_or(|w| w == (ib == 1)) {
            let d = dist(pa[ia], pb[ib]);
            if d < best.2 {
                best = ((ra[ia], ia == 1), (rb[ib], ib == 0), d);
            }
        }
    }
    Ok((best.0, best.1))
}

fn edge_end_points(
    solid: &NamedSolid,
    ev: &EvaluatedPart,
    key: &str,
) -> Result<([f64; 2], [[f64; 3]; 2]), DomainError> {
    let (scope, guid) = (ev.scope(), ev.document_guid());
    let r0 = solid
        .body_edge_evaluate(scope, guid, key, EDGE_EVAL_POINT, &[])
        .map_err(|e| wire_err(METHOD_ANALYSIS_CONTINUITY, e))?;
    let out = solid
        .body_edge_evaluate(scope, guid, key, EDGE_EVAL_POINT, &r0.param_range)
        .map_err(|e| wire_err(METHOD_ANALYSIS_CONTINUITY, e))?;
    let pts = out.points.unwrap_or_default();
    if pts.len() < 6 {
        let msg = format!("pts {pts:?}: expected 6 coords");
        return Err(wire_err(METHOD_ANALYSIS_CONTINUITY, msg));
    }
    Ok((
        r0.param_range,
        [[pts[0], pts[1], pts[2]], [pts[3], pts[4], pts[5]]],
    ))
}

fn parse_endpoint_side(raw: &str) -> Result<Option<bool>, DomainError> {
    match raw.trim() {
        "" => Ok(None),
        "start" => Ok(Some(false)),
        "end" => Ok(Some(true)),
        other => Err(wire_err(
            METHOD_ANALYSIS_CONTINUITY,
            format!("endpoint {other:?}: expected \"start\", \"end\", or empty"),
        )),
    }
}

fn eval_curve_jet(
    solid: &NamedSolid,
    ev: &EvaluatedPart,
    key: &str,
    t: f64,
    keep_sign: bool,
) -> Result<([f64; 3], [f64; 3], f64), DomainError> {
    let out = solid
        .body_edge_evaluate(
            ev.scope(),
            ev.document_guid(),
            key,
            EDGE_EVAL_CURVATURE,
            &[t],
        )
        .map_err(|e| wire_err(METHOD_ANALYSIS_CONTINUITY, e))?;
    let pt = first_xyz(out.points.as_deref())?;
    let t0 = first_xyz(out.tangents.as_deref())?;
    Ok((
        pt,
        oriented_tangent(t0, keep_sign),
        first_curvature(out.curvatures.as_deref()),
    ))
}

/// Keep the edge tangent, or reverse it when the joint runs against the edge direction.
pub(super) fn oriented_tangent(tangent: [f64; 3], keep_sign: bool) -> [f64; 3] {
    if keep_sign {
        tangent
    } else {
        [-tangent[0], -tangent[1], -tangent[2]]
    }
}

/// First sampled curvature; a straight edge reports no curvature array, which is curvature 0.
pub(super) fn first_curvature(curvatures: Option<&[f64]>) -> f64 {
    curvatures.and_then(|c| c.first()).copied().unwrap_or(0.0)
}

pub(super) fn resolve_edge_key(
    solid: &NamedSolid,
    evaluated: &EvaluatedPart,
    explicit: &str,
) -> Result<String, DomainError> {
    if !explicit.trim().is_empty() {
        return Ok(explicit.trim().to_owned());
    }
    solid
        .edge_wire_key_at(evaluated.scope(), evaluated.document_guid(), 0)
        .map_err(|e| wire_err(METHOD_ANALYSIS_CONTINUITY, e))
}

pub(super) fn first_xyz(raw: Option<&[f64]>) -> Result<[f64; 3], DomainError> {
    let vals = raw.filter(|s| s.len() >= 3).ok_or_else(|| {
        wire_err(
            "evaluation vector",
            format!("expected >= 3 numbers, got {raw:?}"),
        )
    })?;
    Ok([vals[0], vals[1], vals[2]])
}

pub(super) fn unit_or_x(v: [f64; 3]) -> [f64; 3] {
    let len = dot(v, v).sqrt();
    if !len.is_finite() || len <= SINGULARITY_TOL {
        [1.0, 0.0, 0.0]
    } else {
        [v[0] / len, v[1] / len, v[2] / len]
    }
}

pub(super) fn angle_between_deg(a: [f64; 3], b: [f64; 3]) -> f64 {
    dot(unit_or_x(a), unit_or_x(b))
        .clamp(-1.0, 1.0)
        .acos()
        .to_degrees()
}

pub(super) fn uniform_params(range: [f64; 2], count: usize) -> Vec<f64> {
    let n = count.max(2);
    (0..n)
        .map(|i| range[0] + (range[1] - range[0]) * (i as f64 / (n - 1) as f64))
        .collect()
}
