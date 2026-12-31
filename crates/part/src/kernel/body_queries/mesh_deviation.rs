// SPDX-License-Identifier: GPL-2.0-only
//! The smallest and the largest distance from the corners of a mesh to a face (#4405).
//!
//! A mesh can have 100,000 corners, and one exact distance needs 0.4 ms. Thus the corners are in a tree
//! of groups. One measured corner limits the distances of the other corners of its group, and the limits
//! close most of them. The other ones are measured, thus the result has no unknown error.

#[path = "mesh_limits.rs"]
mod mesh_limits;
#[path = "mesh_plane.rs"]
pub(crate) mod mesh_plane;
#[path = "mesh_vertices.rs"]
pub(crate) mod mesh_vertices;

use super::{
    deviation_range::{Deviation, DeviationRange, ENOUGH_CM},
    locator_geometry::{is_beyond_border, nearest_place},
};
use crate::{
    kernel::{prism::in_parallel, shape_bounding_box},
    vec3::dist,
};
use martensite_tkbrep::topods::Shape;
use mesh_limits::FaceLimits;

type Vec3 = [f64; 3];

/// The largest number of needles of a comb.
const MOST_NEEDLES: usize = 2000;
/// A corner that is farther than this part of the largest side of the model has no place on the
/// surface.
const REACH: f64 = 0.1;
/// The groups of the corners at the start of the search.
const GROUPS: usize = 256;

/// The deviation of `corners` from `face`. A corner that is beyond a border or too far away does not
/// count; `None` when no corner counts.
pub(crate) fn mesh_deviation(
    corners: &[Vec3],
    face: &Shape,
) -> Result<Option<DeviationRange>, String> {
    let [x0, y0, z0, x1, y1, z1] = shape_bounding_box(face)?;
    let surface = [[x0, y0, z0], [x1, y1, z1]];
    let reach = REACH * largest_side(&[limits_of(corners), limits_of(&surface)]);
    let face = FaceLimits::new(face)?;
    let mut search = MeshSearch {
        face,
        reach,
        best: None,
    };
    let comb = search.comb(corners)?;
    let best = search.run(corners)?;
    Ok(best.map(|best| range_of(best, comb)))
}

fn range_of([least, most]: [Deviation; 2], comb: Vec<Deviation>) -> DeviationRange {
    let sum = comb.iter().map(|it| it.distance).sum::<f64>();
    let mean = sum / comb.len().max(1) as f64;
    DeviationRange {
        least,
        most,
        mean,
        tolerance: ENOUGH_CM,
        comb,
    }
}

/// A corner with the smallest and the largest distance that it can have.
#[derive(Clone, Copy)]
struct Corner {
    at: Vec3,
    limits: [f64; 2],
}

struct MeshSearch<'a> {
    face: FaceLimits<'a>,
    reach: f64,
    best: Option<[Deviation; 2]>,
}

