// SPDX-License-Identifier: GPL-2.0-only
//! Places at equal lengths along an edge (#4405).

use super::{
    bezier_pieces::edge_pieces,
    differential::edge_curve_and_range,
    locator_geometry::{edge_part_near, edge_place},
};
use crate::{
    tolerances::SINGULARITY_TOL,
    vec3::{dist, normalize},
};
use martensite_tkbrep::topods::Shape;
use martensite_tkg3d::adaptor3d::Adaptor3dCurve;

type Vec3 = [f64; 3];
/// The place at a part (0 to 1) of the range of a curve.
type PlaceAt<'a> = dyn Fn(f64) -> Result<Vec3, String> + 'a;

/// The chords that measure the length of an edge. Their sum is shorter than an arc of a full turn by
/// less than one part in 100 000.
const CHORDS: usize = 512;

/// A place of an edge, and the unit direction of its curve there.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct EdgeStation {
    pub(crate) at: Vec3,
    pub(crate) along: Vec3,
}

/// `count` places at equal lengths in the part `range` (0 to 1) of the length of an edge, with its two
/// ends. A `guide` limits them to the part of the edge beside its own two ends.
pub(crate) fn edge_stations(
    edge: &Shape,
    range: [f64; 2],
    count: usize,
    guide: Option<&Shape>,
) -> Result<Vec<EdgeStation>, String> {
    let (lengths, _) = lengths_to(&|part| edge_place(edge, part))?;
    let [low, high] = guide.map_or(Ok([0.0, 1.0]), |guide| beside(edge, guide, &lengths))?;
    let [start, end] = range.map(|part| low + (high - low) * part);
    let last = count.saturating_sub(1).max(1) as f64;
    let part = |index: usize| start + (end - start) * index as f64 / last;
    (0..count)
        .map(|index| station(edge, parameter_at(&lengths, part(index))))
        .collect()
}

/// How a check divides an edge.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Spacing {
    /// The number of places on the full edge.
    Count(usize),
    /// The number of places on each span of the spline.
    PerSpan(usize),
    /// The largest length in cm between two places.
    Length(f64),
}

/// The most places on one edge, thus a small length cannot stop the application.
const MOST_STATIONS: usize = 5000;

/// The parts (0 to 1) of the parameter range of an edge where a check measures.
pub(crate) fn station_parts(edge: &Shape, spacing: Spacing) -> Result<Vec<f64>, String> {
    let spans = match spacing {
        Spacing::PerSpan(_) => edge_pieces(edge, [0.0, 1.0])?.len(),
        _ => 1,
    };
    parts_along(&|part| edge_place(edge, part), spans, spacing)
}

/// As [`station_parts`], for a curve of `spans` spans that has `place` at each part of its range.
pub(super) fn parts_along(
    place: &PlaceAt<'_>,
    spans: usize,
    spacing: Spacing,
) -> Result<Vec<f64>, String> {
    let equal = |count: usize| {
        let count = count.clamp(2, MOST_STATIONS);
        (0..count).map(move |index| index as f64 / (count - 1) as f64)
    };
    let length = match spacing {
        Spacing::Count(count) => return Ok(equal(count).collect()),
        Spacing::PerSpan(count) => return Ok(equal(spans * count).collect()),
        Spacing::Length(length) => length,
    };
    let (lengths, full) = lengths_to(place)?;
    let steps = (full / length).ceil() as usize;
    Ok(equal(steps + 1)
        .map(|part| parameter_at(&lengths, part))
        .collect())
}

/// The part of the full length at each of the equal steps of the parameter, and that length in cm.
fn lengths_to(place: &PlaceAt<'_>) -> Result<(Vec<f64>, f64), String> {
    let mut sums = vec![0.0];
    let mut from = place(0.0)?;
    for step in 1..=CHORDS {
        let to = place(step as f64 / CHORDS as f64)?;
        sums.push(sums[step - 1] + dist(from, to));
        from = to;
    }
    let full = sums[CHORDS];
    if full <= SINGULARITY_TOL {
        return Err(format!("edge of length {full} cm: expected a length"));
    }
    Ok((sums.iter().map(|sum| sum / full).collect(), full))
}

fn parameter_at(lengths: &[f64], part: f64) -> f64 {
    let after = lengths.partition_point(|it| *it < part).clamp(1, CHORDS);
    let [low, high] = [lengths[after - 1], lengths[after]];
    let inside = (part - low) / (high - low).max(SINGULARITY_TOL);
    (after as f64 - 1.0 + inside.clamp(0.0, 1.0)) / CHORDS as f64
}

fn length_at(lengths: &[f64], parameter: f64) -> f64 {
    let step = parameter * CHORDS as f64;
    let before = (step.floor() as usize).min(CHORDS - 1);
    let [low, high] = [lengths[before], lengths[before + 1]];
    low + (high - low) * (step - before as f64)
}

/// The part of the length of `edge` between the places that are nearest to the ends of `guide`.
fn beside(edge: &Shape, guide: &Shape, lengths: &[f64]) -> Result<[f64; 2], String> {
    let mut parts = [0.0; 2];
    for (part, end) in parts.iter_mut().zip([0.0, 1.0]) {
        let near = edge_part_near(edge, edge_place(guide, end)?)?;
        *part = length_at(lengths, near);
    }
    let [a, b] = parts;
    if (b - a).abs() <= SINGULARITY_TOL {
        return Err("the guide curve is beside no part of the border".into());
    }
    Ok([a.min(b), a.max(b)])
}

fn station(edge: &Shape, part: f64) -> Result<EdgeStation, String> {
    let (curve, start, end) = edge_curve_and_range(edge)?;
    let (at, along) = curve
        .d1(start + (end - start) * part)
        .map_err(|cause| cause.to_string())?;
    let along = normalize([along.x(), along.y(), along.z()], SINGULARITY_TOL);
    Ok(EdgeStation {
        at: [at.x(), at.y(), at.z()],
        along: along.ok_or_else(|| format!("edge at the part {part}: expected a direction"))?,
    })
}
