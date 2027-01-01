// SPDX-License-Identifier: GPL-2.0-only
//! The comb with the curvature of the two surfaces along their shared edges (#4405).

use super::angle_comb::automatic_scale;
use crate::{
    features::wire_continuity::shared::{EdgeStation, SharedEdge},
    vec3::{add, scale},
};

type Vec3 = [f64; 3];
/// A line of a comb, and whether the surfaces pass the check there.
pub(super) type CombLine = (Vec<Vec3>, bool);

/// The places of the comb on each edge.
pub(super) const COMB_PLACES: usize = 100;
/// A smaller curvature in 1/cm is the noise of a flat surface, and it has no needle.
const FLAT: f64 = 1.0e-6; // tol:display

/// A needle for each side at each station, square to the surface and away from its center of
/// curvature, and a line along the ends of the needles. The two combs of a smooth joint are together.
pub(super) fn curvature_comb(
    edges: &[SharedEdge],
    passes: impl Fn(&EdgeStation) -> bool,
) -> Vec<CombLine> {
    let size = automatic_scale(edges, |it| largest_of(it.curvatures));
    if size == 0.0 {
        return Vec::new();
    }
    let combs = edges.iter().flat_map(|edge| {
        [0, 1].map(|side| {
            let stations = edge.stations.iter();
            let ends = stations.map(|it| (it.at, needle_end(it, side, size), passes(it)));
            side_comb(&ends.collect::<Vec<_>>())
        })
    });
    combs.flatten().collect()
}

fn largest_of([a, b]: [f64; 2]) -> f64 {
    match a.abs().max(b.abs()) {
        noise if noise <= FLAT => 0.0,
        curvature => curvature,
    }
}

fn needle_end(station: &EdgeStation, side: usize, size: f64) -> Vec3 {
    let length = -size * station.curvatures[side];
    add(station.at, scale(station.normal, length))
}

/// The needles of one side, then the line along their ends. A flat side has its line on the edge, thus
/// the user sees the step to the other side.
fn side_comb(needles: &[(Vec3, Vec3, bool)]) -> Vec<CombLine> {
    let along = needles.array_windows();
    let along = along.map(|[(_, a, first), (_, b, second)]| (vec![*a, *b], *first && *second));
    let needles = needles.iter().filter(|(at, end, _)| at != end);
    let needles = needles.map(|(at, end, passes)| (vec![*at, *end], *passes));
    needles.chain(along).collect()
}
