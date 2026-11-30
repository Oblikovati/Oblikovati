// SPDX-License-Identifier: GPL-2.0-only
//! Enrich planar-region certification declines with authored sketch entity IDs and positions.
use super::*;
use martensite_tkbo::profile_extrusion::{
    ArcSense, DeclineCause, PlanarProofWorkLimit, PlanarRegionSet, PlanarRegionWorkFailure,
    ProfileCurve, ProfileCurveId, ProfileVertexId, Resolution, SketchProfile,
    build_planar_regions_with_work,
};
use oblikovati_model::sketch::SketchEntityId;
use std::collections::BTreeMap;
use std::f64::consts::{FRAC_PI_2, TAU};

/// Build planar regions and enrich unavailable-join or open-profile declines with sketch
/// entity IDs and 2D positions.
pub(crate) fn build_regions_with_context(
    profile: &SketchProfile,
    resolution: Resolution,
) -> Result<PlanarRegionSet, EvaluationFailure> {
    build_planar_regions_with_work(profile, resolution, PlanarProofWorkLimit::CurrentDefault)
        .map_err(|failure| enrich_work_failure(profile, failure))
}

/// Convert a `PlanarRegionWorkFailure` into an `EvaluationFailure` naming both sketch
/// curves and their join/gap position when available.
pub(crate) fn enrich_work_failure(
    profile: &SketchProfile,
    failure: PlanarRegionWorkFailure,
) -> EvaluationFailure {
    let root_curves = failure.pair_root_failure().map(|pair| pair.curves);
    let decline = failure.decline().clone();
    match &decline.cause {
        DeclineCause::IncompleteCertification { reason } => {
            if let Some((curves, position)) = resolve_unavailable_pair(profile, root_curves, reason)
            {
                let [first, second] = curves.map(|id| SketchEntityId(id.0));
                let message = format_pair_message("join pair unavailable", first, second, position);
                return Phase::Profile.operation_with_message(
                    Entity::Edges(vec![first.0, second.0]),
                    message,
                    decline,
                );
            }
        }
        DeclineCause::OpenProfile { vertex, .. } => {
            if let Some((first, second, position)) = resolve_open_gap(profile, *vertex) {
                let message = format_pair_message("profile gap", first, second, Some(position));
                return Phase::Profile.operation_with_message(
                    Entity::Edges(vec![first.0, second.0]),
                    message,
                    decline,
                );
            }
        }
        _ => {}
    }
    Phase::Profile.operation(Entity::Body, decline)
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
        ProfileCurve::Circle { .. } | ProfileCurve::Ellipse { .. } => 4,
        ProfileCurve::Arc {
            start,
            end,
            center,
            sense,
            ..
        } => {
            let (Some(&a), Some(&b)) = (vertices.get(start), vertices.get(end)) else {
                return 1;
            };
            let start_angle = (a[1] - center[1]).atan2(a[0] - center[0]);
            let end_angle = (b[1] - center[1]).atan2(b[0] - center[0]);
            let mut sweep = match sense {
                ArcSense::CounterClockwise => (end_angle - start_angle).rem_euclid(TAU),
                ArcSense::Clockwise => (start_angle - end_angle).rem_euclid(TAU),
            };
            if sweep <= 1e-12 {
                sweep = TAU;
            }
            (sweep / FRAC_PI_2).ceil().max(1.0) as usize
        }
        ProfileCurve::EllipticArc { .. } => 4,
        ProfileCurve::Spline { knots, .. } => knots.len().saturating_sub(1).max(1),
    }
}

