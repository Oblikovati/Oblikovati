// SPDX-License-Identifier: GPL-2.0-only
//! The number of faces of a cage that follows a surface within a deviation (#4405).
use crate::{
    feature::surfacing_feature::{CageTuple, GridSpacing, grid_cage},
    surfacing::primary_surfaces::NurbsSurfacePatch,
    vec3,
};

type Point = [f64; 3];

/// More faces than this in one direction make a cage that nobody can edit by hand.
const MOST_FACES: usize = 64;
/// The faces across the direction. The deviation is measured on each line between them.
const LINES: usize = 8;
/// The places in each face where the deviation is measured. The middle alone has no deviation when
/// the surface has a turning point there.
const PLACES: [f64; 3] = [0.25, 0.5, 0.75];

/// The numbers of faces along the length and the width of a surface. A direction with a deviation
/// in cm gets the smallest number that keeps it, and the other one keeps its number.
fn spaced_faces(
    patch: &NurbsSurfacePatch,
    (faces, deviation_cm): GridSpacing,
) -> Result<[usize; 2], String> {
    let count = |axis: usize| match deviation_cm[axis] {
        None => Ok(faces[axis]),
        Some(limit) => faces_within(patch, axis, limit),
    };
    Ok([count(0)?, count(1)?])
}

/// A cage of a surface with the number of faces that [`spaced_faces`] gives.
///
/// Example: `let (vertices, faces) = spaced_cage(&patch, ([4, 4], [None, Some(0.1)]))?;`
pub(crate) fn spaced_cage(
    patch: &NurbsSurfacePatch,
    spacing: GridSpacing,
) -> Result<CageTuple, String> {
    grid_cage(patch, spaced_faces(patch, spacing)?)
}

fn faces_within(patch: &NurbsSurfacePatch, axis: usize, limit: f64) -> Result<usize, String> {
    if !(limit > 0.0 && limit.is_finite()) {
        return Err(format!("deviation {limit} cm: expected more than 0"));
    }
    for faces in 1..=MOST_FACES {
        if deviation(patch, axis, faces)? <= limit {
            return Ok(faces);
        }
    }
    Err(format!(
        "deviation {limit} cm: expected a value that {MOST_FACES} faces or less can keep"
    ))
}

/// The largest distance in cm between the surface and the smooth surface of a cage with `faces`
/// along one direction, at the same parameters.
fn deviation(patch: &NurbsSurfacePatch, axis: usize, faces: usize) -> Result<f64, String> {
    let counts = [[faces, LINES], [LINES, faces]][axis];
    let points = grid_cage(patch, counts)?.0;
    let at = |along: usize, across: usize| match axis {
        0 => points[along * (LINES + 1) + across],
        _ => points[across * (faces + 1) + along],
    };
    let of_line = |line: usize| {
        let across = |along: usize| on_line(line, |other| at(along, other));
        let rail: Vec<Point> = (0..=faces).map(across).collect();
        let exact = |along| patch_point(patch, axis, [along, line as f64 / LINES as f64]);
        rail_deviation(&rail, exact)
    };
    Ok((0..=LINES).map(of_line).fold(0.0, f64::max))
}

/// The largest distance between a smooth curve and the exact curve, which takes a share of its
/// length.
fn rail_deviation(rail: &[Point], exact: impl Fn(f64) -> Point) -> f64 {
    let faces = rail.len() - 1;
    let places = (0..faces).flat_map(|face| PLACES.map(|place| (face, place)));
    let distances = places.map(|(face, place)| {
        let share = (face as f64 + place) / faces as f64;
        vec3::dist(exact(share), on_rail(rail, face, place))
    });
    distances.fold(0.0, f64::max)
}

/// The control point of the curve along the direction on one of the lines.
fn on_line(line: usize, at: impl Fn(usize) -> Point) -> Point {
    match line {
        0 | LINES => at(line),
        _ => weighted(
            [(1.0, at(line - 1)), (4.0, at(line)), (1.0, at(line + 1))],
            6.0,
        ),
    }
}

/// The smooth curve of the points at a place in one of its intervals. It ends at the first and at
/// the last point.
fn on_rail(rail: &[Point], interval: usize, t: f64) -> Point {
    let last = rail.len() - 1;
    let beyond = |end: usize, inner: usize| weighted([(2.0, rail[end]), (-1.0, rail[inner])], 1.0);
    let before = if interval == 0 {
        beyond(0, 1)
    } else {
        rail[interval - 1]
    };
    let after = rail.get(interval + 2).copied();
    let after = after.unwrap_or_else(|| beyond(last, last - 1));
    let s = 1.0 - t;
    let near = |t: f64| 3.0 * t * t * t - 6.0 * t * t + 4.0;
    let points = [
        (s * s * s, before),
        (near(t), rail[interval]),
        (near(s), rail[interval + 1]),
        (t * t * t, after),
    ];
    weighted(points, 6.0)
}

fn weighted<const N: usize>(points: [(f64, Point); N], total: f64) -> Point {
    let add = |sum, (weight, point): (f64, Point)| vec3::add(sum, vec3::scale(point, weight));
    vec3::scale(points.into_iter().fold([0.0; 3], add), 1.0 / total)
}

fn patch_point(patch: &NurbsSurfacePatch, axis: usize, [along, across]: [f64; 2]) -> Point {
    let shares = if axis == 0 {
        [along, across]
    } else {
        [across, along]
    };
    let (u, v) = (patch.u_domain(), patch.v_domain());
    let at = |(start, end): (f64, f64), share: f64| start + (end - start) * share;
    patch.eval(at(u, shares[0]), at(v, shares[1]))
}

#[cfg(test)]
#[path = "grid_spacing_tests.rs"]
mod tests;
