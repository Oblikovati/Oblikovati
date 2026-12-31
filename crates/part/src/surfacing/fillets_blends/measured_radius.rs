// SPDX-License-Identifier: GPL-2.0-only
//! The radius that a surface fillet has on its result, at positions along its length (#4405).

use super::super::{primary_surfaces::NurbsSurfacePatch, tool_contract::ContinuityOrder};
use super::fillet_solver::section_apex;
use super::surface_fillet::{SurfaceFilletMode, SurfaceFilletSpec, build_surface_fillet};
use crate::vec3;

/// The number of parts of the edge for the measurement of its length.
const PARTS: usize = 128;

/// The position (0 to 1 of the length) and the measured radius in cm at each station of the
/// radius law. A fillet without circular sections has no radius, thus it gives `None`.
///
/// # Example
/// `let stations = measured_radius_stations(&spec).expect("a circular fillet");`
pub fn measured_radius_stations(spec: &SurfaceFilletSpec) -> Option<Vec<(f64, f64)>> {
    let is_circular = matches!(
        spec.mode,
        SurfaceFilletMode::Circular | SurfaceFilletMode::Chordal
    );
    if !is_circular || spec.continuity != ContinuityOrder::G1Tangent {
        return None;
    }
    let result = build_surface_fillet(spec).ok()?;
    let law = spec.radius_law.as_ref();
    let positions = law.map_or_else(|| vec![0.0, 1.0], |law| law.positions());
    radii_at(&result, &positions)
}

fn radii_at(fillet: &NurbsSurfacePatch, positions: &[f64]) -> Option<Vec<(f64, f64)>> {
    let (first, last) = fillet.u_domain();
    let at = |part: f64| first + part * (last - first);
    let places: Vec<f64> = (0..=PARTS).map(|i| i as f64 / PARTS as f64).collect();
    let edge: Option<Vec<_>> = places
        .iter()
        .map(|part| section_edge(fillet, at(*part)))
        .collect();
    let lengths = length_fractions(&edge?);
    let radius = |position: &f64| {
        let place = at(interpolate(&lengths, &places, *position));
        Some((*position, section_circle(fillet, place)?.1))
    };
    positions.iter().map(radius).collect()
}

/// The part of the length of a polyline that is before each of its points.
pub(super) fn length_fractions(points: &[[f64; 3]]) -> Vec<f64> {
    let mut lengths = vec![0.0];
    for pair in points.windows(2) {
        lengths.push(lengths[lengths.len() - 1] + vec3::dist(pair[0], pair[1]));
    }
    let total = lengths[lengths.len() - 1];
    lengths.iter().map(|length| length / total).collect()
}

/// The value of the piecewise linear function `to(from)` at `at`; `from` increases.
pub(super) fn interpolate(from: &[f64], to: &[f64], at: f64) -> f64 {
    let after = from.partition_point(|value| *value < at);
    let after = after.clamp(1, from.len() - 1);
    let (x0, x1) = (from[after - 1], from[after]);
    let part = ((at - x0) / (x1 - x0)).clamp(0.0, 1.0);
    to[after - 1] + part * (to[after] - to[after - 1])
}

/// The place of the edge without the fillet.
fn section_edge(fillet: &NurbsSurfacePatch, u: f64) -> Option<[f64; 3]> {
    let (center, _) = section_circle(fillet, u)?;
    let (first, last) = fillet.v_domain();
    let ends = [first, last].map(|v| fillet.eval(u, v));
    Some(section_apex(center, ends[0], ends[1]))
}

/// The center and the radius of the circle through the start, the middle, and the end of a section.
pub(super) fn section_circle(fillet: &NurbsSurfacePatch, u: f64) -> Option<([f64; 3], f64)> {
    let (first, last) = fillet.v_domain();
    let start = fillet.eval(u, first);
    let middle = vec3::sub(fillet.eval(u, 0.5 * (first + last)), start);
    let end = vec3::sub(fillet.eval(u, last), start);
    let normal = vec3::cross(middle, end);
    let double_square = 2.0 * vec3::norm_sq(normal);
    if double_square <= 0.0 {
        return None;
    }
    let along_middle = vec3::scale(vec3::cross(end, normal), vec3::norm_sq(middle));
    let along_end = vec3::scale(vec3::cross(normal, middle), vec3::norm_sq(end));
    let to_center = vec3::scale(vec3::add(along_middle, along_end), 1.0 / double_square);
    Some((vec3::add(start, to_center), vec3::norm(to_center)))
}