fn resolve_open_gap(
    profile: &SketchProfile,
    open_vertex: ProfileVertexId,
) -> Option<(SketchEntityId, SketchEntityId, [f64; 2])> {
    let vertices = vertex_map(profile);
    let open_pos = *vertices.get(&open_vertex)?;
    let first_curve = profile
        .curves
        .iter()
        .find(|curve| curve_endpoint_ids(curve).contains(&open_vertex))?;
    let mut best: Option<(f64, ProfileCurveId)> = None;
    for curve in &profile.curves {
        if curve.id() == first_curve.id() {
            continue;
        }
        for vid in curve_endpoint_ids(curve) {
            let Some(&pt) = vertices.get(&vid) else {
                continue;
            };
            let dist = (pt[0] - open_pos[0]).hypot(pt[1] - open_pos[1]);
            if best.is_none_or(|(best_d, _)| dist < best_d) {
                best = Some((dist, curve.id()));
            }
        }
    }
    let second_id = best.map_or(first_curve.id(), |(_, id)| id);
    Some((
        SketchEntityId(first_curve.id().0),
        SketchEntityId(second_id.0),
        open_pos,
    ))
}

fn pair_position(
    profile: &SketchProfile,
    first_id: ProfileCurveId,
    second_id: ProfileCurveId,
) -> Option<[f64; 2]> {
    let vertices = vertex_map(profile);
    let first = profile.curves.iter().find(|c| c.id() == first_id)?;
    let second = profile.curves.iter().find(|c| c.id() == second_id)?;
    let first_vids = curve_endpoint_ids(first);
    let second_vids = curve_endpoint_ids(second);
    if first_id != second_id {
        for vid in &first_vids {
            if second_vids.contains(vid)
                && let Some(&pos) = vertices.get(vid)
            {
                return Some(pos);
            }
        }
    }
    let first_pts = curve_sample_points(first, &vertices);
    let second_pts = curve_sample_points(second, &vertices);
    if first_id == second_id {
        return first_pts.first().copied();
    }
    let mut closest: Option<(f64, [f64; 2])> = None;
    for a in &first_pts {
        for b in &second_pts {
            let dist = (a[0] - b[0]).hypot(a[1] - b[1]);
            let mid = [(a[0] + b[0]) * 0.5, (a[1] + b[1]) * 0.5];
            if closest.is_none_or(|(best_d, _)| dist < best_d) {
                closest = Some((dist, mid));
            }
        }
    }
    closest.map(|(_, mid)| mid)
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
mod tests {
    use super::*;
    use martensite_tkbo::profile_extrusion::{ProfilePlane, ProfileVertex};

    #[test]
    fn pair_unavailable_reason_resolves_sketch_entity_ids_and_join_position() {
        let profile = SketchProfile {
            plane: ProfilePlane::world_xy(),
            vertices: vec![
                ProfileVertex {
                    id: ProfileVertexId(1),
                    point: [0.275, -2.2205024],
                },
                ProfileVertex {
                    id: ProfileVertexId(2),
                    point: [1.85, 0.6],
                },
                ProfileVertex {
                    id: ProfileVertexId(3),
                    point: [-0.275, -2.2205024],
                },
            ],
            curves: vec![
                ProfileCurve::Arc {
                    id: ProfileCurveId(41),
                    start: ProfileVertexId(1),
                    end: ProfileVertexId(2),
                    center: [1.85, -1.25],
                    sense: ArcSense::CounterClockwise,
                },
                ProfileCurve::Line {
                    id: ProfileCurveId(42),
                    start: ProfileVertexId(3),
                    end: ProfileVertexId(1),
                },
            ],
        };
        // Arc 41 sweeps 238.36 deg -> 3 quarter-turn pieces (RegionSourceId 1..=3); Line 42 is piece 4.
        let reason = "Joins: PairUnavailable { sources: [RegionSourceId(1), RegionSourceId(4)] }";
        let (curves, position) = resolve_unavailable_pair(&profile, None, reason)
            .expect("should map RegionSourceId pair back to sketch entity IDs");
        assert_eq!(curves, [ProfileCurveId(41), ProfileCurveId(42)]);
        assert_eq!(position, Some([0.275, -2.2205024]));
        let msg = format_pair_message(
            "join pair unavailable",
            SketchEntityId(curves[0].0),
            SketchEntityId(curves[1].0),
            position,
        );
        assert!(msg.contains("SketchEntityId(41)") && msg.contains("SketchEntityId(42)"));
        assert!(msg.contains("0.275000, -2.220502"));
    }
}
