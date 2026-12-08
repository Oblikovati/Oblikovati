// SPDX-License-Identifier: GPL-2.0-only
//! Curve-endpoint and surface-edge differential evaluators for `analysis.continuity` (G3).

use super::continuity::{ContinuityEntityRef, ContinuitySample, CurvatureNorm};
use oblikovati_api::wire::{FACE_EVAL_CLOSEST_POINT, FACE_EVAL_NORMAL_AT_PARAM};
use oblikovati_martensite::{
    EDGE_EVAL_CLOSEST_POINT, EDGE_EVAL_CURVATURE, EDGE_EVAL_POINT, EDGE_EVAL_TANGENT,
    FACE_EVAL_CURVATURE, NamedSolid,
};
use oblikovati_model::{
    history::DocumentEditHistory,
    identity::DocumentGuid,
    vec3::{cross as cross3, dot as dot3},
};

pub(super) fn eval_curve_endpoint_pair(
    body_a: &NamedSolid,
    ref_a: &ContinuityEntityRef,
    body_b: &NamedSolid,
    ref_b: &ContinuityEntityRef,
    history: &DocumentEditHistory,
    guid: DocumentGuid,
    norm: CurvatureNorm,
) -> Result<ContinuitySample, String> {
    let edge_a = resolve_edge_key(body_a, history, guid, &ref_a.edge_key)?;
    let edge_b = resolve_edge_key(body_b, history, guid, &ref_b.edge_key)?;
    let range_a = body_a
        .body_edge_evaluate(history, guid, &edge_a, EDGE_EVAL_POINT, &[])?
        .param_range;
    let range_b = body_b
        .body_edge_evaluate(history, guid, &edge_b, EDGE_EVAL_POINT, &[])?
        .param_range;

    let (t_a, a_is_end, t_b, b_is_start) = pick_endpoints(
        body_a,
        &edge_a,
        range_a,
        &ref_a.endpoint,
        body_b,
        &edge_b,
        range_b,
        &ref_b.endpoint,
        history,
        guid,
    )?;

    let ea = body_a.body_edge_evaluate(history, guid, &edge_a, EDGE_EVAL_CURVATURE, &[t_a])?;
    let eb = body_b.body_edge_evaluate(history, guid, &edge_b, EDGE_EVAL_CURVATURE, &[t_b])?;

    let point_a = first_vec3(ea.points.as_deref())?;
    let point_b = first_vec3(eb.points.as_deref())?;
    let d1_a = first_vec3(ea.tangents.as_deref())?;
    let d1_b = first_vec3(eb.tangents.as_deref())?;
    let ka = ea
        .curvatures
        .as_deref()
        .and_then(|c| c.first())
        .copied()
        .unwrap_or(0.0);
    let kb = eb
        .curvatures
        .as_deref()
        .and_then(|c| c.first())
        .copied()
        .unwrap_or(0.0);

    let dir_a = if a_is_end { d1_a } else { neg3(d1_a) };
    let dir_b = if b_is_start { d1_b } else { neg3(d1_b) };
    let g0_gap = dist3(point_a, point_b);
    let g1_angle_deg = angle_deg(dir_a, dir_b);
    let g2_curv_diff = norm.diff(ka, kb);

    let ra = curve_curvature_rate(body_a, history, guid, &edge_a, range_a, t_a, a_is_end, ka);
    let rb = curve_curvature_rate(
        body_b,
        history,
        guid,
        &edge_b,
        range_b,
        t_b,
        !b_is_start,
        kb,
    );
    let g3_rate_diff = rate_diff(ra, rb);

    Ok(ContinuitySample {
        t: t_a,
        point_a,
        point_b,
        g0_gap,
        g1_angle_deg,
        g2_curv_diff,
        g3_rate_diff,
    })
}

