// SPDX-License-Identifier: GPL-2.0-only
//! The curves of a profile without exact copies. Two bodies with the same contour give each curve of
//! their section two times, and a copy bounds nothing more than its original (#4405). Curves that are
//! only partly the same are for the split arrangement.
use martensite_tkbo::profile_extrusion::{ArcSense, ProfileCurve, ProfileVertexId, SketchProfile};
use std::{
    borrow::Cow,
    collections::{BTreeMap, BTreeSet},
};

/// The exact numbers of a curve. Equal shapes have equal numbers.
type Shape = (u8, Vec<u64>);

/// The profile with the first one of equal curves.
/// Example: `let profile = distinct_curves(&profile);`.
pub(super) fn distinct_curves(profile: &SketchProfile) -> Cow<'_, SketchProfile> {
    let places: BTreeMap<_, _> = profile.vertices.iter().map(|v| (v.id, v.point)).collect();
    let mut known = BTreeSet::new();
    let mut is_new =
        |curve: &&ProfileCurve| shape_of(curve, &places).is_none_or(|shape| known.insert(shape));
    let curves: Vec<_> = profile.curves.iter().filter(&mut is_new).cloned().collect();
    if curves.len() == profile.curves.len() {
        return Cow::Borrowed(profile);
    }
    Cow::Owned(with_curves(profile, curves))
}

/// The profile with `curves` only, and with the vertices at their ends.
/// Example: `with_curves(&profile, closed)`.
pub(super) fn with_curves(profile: &SketchProfile, curves: Vec<ProfileCurve>) -> SketchProfile {
    let ends: BTreeSet<_> = curves
        .iter()
        .filter_map(ProfileCurve::ends)
        .flatten()
        .collect();
    let mut vertices = profile.vertices.clone();
    vertices.retain(|vertex| ends.contains(&vertex.id));
    SketchProfile {
        plane: profile.plane,
        vertices,
        curves,
    }
}

/// The direction of a line or an arc has no effect on the shape. A curve with an unknown vertex has no
/// shape; the certificate tells its cause.
fn shape_of(curve: &ProfileCurve, places: &BTreeMap<ProfileVertexId, [f64; 2]>) -> Option<Shape> {
    let ends = match curve.ends() {
        Some([start, end]) => vec![*places.get(&start)?, *places.get(&end)?],
        None => Vec::new(),
    };
    Some(match curve {
        ProfileCurve::Line { .. } => (0, sorted(ends.into_iter().map(|at| bits(&at)).collect())),
        ProfileCurve::Arc { center, sense, .. } => (1, arc_bits(ends, *sense, center)),
        ProfileCurve::Circle { center, radius, .. } => (2, bits(&[center[0], center[1], *radius])),
        ProfileCurve::Ellipse { .. } => (3, ellipse_bits(curve)?),
        ProfileCurve::EllipticArc { .. } => return None,
        ProfileCurve::Spline { .. } => (4, spline_bits(curve, &ends)?),
    })
}

fn sorted(mut ends: Vec<Vec<u64>>) -> Vec<u64> {
    ends.sort();
    ends.concat()
}

fn arc_bits(mut ends: Vec<[f64; 2]>, sense: ArcSense, center: &[f64; 2]) -> Vec<u64> {
    if matches!(sense, ArcSense::Clockwise) {
        ends.reverse();
    }
    ends.push(*center);
    bits(&ends.concat())
}

fn ellipse_bits(curve: &ProfileCurve) -> Option<Vec<u64>> {
    let ProfileCurve::Ellipse {
        center,
        major_axis,
        minor_radius,
        ..
    } = curve
    else {
        return None;
    };
    Some(bits(
        &[center.as_slice(), major_axis, &[*minor_radius]].concat(),
    ))
}

fn spline_bits(curve: &ProfileCurve, ends: &[[f64; 2]]) -> Option<Vec<u64>> {
    let ProfileCurve::Spline {
        degree,
        poles,
        weights,
        knots,
        ..
    } = curve
    else {
        return None;
    };
    let mut all = vec![u64::from(*degree), poles.len() as u64];
    all.extend(bits(&[ends, poles].concat().concat()));
    all.extend(bits(knots));
    all.extend(bits(weights.as_deref().unwrap_or_default()));
    Some(all)
}

/// Negative zero and zero are one place.
fn bits(values: &[f64]) -> Vec<u64> {
    values.iter().map(|value| (value + 0.0).to_bits()).collect()
}

#[cfg(test)]
#[path = "distinct_curves_tests.rs"]
mod tests;
