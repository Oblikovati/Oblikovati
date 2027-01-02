// SPDX-License-Identifier: GPL-2.0-only
//! Enrich planar-region certification declines with authored sketch entity IDs and positions.
use super::bounding_curves::{BoundingCurves, bounding_curves};
use super::distinct_curves::distinct_curves;
use super::*;
use crate::sketch::SketchEntityId;
use martensite_tkbo::profile_extrusion::{
    ArcSense, DeclineCause, PlanarProofVersion, PlanarProofWorkLimit, PlanarRegionSet,
    PlanarRegionWorkFailure, PlanarRegionWorkResult, ProfileCurve, ProfileCurveId, ProfileVertexId,
    Resolution, SketchProfile, build_planar_line_regions_with_work_and_cancel,
    build_planar_regions_with_proof_and_cancel,
};
use std::collections::BTreeMap;
use std::f64::consts::{FRAC_PI_2, TAU};

const COMPOSITE_MAX_COMPONENTS: u16 = 64;
const COMPOSITE_MAX_SUBINTERVALS: u64 = 65536;
const COMPOSITE_PROOF_VERSION: PlanarProofVersion = PlanarProofVersion::GeometricCompositeV6 {
    max_components: COMPOSITE_MAX_COMPONENTS,
    max_total_subintervals: COMPOSITE_MAX_SUBINTERVALS,
};

/// Build planar regions. Open chains bound nothing, so the closed profiles stay without them.
pub(crate) fn build_planar_regions_raw(
    profile: &SketchProfile,
    resolution: Resolution,
) -> PlanarRegionWorkResult {
    let profile = &*distinct_curves(profile);
    let result = certify_planar_regions(profile, resolution);
    let open = |failure: &PlanarRegionWorkFailure| {
        matches!(failure.decline().cause, DeclineCause::OpenProfile { .. })
    };
    if !result.as_ref().is_err_and(open) {
        return result;
    }
    // The decline names the gap; it stays the answer when no closed profile is left.
    match bounding_curves(profile) {
        Ok(BoundingCurves::Some(closed)) => certify_planar_regions(&closed, resolution),
        _ => result,
    }
}

/// Certify the regions with the scoped-line or geometric-composite V6 proof route.
/// Example: `certify_planar_regions(&cell, resolution)`.
pub(super) fn certify_planar_regions(
    profile: &SketchProfile,
    resolution: Resolution,
) -> PlanarRegionWorkResult {
    let limit = PlanarProofWorkLimit::CurrentDefault;
    if is_line_only_profile(profile) {
        return build_planar_line_regions_with_work_and_cancel(profile, resolution, limit, || {
            false
        });
    }
    build_planar_regions_with_proof_and_cancel(
        profile,
        resolution,
        limit,
        COMPOSITE_PROOF_VERSION,
        || false,
    )
}

fn is_line_only_profile(profile: &SketchProfile) -> bool {
    profile
        .curves
        .iter()
        .all(|c| matches!(c, ProfileCurve::Line { .. }))
}

/// Build planar regions and enrich unavailable-join or open-profile declines with sketch
/// entity IDs and 2D positions.
pub(crate) fn build_regions_with_context(
    profile: &SketchProfile,
    resolution: Resolution,
) -> Result<PlanarRegionSet, EvaluationFailure> {
    build_planar_regions_raw(profile, resolution)
        .map_err(|failure| enrich_work_failure(profile, failure))
}

/// Convert a `PlanarRegionWorkFailure` into an `EvaluationFailure` naming both sketch
/// curves and their join/gap position when available.
pub(crate) fn enrich_work_failure(
    profile: &SketchProfile,
    failure: PlanarRegionWorkFailure,
) -> EvaluationFailure {
    let root = failure.pair_root_failure().map(|pair| pair.curves);
    let decline = failure.decline().clone();
    if let Some((a, b, msg)) = decline_pair_detail(profile, root, &decline.cause) {
        return Phase::Profile.operation_with_message(Entity::Edges(vec![a.0, b.0]), msg, decline);
    }
    Phase::Profile.operation(Entity::Body, decline)
}

fn decline_pair_detail(
    profile: &SketchProfile,
    root: Option<[ProfileCurveId; 2]>,
    cause: &DeclineCause,
) -> Option<(SketchEntityId, SketchEntityId, String)> {
    match cause {
        DeclineCause::IncompleteCertification { reason } => {
            unavailable_pair_detail(profile, root, reason)
        }
        DeclineCause::OpenProfile { vertex, .. } => {
            let (a, b, pos) = resolve_open_gap(profile, *vertex)?;
            Some((a, b, format_pair_message("profile gap", a, b, Some(pos))))
        }
        _ => None,
    }
}