#[allow(clippy::too_many_arguments)]
pub(super) fn eval_surface_edge_pair(
    body_a: &NamedSolid,
    ref_a: &ContinuityEntityRef,
    body_b: &NamedSolid,
    ref_b: &ContinuityEntityRef,
    history: &DocumentEditHistory,
    guid: DocumentGuid,
    count: usize,
    norm: CurvatureNorm,
) -> Result<Vec<ContinuitySample>, String> {
    let face_a = resolve_face_key(body_a, history, guid, &ref_a.face_key)?;
    let face_b = resolve_face_key(body_b, history, guid, &ref_b.face_key)?;
    let edge_a = resolve_edge_key(body_a, history, guid, &ref_a.edge_key)?;
    let edge_b = (!ref_b.edge_key.trim().is_empty()).then(|| ref_b.edge_key.trim().to_string());

    let range = body_a
        .body_edge_evaluate(history, guid, &edge_a, EDGE_EVAL_POINT, &[])?
        .param_range;
    let params: Vec<f64> = (0..count)
        .map(|i| range[0] + (range[1] - range[0]) * (i as f64 / (count - 1) as f64))
        .collect();
    let edge_eval =
        body_a.body_edge_evaluate(history, guid, &edge_a, EDGE_EVAL_TANGENT, &params)?;
    let pts_a = edge_eval.points.as_deref().unwrap_or(&[]);
    let tans_a = edge_eval.tangents.as_deref().unwrap_or(&[]);

    let mut samples = Vec::with_capacity(count);
    for (i, &t) in params.iter().enumerate() {
        let base = i * 3;
        if base + 2 >= pts_a.len() || base + 2 >= tans_a.len() {
            continue;
        }
        let point_a = [pts_a[base], pts_a[base + 1], pts_a[base + 2]];
        let edge_tan = [tans_a[base], tans_a[base + 1], tans_a[base + 2]];
        let point_b = if let Some(ref eb) = edge_b {
            let proj =
                body_b.body_edge_evaluate(history, guid, eb, EDGE_EVAL_CLOSEST_POINT, &point_a)?;
            first_vec3(proj.points.as_deref())?
        } else {
            let proj = body_b.body_face_evaluate(
                history,
                guid,
                &face_b,
                FACE_EVAL_CLOSEST_POINT,
                &point_a,
            )?;
            first_vec3(proj.points.as_deref())?
        };
        let (na, ka, ra) =
            surface_cross_seam_metrics(body_a, history, guid, &face_a, point_a, edge_tan)?;
        let (nb, kb, rb) =
            surface_cross_seam_metrics(body_b, history, guid, &face_b, point_b, edge_tan)?;
        let align_sign = if dot3(na, nb) < 0.0 { -1.0 } else { 1.0 };
        let nb_aligned = [nb[0] * align_sign, nb[1] * align_sign, nb[2] * align_sign];
        samples.push(ContinuitySample {
            t,
            point_a,
            point_b,
            g0_gap: dist3(point_a, point_b),
            g1_angle_deg: angle_deg(na, nb_aligned),
            g2_curv_diff: norm.diff(ka, kb * align_sign),
            g3_rate_diff: rate_diff(ra, rb * align_sign),
        });
    }
    Ok(samples)
}

#[allow(clippy::too_many_arguments)]
fn pick_endpoints(
    body_a: &NamedSolid,
    edge_a: &str,
    range_a: [f64; 2],
    end_a: &str,
    body_b: &NamedSolid,
    edge_b: &str,
    range_b: [f64; 2],
    end_b: &str,
    history: &DocumentEditHistory,
    guid: DocumentGuid,
) -> Result<(f64, bool, f64, bool), String> {
    let explicit_a = parse_endpoint_flag(end_a)?;
    let explicit_b = parse_endpoint_flag(end_b)?;
    if let (Some(a_end), Some(b_end)) = (explicit_a, explicit_b) {
        let ta = if a_end { range_a[1] } else { range_a[0] };
        let tb = if b_end { range_b[1] } else { range_b[0] };
        return Ok((ta, a_end, tb, !b_end));
    }
    let pa = body_a.body_edge_evaluate(history, guid, edge_a, EDGE_EVAL_POINT, &range_a)?;
    let pb = body_b.body_edge_evaluate(history, guid, edge_b, EDGE_EVAL_POINT, &range_b)?;
    let pts_a = pa.points.as_deref().unwrap_or(&[]);
    let pts_b = pb.points.as_deref().unwrap_or(&[]);
    if pts_a.len() < 6 || pts_b.len() < 6 {
        return Ok((range_a[1], true, range_b[0], true));
    }
    let a_ends = [
        [pts_a[0], pts_a[1], pts_a[2]],
        [pts_a[3], pts_a[4], pts_a[5]],
    ];
    let b_ends = [
        [pts_b[0], pts_b[1], pts_b[2]],
        [pts_b[3], pts_b[4], pts_b[5]],
    ];
    let mut best = (range_a[1], true, range_b[0], true, f64::INFINITY);
    for (ia, &pa_pt) in a_ends.iter().enumerate() {
        if explicit_a.is_some_and(|want_end| want_end != (ia == 1)) {
            continue;
        }
        for (ib, &pb_pt) in b_ends.iter().enumerate() {
            if explicit_b.is_some_and(|want_end| want_end != (ib == 1)) {
                continue;
            }
            let d = dist3(pa_pt, pb_pt);
            if d < best.4 {
                best = (range_a[ia], ia == 1, range_b[ib], ib == 0, d);
            }
        }
    }
    Ok((best.0, best.1, best.2, best.3))
}

