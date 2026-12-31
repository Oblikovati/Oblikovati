// SPDX-License-Identifier: GPL-2.0-only
//! Validation, section preparation, and chord-length V-parameterization helpers for Skin surfaces.

use super::{
    PrimarySurfaceError,
    skin::{MAX_CROWN_SHAPE, SkinCrownMode, SkinFlowControl, SkinOptions, SkinTopology},
    vec_dist,
};
use crate::surfacing::{align_rebuild::rebuild_curve, curves::NurbsCurve3D};

pub(super) fn validate_skin_options(
    count: usize,
    opt: &SkinOptions,
) -> Result<(), PrimarySurfaceError> {
    let err = PrimarySurfaceError::InvalidInput;
    if count < 2 {
        let msg = format!("skin_surface requires at least 2 section curves, got {count}");
        return Err(err(msg));
    }
    if matches!(opt.topology, SkinTopology::Closed) && count < 3 {
        let msg = format!("closed skin topology requires at least 3 section curves, got {count}");
        return Err(err(msg));
    }
    if !opt.min_span_length.is_finite() || opt.min_span_length < 0.0 {
        let v = opt.min_span_length;
        let msg = format!("min_span_length ({v}) must be finite and non-negative");
        return Err(err(msg));
    }
    validate_skin_crown_and_rebuild(opt)
}

fn validate_skin_crown_and_rebuild(opt: &SkinOptions) -> Result<(), PrimarySurfaceError> {
    let err = PrimarySurfaceError::InvalidInput;
    if matches!(opt.crown, SkinCrownMode::Proportional(v) | SkinCrownMode::Absolute(v) if !v.is_finite())
    {
        return Err(err("skin crown value must be finite".into()));
    }
    let (sh, pos) = (opt.crown_shape, opt.crown_position);
    if !sh.is_finite() || !(-1.0..=MAX_CROWN_SHAPE).contains(&sh) {
        let msg = format!("crown_shape ({sh}) must be finite and in [-1.0, {MAX_CROWN_SHAPE}]");
        return Err(err(msg));
    }
    if !pos.is_finite() || !(0.05..=0.95).contains(&pos) {
        let msg = format!("crown_position ({pos}) must be finite and in [0.05, 0.95]");
        return Err(err(msg));
    }
    if opt.rebuild_spans == Some(0) {
        return Err(err("rebuild_spans must be >= 1".into()));
    }
    Ok(())
}

pub(super) fn validate_distinct_sections(
    sections: &[NurbsCurve3D],
) -> Result<(), PrimarySurfaceError> {
    for i in 1..sections.len() {
        if sections_are_coincident(&sections[i - 1], &sections[i]) {
            return Err(PrimarySurfaceError::DegenerateGeometry(format!(
                "skin sections {} and {i} are coincident or identical",
                i - 1
            )));
        }
    }
    Ok(())
}

fn sections_are_coincident(a: &NurbsCurve3D, b: &NurbsCurve3D) -> bool {
    const SAMPLES: usize = 5;
    const COINCIDENT_TOL: f64 = 1e-6;
    let ((a0, a1), (b0, b1)) = (a.domain(), b.domain());
    let (mut max_dir, mut max_rev) = (0.0_f64, 0.0_f64);
    for s in 0..SAMPLES {
        let f = (s as f64) / ((SAMPLES - 1) as f64);
        let pa = a.eval(a0 + f * (a1 - a0));
        max_dir = max_dir.max(vec_dist(pa, b.eval(b0 + f * (b1 - b0))));
        max_rev = max_rev.max(vec_dist(pa, b.eval(b1 - f * (b1 - b0))));
    }
    max_dir <= COINCIDENT_TOL || max_rev <= COINCIDENT_TOL
}

pub(super) fn prepare_sections(
    sections: &[NurbsCurve3D],
    opt: &SkinOptions,
) -> Result<Vec<NurbsCurve3D>, PrimarySurfaceError> {
    let mut out = sections.to_vec();
    if matches!(
        opt.flow_control,
        SkinFlowControl::ConnectEnds | SkinFlowControl::Extend
    ) {
        align_section_directions(&mut out);
    }
    let spans = opt.rebuild_spans.or(opt.explicit_control.then_some(2));
    if let Some(requested) = spans {
        rebuild_skin_sections(&mut out, requested, opt)?;
    }
    Ok(out)
}

