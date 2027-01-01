// SPDX-License-Identifier: GPL-2.0-only
//! The curves on a face where a value is zero, such as a horizon or a constant curvature (#4405).
//!
//! A grid on the parameters finds the sides where the sign changes, and a search finds the exact
//! place on each side. Thus each point of a curve is exact, and only the lines between them are not.

use super::face_region::FaceRegion;
use crate::{
    tolerances::{CONFUSION_TOL, SINGULARITY_TOL},
    vec3::dist,
};
use std::collections::{BTreeMap, BTreeSet};

type Uv = [f64; 2];

/// A side of a cell: the column and the row of its start, and whether it goes along `v`.
type Side = (usize, usize, bool);

/// The grid stops this part of the range before a border. A pole of a sphere has no tangent plane, and
/// without this distance a curve would stop one cell before the pole.
const EDGE: f64 = 1.0e-6; // tol:parametric — part of the range
/// The lines of the grid are this part of a cell before the equal parts of the range. A curve on the
/// middle of a symmetric surface would else be on a line of the grid, where the signs are noise.
const SHIFT: f64 = 0.382;
/// Values below this one in all corners of a cell have only the signs of their rounding errors.
const NOISE: f64 = SINGULARITY_TOL;
/// A value that is still larger than this part of the values at the two ends is a jump and not a zero.
/// Near a pole the rounding errors are also a part of the small values there.
const JUMP: f64 = 0.01;
/// The steps of one search. Each second step halves the part of the side.
const STEPS: usize = 100;

/// The value at a place; `None` where the surface has no value.
pub(crate) type ValueAt<'a> = &'a dyn Fn(Uv) -> Result<Option<f64>, String>;

struct ContourGrid<'a> {
    region: &'a FaceRegion,
    divisions: usize,
    value: ValueAt<'a>,
    /// The values at the corners of the cells, row by row.
    corners: Vec<Option<f64>>,
    crossings: BTreeMap<Side, Option<Uv>>,
}

/// The paths on `region` where `value` is zero, from a grid with `divisions` cells along each side.
/// The paths do not stop at the borders of the face: see [`FaceRegion::inside`].
///
/// # Example
/// `let paths = zero_contours(&region, 64, &|uv| Ok(Some(region.place(uv)?[2])))?;`
pub(crate) fn zero_contours(
    region: &FaceRegion,
    divisions: usize,
    value: ValueAt<'_>,
) -> Result<Vec<Vec<Uv>>, String> {
    let mut grid = ContourGrid::new(region, divisions, value)?;
    let links = grid.links()?;
    let mut paths = grid.paths(&links);
    // A plane that is seen from its side is zero everywhere, and it has no curve.
    if grid.corners.iter().flatten().any(|it| it.abs() > NOISE) {
        paths.extend(border_paths(region, divisions, value)?);
    }
    Ok(paths)
}

/// The sides of the range on which the value is zero everywhere, such as the seam of a sphere or the
/// middle of a symmetric part. The signs beside such a side do not show it. A seam counts one time.
fn border_paths(
    region: &FaceRegion,
    divisions: usize,
    value: ValueAt<'_>,
) -> Result<Vec<Vec<Uv>>, String> {
    let mut paths: Vec<Vec<Uv>> = Vec::new();
    for side in [[0, 0], [0, 1], [1, 0], [1, 1]] {
        let path = side_path(region, divisions, side);
        if is_zero_along(&path, value)? && !has_same_place(region, &paths, path[divisions / 2])? {
            paths.push(path);
        }
    }
    Ok(paths)
}

/// The places along the first or the last line (`end`) of the parameter `axis`.
fn side_path(region: &FaceRegion, divisions: usize, [axis, end]: [usize; 2]) -> Vec<Uv> {
    let place = |index: usize| {
        let along = (index as f64 / divisions as f64).clamp(EDGE, 1.0 - EDGE);
        let across = end as f64;
        region.at_parts(if axis == 0 {
            [across, along]
        } else {
            [along, across]
        })
    };
    (0..=divisions).map(place).collect()
}