fn parse_endpoint_flag(raw: &str) -> Result<Option<bool>, String> {
    match raw.trim() {
        "" => Ok(None),
        "start" => Ok(Some(false)),
        "end" => Ok(Some(true)),
        other => Err(format!(
            "analysis.continuity endpoint {other:?}: expected \"start\", \"end\", or empty"
        )),
    }
}

fn surface_cross_seam_metrics(
    body: &NamedSolid,
    history: &DocumentEditHistory,
    guid: DocumentGuid,
    face_key: &str,
    point: [f64; 3],
    edge_tan: [f64; 3],
) -> Result<([f64; 3], f64, f64), String> {
    let proj = body.body_face_evaluate(history, guid, face_key, FACE_EVAL_CLOSEST_POINT, &point)?;
    let uvs = proj.u_vs.as_deref().unwrap_or(&[]);
    let (u, v) = if uvs.len() >= 2 {
        (uvs[0], uvs[1])
    } else {
        (0.5, 0.5)
    };
    let diff = body.body_face_evaluate_differential(
        history,
        guid,
        face_key,
        FACE_EVAL_CURVATURE,
        &[u, v],
    )?;
    let normal = first_vec3(diff.normals.as_deref()).unwrap_or_else(|_| {
        body.body_face_evaluate(history, guid, face_key, FACE_EVAL_NORMAL_AT_PARAM, &[u, v])
            .ok()
            .and_then(|r| first_vec3(r.normals.as_deref()).ok())
            .unwrap_or([0.0, 0.0, 1.0])
    });
    let Some(curv) = diff.curvature.as_deref().and_then(|c| c.first()) else {
        return Ok((normal, 0.0, 0.0));
    };
    let w = normalize3(cross3(normal, normalize3(edge_tan)));
    let kn = euler_normal_curvature(curv.k1, curv.k2, curv.dir1, curv.dir2, w);
    let rate = surface_curvature_rate(
        body,
        history,
        guid,
        face_key,
        &diff.param_range,
        u,
        v,
        point,
        w,
        kn,
    );
    Ok((normal, kn, rate))
}

#[allow(clippy::too_many_arguments)]
fn surface_curvature_rate(
    body: &NamedSolid,
    history: &DocumentEditHistory,
    guid: DocumentGuid,
    face_key: &str,
    pr: &[f64],
    u: f64,
    v: f64,
    point: [f64; 3],
    w: [f64; 3],
    kn: f64,
) -> f64 {
    if pr.len() != 4 {
        return 0.0;
    }
    let du = ((pr[2] - pr[0]).abs() * 1e-3).max(1e-6);
    let dv = ((pr[3] - pr[1]).abs() * 1e-3).max(1e-6);
    let u2 = if u + du <= pr[2] {
        u + du
    } else {
        (u - du).max(pr[0])
    };
    let v2 = if v + dv <= pr[3] {
        v + dv
    } else {
        (v - dv).max(pr[1])
    };
    let Ok(d2) = body.body_face_evaluate_differential(
        history,
        guid,
        face_key,
        FACE_EVAL_CURVATURE,
        &[u2, v2],
    ) else {
        return 0.0;
    };
    let (Ok(p2), Some(c2)) = (
        first_vec3(d2.points.as_deref()),
        d2.curvature.as_deref().and_then(|c| c.first()),
    ) else {
        return 0.0;
    };
    let ds = dist3(point, p2);
    if ds > 1e-9 {
        (euler_normal_curvature(c2.k1, c2.k2, c2.dir1, c2.dir2, w) - kn) / ds
    } else {
        0.0
    }
}