impl MeshSearch<'_> {
    /// Each Nth corner has a needle. Their distances are also the first ones of the search.
    fn comb(&mut self, corners: &[Vec3]) -> Result<Vec<Deviation>, String> {
        let step = corners.len().div_ceil(MOST_NEEDLES).max(1);
        let chosen: Vec<_> = corners.iter().step_by(step).copied().collect();
        let found = self.measure(&chosen)?;
        let count = in_parallel(&found, |it| self.counts(it));
        let counts = count.into_iter().collect::<Result<Vec<_>, _>>()?;
        let comb = found.into_iter().zip(counts).filter(|(_, counts)| *counts);
        let comb: Vec<_> = comb.map(|(it, _)| it).collect();
        comb.iter().for_each(|it| self.keep(*it));
        Ok(comb)
    }

    fn measure(&self, places: &[Vec3]) -> Result<Vec<Deviation>, String> {
        let one = |at: &Vec3| {
            let foot = nearest_place(self.face.face, *at)?;
            Ok(Deviation {
                distance: dist(*at, foot),
                at: *at,
                foot,
            })
        };
        in_parallel(places, one).into_iter().collect()
    }

    fn counts(&self, found: &Deviation) -> Result<bool, String> {
        Ok(
            found.distance <= self.reach
                && !is_beyond_border(self.face.face, found.at, found.foot)?,
        )
    }

    fn keep(&mut self, found: Deviation) {
        let best = self.best.get_or_insert([found; 2]);
        if found.distance < best[0].distance {
            best[0] = found;
        }
        if found.distance > best[1].distance {
            best[1] = found;
        }
    }

    /// Whether the corner can have a better value than the best ones.
    fn is_open(&self, [low, high]: [f64; 2]) -> bool {
        let is_better = |[least, most]: [Deviation; 2]| {
            low < least.distance - ENOUGH_CM || high.min(self.reach) > most.distance + ENOUGH_CM
        };
        low <= self.reach && self.best.is_none_or(is_better)
    }

    fn run(mut self, corners: &[Vec3]) -> Result<Option<[Deviation; 2]>, String> {
        let mut groups = start_groups(corners);
        while !groups.is_empty() {
            let centers: Vec<_> = groups.iter().map(|group| center_of(group)).collect();
            let found = self.measure(&centers)?;
            self.keep_better(&found)?;
            let measured: Vec<_> = groups.into_iter().zip(found).collect();
            let open = in_parallel(&measured, |group| self.still_open(group));
            groups = open.into_iter().flat_map(halves).collect();
        }
        Ok(self.best)
    }

    /// The question for the border is slow, thus only a better value asks it.
    fn keep_better(&mut self, found: &[Deviation]) -> Result<(), String> {
        for it in found {
            let is_better = self.best.is_none_or(|[least, most]| {
                it.distance < least.distance || it.distance > most.distance
            });
            if is_better && self.counts(it)? {
                self.keep(*it);
            }
        }
        Ok(())
    }

    /// The corners of a group that the measured one does not close.
    fn still_open(&self, (group, found): &(Vec<Corner>, Deviation)) -> Vec<Corner> {
        if group.len() < 2 {
            return Vec::new();
        }
        let near = self.face.near(found);
        let others = group.iter().filter(|corner| corner.at != found.at);
        let limited = others.map(|corner| {
            let ([low, high], [least, most]) = (corner.limits, near.of(corner.at));
            Corner {
                at: corner.at,
                limits: [low.max(least), high.min(most)],
            }
        });
        limited
            .filter(|corner| self.is_open(corner.limits))
            .collect()
    }
}

fn start_groups(corners: &[Vec3]) -> Vec<Vec<Corner>> {
    let limits = [0.0, f64::INFINITY];
    let all = corners.iter().map(|at| Corner { at: *at, limits });
    let mut groups = vec![all.collect()];
    while groups.len() < GROUPS.min(corners.len()) {
        groups = groups.into_iter().flat_map(halves).collect();
    }
    groups
}

/// The two halves of a group along its longest side. A group with one corner stays, and an empty one
/// goes.
fn halves(mut group: Vec<Corner>) -> Vec<Vec<Corner>> {
    if group.len() < 2 {
        return if group.is_empty() {
            Vec::new()
        } else {
            vec![group]
        };
    }
    let [low, high] = limits_of(&group.iter().map(|corner| corner.at).collect::<Vec<_>>());
    let side = |axis: &usize| high[*axis] - low[*axis];
    let axis = (0..3)
        .max_by(|a, b| side(a).total_cmp(&side(b)))
        .unwrap_or(0);
    let middle = group.len() / 2;
    group.select_nth_unstable_by(middle, |a, b| a.at[axis].total_cmp(&b.at[axis]));
    let upper = group.split_off(middle);
    vec![group, upper]
}

/// The corner that is nearest to the middle of the group.
fn center_of(group: &[Corner]) -> Vec3 {
    let [low, high] = limits_of(&group.iter().map(|corner| corner.at).collect::<Vec<_>>());
    let middle = std::array::from_fn(|axis| 0.5 * (low[axis] + high[axis]));
    let places = group.iter().map(|corner| corner.at);
    let nearest = places.min_by(|a, b| dist(*a, middle).total_cmp(&dist(*b, middle)));
    nearest.unwrap_or(middle)
}

fn limits_of(places: &[Vec3]) -> [Vec3; 2] {
    let start = [[f64::INFINITY; 3], [f64::NEG_INFINITY; 3]];
    places.iter().fold(start, |[low, high], at| {
        [
            std::array::from_fn(|axis| low[axis].min(at[axis])),
            std::array::from_fn(|axis| high[axis].max(at[axis])),
        ]
    })
}

fn largest_side(boxes: &[[Vec3; 2]]) -> f64 {
    let sides = boxes
        .iter()
        .flat_map(|[low, high]| (0..3).map(move |axis| high[axis] - low[axis]));
    sides.fold(0.0, f64::max)
}
