// SPDX-License-Identifier: GPL-2.0-only
//! Places at equal lengths along an edge (#4405).

use super::{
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
    let lengths = lengths_to(edge)?;
    let [low, high] = guide.map_or(Ok([0.0, 1.0]), |guide| beside(edge, guide, &lengths))?;
    let [start, end] = range.map(|part| low + (high - low) * part);
    let last = count.saturating_sub(1).max(1) as f64;
    let part = |index: usize| start + (end - start) * index as f64 / last;
    (0..count)
        .map(|index| station(edge, parameter_at(&lengths, part(index))))
        .collect()
}

/// The part of the full length at each of the equal steps of the parameter.
fn lengths_to(edge: &Shape) -> Result<Vec<f64>, String> {
    let mut sums = vec![0.0];
    let mut from = edge_place(edge, 0.0)?;
    for step in 1..=CHORDS {
        let to = edge_place(edge, step as f64 / CHORDS as f64)?;
        sums.push(sums[step - 1] + dist(from, to));
        from = to;
    }
    let full = sums[CHORDS];
    if full <= SINGULARITY_TOL {
        return Err(format!("edge of length {full} cm: expected a length"));
    }
    Ok(sums.iter().map(|sum| sum / full).collect())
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