fn is_zero_along(path: &[Uv], value: ValueAt<'_>) -> Result<bool, String> {
    for uv in path {
        if value(*uv)?.is_none_or(|found| found.abs() > NOISE) {
            return Ok(false);
        }
    }
    Ok(true)
}

/// Whether one of the `paths` has its middle at the place `uv`.
fn has_same_place(region: &FaceRegion, paths: &[Vec<Uv>], uv: Uv) -> Result<bool, String> {
    let at = region.place(uv)?;
    for path in paths {
        if dist(region.place(path[path.len() / 2])?, at) <= CONFUSION_TOL {
            return Ok(true);
        }
    }
    Ok(false)
}

impl<'a> ContourGrid<'a> {
    fn new(region: &'a FaceRegion, divisions: usize, value: ValueAt<'a>) -> Result<Self, String> {
        let mut grid = Self {
            region,
            divisions,
            value,
            corners: Vec::new(),
            crossings: BTreeMap::new(),
        };
        for row in 0..=divisions {
            for column in 0..=divisions {
                let found = value(grid.corner(column, row))?;
                grid.corners.push(found.filter(|it| it.is_finite()));
            }
        }
        Ok(grid)
    }

    fn corner(&self, column: usize, row: usize) -> Uv {
        let part = |index: usize| {
            let shift = if index < self.divisions { SHIFT } else { 0.0 };
            ((index as f64 - shift) / self.divisions as f64).clamp(EDGE, 1.0 - EDGE)
        };
        self.region.at_parts([part(column), part(row)])
    }

    fn corner_value(&self, column: usize, row: usize) -> Option<f64> {
        self.corners[row * (self.divisions + 1) + column]
    }

    /// The sides that each curve crosses one after the other.
    fn links(&mut self) -> Result<Vec<[Side; 2]>, String> {
        let mut links = Vec::new();
        for row in 0..self.divisions {
            for column in 0..self.divisions {
                links.extend(self.cell_links(column, row)?);
            }
        }
        Ok(links)
    }

    /// The sides of a cell, each with whether the value at its start is not below zero.
    fn signs(&self, column: usize, row: usize) -> Option<[(Side, bool); 4]> {
        let value = |u: usize, v: usize| self.corner_value(column + u, row + v);
        let sides = [
            ((column, row, false), value(0, 0)?),
            ((column + 1, row, true), value(1, 0)?),
            ((column, row + 1, false), value(1, 1)?),
            ((column, row, true), value(0, 1)?),
        ];
        let is_known = sides.iter().any(|(_, value)| value.abs() > NOISE);
        is_known.then(|| sides.map(|(side, value)| (side, value >= 0.0)))
    }

    fn cell_links(&mut self, column: usize, row: usize) -> Result<Vec<[Side; 2]>, String> {
        let Some(sides) = self.signs(column, row) else {
            return Ok(Vec::new());
        };
        let mut crossed = Vec::new();
        for (at, (side, sign)) in sides.into_iter().enumerate() {
            if sign != sides[(at + 1) % 4].1 && self.crossing(side)?.is_some() {
                crossed.push(side);
            }
        }
        Ok(match crossed[..] {
            [from, to] => vec![[from, to]],
            // The corners with the sign of the middle are connected through it.
            [bottom, right, top, left] => match self.middle_sign(column, row)? == sides[0].1 {
                true => vec![[bottom, right], [top, left]],
                false => vec![[left, bottom], [right, top]],
            },
            _ => Vec::new(),
        })
    }

    fn middle_sign(&self, column: usize, row: usize) -> Result<bool, String> {
        let ends = [self.corner(column, row), self.corner(column + 1, row + 1)];
        let value = (self.value)(between(ends, 0.5))?;
        Ok(value.unwrap_or_default() >= 0.0)
    }