fn unavailable_pair_detail(
    profile: &SketchProfile,
    root: Option<[ProfileCurveId; 2]>,
    reason: &str,
) -> Option<(SketchEntityId, SketchEntityId, String)> {
    let (curves, pos) = resolve_unavailable_pair(profile, root, reason)?;
    let [a, b] = curves.map(|id| SketchEntityId(id.0));
    Some((
        a,
        b,
        format_pair_message("join pair unavailable", a, b, pos),
    ))
}

fn format_pair_message(
    label: &str,
    first: SketchEntityId,
    second: SketchEntityId,
    position: Option<[f64; 2]>,
) -> String {
    match position {
        Some([x, y]) => {
            format!("{label} between {first:?} and {second:?} at ({x:.6}, {y:.6})")
        }
        None => format!("{label} between {first:?} and {second:?}"),
    }
}

fn resolve_unavailable_pair(
    profile: &SketchProfile,
    root_curves: Option<[ProfileCurveId; 2]>,
    reason: &str,
) -> Option<([ProfileCurveId; 2], Option<[f64; 2]>)> {
    let curves = root_curves.or_else(|| {
        let [a, b] = parse_region_source_pair(reason)?;
        let table = piece_to_curve_table(profile);
        Some([
            *table.get(a.checked_sub(1)?)?,
            *table.get(b.checked_sub(1)?)?,
        ])
    })?;
    let position = pair_position(profile, curves[0], curves[1]);
    Some((curves, position))
}

/// Parse `sources: [RegionSourceId(a), RegionSourceId(b)]` from a certification reason.
fn parse_region_source_pair(reason: &str) -> Option<[usize; 2]> {
    let after = reason.split("RegionSourceId(").skip(1);
    let mut ids = [0usize; 2];
    let mut count = 0usize;
    for chunk in after {
        let digits = chunk.split(')').next()?;
        let parsed = digits.trim().parse::<usize>().ok()?;
        if count < 2 {
            ids[count] = parsed;
            count += 1;
        }
        if count == 2 {
            return Some(ids);
        }
    }
    None
}

/// Mirror `PieceTable` piece assignment order: each curve emits 1..=N 1-based proof pieces.
fn piece_to_curve_table(profile: &SketchProfile) -> Vec<ProfileCurveId> {
    let vertices = vertex_map(profile);
    let mut table = Vec::new();
    for curve in &profile.curves {
        let count = curve_piece_count(curve, &vertices);
        for _ in 0..count {
            table.push(curve.id());
        }
    }
    table
}

fn curve_piece_count(
    curve: &ProfileCurve,
    vertices: &BTreeMap<ProfileVertexId, [f64; 2]>,
) -> usize {
    match curve {
        ProfileCurve::Line { .. } => 1,
        ProfileCurve::Circle { .. }
        | ProfileCurve::Ellipse { .. }
        | ProfileCurve::EllipticArc { .. } => 4,
        ProfileCurve::Arc {
            start,
            end,
            center,
            sense,
            ..
        } => arc_piece_count(vertices, *start, *end, *center, *sense),
        ProfileCurve::Spline { knots, .. } => knots.len().saturating_sub(1).max(1),
    }
}

fn arc_piece_count(
    vertices: &BTreeMap<ProfileVertexId, [f64; 2]>,
    start: ProfileVertexId,
    end: ProfileVertexId,
    center: [f64; 2],
    sense: ArcSense,
) -> usize {
    let (Some(&a), Some(&b)) = (vertices.get(&start), vertices.get(&end)) else {
        return 1;
    };
    let sweep = arc_sweep(a, b, center, sense);
    (sweep / FRAC_PI_2).ceil().max(1.0) as usize
}

fn arc_sweep(a: [f64; 2], b: [f64; 2], center: [f64; 2], sense: ArcSense) -> f64 {
    let ang = |p: [f64; 2]| (p[1] - center[1]).atan2(p[0] - center[0]);
    let raw = match sense {
        ArcSense::CounterClockwise => (ang(b) - ang(a)).rem_euclid(TAU),
        ArcSense::Clockwise => (ang(a) - ang(b)).rem_euclid(TAU),
    };
    if raw <= crate::tolerances::SINGULARITY_TOL {
        TAU
    } else {
        raw
    }
}