fn align_section_directions(out: &mut [NurbsCurve3D]) {
    for i in 1..out.len() {
        let (a0, a1) = out[i - 1].domain();
        let (b0, b1) = out[i].domain();
        let (pa0, pa1) = (out[i - 1].eval(a0), out[i - 1].eval(a1));
        let (pb0, pb1) = (out[i].eval(b0), out[i].eval(b1));
        let direct = vec_dist(pa0, pb0) + vec_dist(pa1, pb1);
        let flipped = vec_dist(pa0, pb1) + vec_dist(pa1, pb0);
        if flipped + crate::tolerances::DIRECTION_TOL < direct {
            out[i] = reverse_curve(&out[i]);
        }
    }
}

fn rebuild_skin_sections(
    out: &mut [NurbsCurve3D],
    requested: usize,
    opt: &SkinOptions,
) -> Result<(), PrimarySurfaceError> {
    let min_arc = out
        .iter()
        .map(|c| c.arc_length(32))
        .fold(f64::INFINITY, f64::min);
    let eff = effective_rebuild_spans(requested, min_arc, opt.min_span_length);
    for c in out {
        let base_deg = if opt.explicit_control { 3 } else { 1 };
        let own = c
            .degree
            .max(base_deg)
            .clamp(1, crate::surfacing::MAX_DEGREE);
        let deg = opt.degree_u.unwrap_or(own);
        *c = rebuild_curve(c, deg, eff)
            .map_err(PrimarySurfaceError::InvalidInput)?
            .curve;
    }
    Ok(())
}

fn effective_rebuild_spans(requested: usize, min_arc: f64, min_span_len: f64) -> usize {
    if min_span_len > 0.0 && min_arc.is_finite() {
        let cap = ((min_arc / min_span_len).floor() as usize).max(1);
        requested.min(cap).max(1)
    } else {
        requested
    }
}

pub(super) fn sections_match_endpoints(sections: &[NurbsCurve3D]) -> bool {
    let (Some(first), Some(last)) = (sections.first(), sections.last()) else {
        return false;
    };
    let ((f0, f1), (l0, l1)) = (first.domain(), last.domain());
    let tol = crate::tolerances::GEOMETRIC_COINCIDENCE_TOL;
    vec_dist(first.eval(f0), last.eval(l0)) < tol
        && vec_dist(first.eval(f1), last.eval(l1)) < tol
        && vec_dist(first.eval(0.5 * (f0 + f1)), last.eval(0.5 * (l0 + l1))) < tol
}

fn reverse_curve(curve: &NurbsCurve3D) -> NurbsCurve3D {
    let control_points = curve.control_points.iter().copied().rev().collect();
    let weights = curve
        .weights
        .as_ref()
        .map(|ws| ws.iter().copied().rev().collect());
    let (t0, t1) = curve.domain();
    let knots = curve.knots.iter().rev().map(|&k| t0 + t1 - k).collect();
    NurbsCurve3D {
        degree: curve.degree,
        control_points,
        weights,
        knots,
        periodic: curve.periodic,
    }
}

pub(super) fn average_chord_v_params(compat: &[NurbsCurve3D]) -> Vec<f64> {
    let (k, pu) = (compat.len(), compat[0].control_points.len());
    let chords: Vec<f64> = (1..k)
        .map(|s| {
            (0..pu)
                .map(|i| vec_dist(compat[s].control_points[i], compat[s - 1].control_points[i]))
                .sum::<f64>()
                / (pu as f64)
        })
        .collect();
    normalize_chord_params(&chords, k)
}

fn normalize_chord_params(chords: &[f64], k: usize) -> Vec<f64> {
    let total: f64 = chords.iter().sum();
    if total <= crate::tolerances::SINGULARITY_TOL {
        return (0..k).map(|i| (i as f64) / ((k - 1) as f64)).collect();
    }
    let mut params = vec![0.0; k];
    let mut acc = 0.0;
    for s in 1..(k - 1) {
        acc += chords[s - 1];
        params[s] = acc / total;
    }
    params[k - 1] = 1.0;
    params
}