#[allow(clippy::too_many_arguments)]
fn curve_curvature_rate(
    body: &NamedSolid,
    history: &DocumentEditHistory,
    guid: DocumentGuid,
    edge_key: &str,
    range: [f64; 2],
    t_end: f64,
    step_backward: bool,
    k_end: f64,
) -> f64 {
    let dt = ((range[1] - range[0]).abs() * 1e-3).max(1e-6);
    let t_next = if step_backward {
        (t_end - dt).max(range[0])
    } else {
        (t_end + dt).min(range[1])
    };
    let Ok(ev0) = body.body_edge_evaluate(history, guid, edge_key, EDGE_EVAL_POINT, &[t_end])
    else {
        return 0.0;
    };
    let Ok(ev1) = body.body_edge_evaluate(history, guid, edge_key, EDGE_EVAL_CURVATURE, &[t_next])
    else {
        return 0.0;
    };
    let (Ok(p0), Ok(p1)) = (
        first_vec3(ev0.points.as_deref()),
        first_vec3(ev1.points.as_deref()),
    ) else {
        return 0.0;
    };
    let ds = dist3(p0, p1);
    if ds <= 1e-9 {
        return 0.0;
    }
    let k1 = ev1
        .curvatures
        .as_deref()
        .and_then(|c| c.first())
        .copied()
        .unwrap_or(k_end);
    let sign = if step_backward { 1.0 } else { -1.0 };
    sign * (k_end - k1) / ds
}

fn euler_normal_curvature(k1: f64, k2: f64, dir1: [f64; 3], dir2: [f64; 3], w: [f64; 3]) -> f64 {
    let c1 = dot3(w, dir1);
    let c2 = dot3(w, dir2);
    k1 * c1 * c1 + k2 * c2 * c2
}

fn resolve_edge_key(
    body: &NamedSolid,
    history: &DocumentEditHistory,
    guid: DocumentGuid,
    explicit: &str,
) -> Result<String, String> {
    if !explicit.trim().is_empty() {
        return Ok(explicit.trim().to_string());
    }
    body.edge_wire_key_at(history, guid, 0)
}

fn resolve_face_key(
    body: &NamedSolid,
    history: &DocumentEditHistory,
    guid: DocumentGuid,
    explicit: &str,
) -> Result<String, String> {
    if !explicit.trim().is_empty() {
        return Ok(explicit.trim().to_string());
    }
    body.face_wire_key_at(history, guid, 0)
}

fn rate_diff(ra: f64, rb: f64) -> f64 {
    if ra.abs() <= 1e-6 && rb.abs() <= 1e-6 {
        return 0.0;
    }
    (ra - rb).abs() / ra.abs().max(rb.abs()).max(1e-6)
}

fn first_vec3(vals: Option<&[f64]>) -> Result<[f64; 3], String> {
    let slice = vals
        .filter(|s| s.len() >= 3)
        .ok_or_else(|| "analysis.continuity: evaluation returned no 3D vector".to_string())?;
    Ok([slice[0], slice[1], slice[2]])
}

fn dist3(a: [f64; 3], b: [f64; 3]) -> f64 {
    let dx = a[0] - b[0];
    let dy = a[1] - b[1];
    let dz = a[2] - b[2];
    (dx * dx + dy * dy + dz * dz).sqrt()
}

fn normalize3(v: [f64; 3]) -> [f64; 3] {
    let len = dot3(v, v).sqrt();
    if !len.is_finite() || len <= 1e-12 {
        [1.0, 0.0, 0.0]
    } else {
        [v[0] / len, v[1] / len, v[2] / len]
    }
}

fn neg3(v: [f64; 3]) -> [f64; 3] {
    [-v[0], -v[1], -v[2]]
}

fn angle_deg(a: [f64; 3], b: [f64; 3]) -> f64 {
    let na = normalize3(a);
    let nb = normalize3(b);
    dot3(na, nb).clamp(-1.0, 1.0).acos().to_degrees()
}