fn resolve_open_gap(
    profile: &SketchProfile,
    open_vertex: ProfileVertexId,
) -> Option<(SketchEntityId, SketchEntityId, [f64; 2])> {
    let verts = vertex_map(profile);
    let pos = *verts.get(&open_vertex)?;
    let first = profile
        .curves
        .iter()
        .find(|c| curve_endpoint_ids(c).contains(&open_vertex))?;
    let second = profile
        .curves
        .iter()
        .filter(|c| c.id() != first.id())
        .filter_map(|c| nearest_endpoint_dist(c, &verts, pos).map(|d| (d, c.id())))
        .min_by(|a, b| a.0.total_cmp(&b.0))
        .map_or(first.id(), |(_, id)| id);
    Some((SketchEntityId(first.id().0), SketchEntityId(second.0), pos))
}

fn nearest_endpoint_dist(
    curve: &ProfileCurve,
    verts: &BTreeMap<ProfileVertexId, [f64; 2]>,
    pos: [f64; 2],
) -> Option<f64> {
    let d = curve_endpoint_ids(curve)
        .into_iter()
        .filter_map(|v| verts.get(&v))
        .map(|p| (p[0] - pos[0]).hypot(p[1] - pos[1]))
        .fold(f64::INFINITY, f64::min);
    d.is_finite().then_some(d)
}

fn pair_position(
    profile: &SketchProfile,
    first_id: ProfileCurveId,
    second_id: ProfileCurveId,
) -> Option<[f64; 2]> {
    let verts = vertex_map(profile);
    let first = profile.curves.iter().find(|c| c.id() == first_id)?;
    let second = profile.curves.iter().find(|c| c.id() == second_id)?;
    if first_id != second_id
        && let Some(pos) = shared_endpoint_pos(first, second, &verts)
    {
        return Some(pos);
    }
    let pts_a = curve_sample_points(first, &verts);
    if first_id == second_id {
        return pts_a.first().copied();
    }
    closest_midpoint(&pts_a, &curve_sample_points(second, &verts))
}

fn shared_endpoint_pos(
    first: &ProfileCurve,
    second: &ProfileCurve,
    verts: &BTreeMap<ProfileVertexId, [f64; 2]>,
) -> Option<[f64; 2]> {
    let s_vids = curve_endpoint_ids(second);
    curve_endpoint_ids(first)
        .iter()
        .find(|v| s_vids.contains(v))
        .and_then(|v| verts.get(v).copied())
}

fn closest_midpoint(a_pts: &[[f64; 2]], b_pts: &[[f64; 2]]) -> Option<[f64; 2]> {
    a_pts
        .iter()
        .flat_map(|a| {
            b_pts.iter().map(move |b| {
                (
                    (a[0] - b[0]).hypot(a[1] - b[1]),
                    [(a[0] + b[0]) * 0.5, (a[1] + b[1]) * 0.5],
                )
            })
        })
        .min_by(|x, y| x.0.total_cmp(&y.0))
        .map(|(_, mid)| mid)
}

fn vertex_map(profile: &SketchProfile) -> BTreeMap<ProfileVertexId, [f64; 2]> {
    profile.vertices.iter().map(|v| (v.id, v.point)).collect()
}

fn curve_endpoint_ids(curve: &ProfileCurve) -> Vec<ProfileVertexId> {
    match curve {
        ProfileCurve::Line { start, end, .. }
        | ProfileCurve::Arc { start, end, .. }
        | ProfileCurve::EllipticArc { start, end, .. }
        | ProfileCurve::Spline { start, end, .. } => vec![*start, *end],
        ProfileCurve::Circle { .. } | ProfileCurve::Ellipse { .. } => Vec::new(),
    }
}

fn curve_sample_points(
    curve: &ProfileCurve,
    vertices: &BTreeMap<ProfileVertexId, [f64; 2]>,
) -> Vec<[f64; 2]> {
    match curve {
        ProfileCurve::Circle { center, .. } | ProfileCurve::Ellipse { center, .. } => {
            vec![*center]
        }
        _ => curve_endpoint_ids(curve)
            .into_iter()
            .filter_map(|id| vertices.get(&id).copied())
            .collect(),
    }
}

#[cfg(test)]
#[path = "profile_decline_tests.rs"]
mod tests;