    fn crossing(&mut self, side: Side) -> Result<Option<Uv>, String> {
        if let Some(found) = self.crossings.get(&side) {
            return Ok(*found);
        }
        let (column, row, is_along_v) = side;
        let end = (
            column + usize::from(!is_along_v),
            row + usize::from(is_along_v),
        );
        let ends = [self.corner(column, row), self.corner(end.0, end.1)];
        let values = self
            .corner_value(column, row)
            .zip(self.corner_value(end.0, end.1));
        let found = match values {
            Some((a, b)) => root(self.value, ends, [a, b])?,
            None => None,
        };
        self.crossings.insert(side, found);
        Ok(found)
    }

    fn paths(&self, links: &[[Side; 2]]) -> Vec<Vec<Uv>> {
        let mut beside: BTreeMap<Side, Vec<Side>> = BTreeMap::new();
        for [from, to] in links {
            beside.entry(*from).or_default().push(*to);
            beside.entry(*to).or_default().push(*from);
        }
        // An open curve starts at its end. After these, only closed curves are left.
        let (ends, others): (Vec<_>, Vec<_>) = beside
            .keys()
            .copied()
            .partition(|side| beside[side].len() == 1);
        let (mut seen, mut paths) = (BTreeSet::new(), Vec::new());
        for start in ends.into_iter().chain(others) {
            let path = chain_from(start, &beside, &mut seen);
            let places = path.iter().filter_map(|side| self.crossings[side]);
            paths.push(places.collect::<Vec<_>>());
        }
        paths.retain(|path| path.len() > 1);
        paths
    }
}

fn between([from, to]: [Uv; 2], part: f64) -> Uv {
    [0, 1].map(|axis| from[axis] + part * (to[axis] - from[axis]))
}

/// A search for a zero between two parts of a side, where the values have different signs.
struct RootSearch {
    parts: [f64; 2],
    values: [f64; 2],
}

impl RootSearch {
    /// The part whose value is nearer to zero, and the value.
    fn best(&self) -> (f64, f64) {
        let nearer = usize::from(self.values[1].abs() < self.values[0].abs());
        (self.parts[nearer], self.values[nearer])
    }

    /// The next part: in turn the zero of the line through the two values, and the middle.
    fn next(&self, step: usize) -> f64 {
        let [low, high] = self.parts;
        match step % 2 {
            0 => low - self.values[0] * (high - low) / (self.values[1] - self.values[0]),
            _ => 0.5 * (low + high),
        }
    }

    fn take(&mut self, part: f64, value: f64) {
        let side = usize::from((value >= 0.0) != (self.values[0] >= 0.0));
        (self.parts[side], self.values[side]) = (part, value);
    }
}

/// The zero between two places with different signs. The sign also changes where the value jumps at a
/// knot, and there is no zero.
fn root(value: ValueAt<'_>, ends: [Uv; 2], values: [f64; 2]) -> Result<Option<Uv>, String> {
    let largest = values[0].abs().max(values[1].abs());
    let mut search = RootSearch {
        parts: [0.0, 1.0],
        values,
    };
    for step in 0..STEPS {
        let width = search.parts[1] - search.parts[0];
        if search.best().1.abs() <= SINGULARITY_TOL * largest || width <= SINGULARITY_TOL {
            break;
        }
        let part = search.next(step);
        let Some(found) = value(between(ends, part))? else {
            return Ok(None);
        };
        search.take(part, found);
    }
    let (part, left) = search.best();
    Ok((left.abs() <= JUMP * largest).then(|| between(ends, part)))
}

fn chain_from(
    start: Side,
    beside: &BTreeMap<Side, Vec<Side>>,
    seen: &mut BTreeSet<Side>,
) -> Vec<Side> {
    let mut path = Vec::new();
    let mut next = Some(start).filter(|side| !seen.contains(side));
    while let Some(side) = next {
        seen.insert(side);
        path.push(side);
        next = beside[&side].iter().copied().find(|it| !seen.contains(it));
    }
    let is_closed = path.len() > 2
        && path
            .last()
            .is_some_and(|last| beside[last].contains(&start));
    path.extend(is_closed.then_some(start));
    path
}

#[cfg(test)]
#[path = "zero_contour_tests.rs"]
mod tests;
