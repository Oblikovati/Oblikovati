// SPDX-License-Identifier: GPL-2.0-only
//! The places of a surface that a colored map evaluates (#4405).
//!
//! The sides of the triangles of the display divide until the map has enough places. Each value is from
//! the exact surface, but the map is drawn on the triangles: the exact surface is behind some of them,
//! and they would hide the map. Two triangles divide their shared side at the same
//! place, thus the map has no gap.

use crate::{
    kernel::prism::in_parallel,
    vec3::{add, dist, scale},
};
use std::collections::HashMap;

type Vec3 = [f64; 3];

/// A map stops here, also when a side still needs a place.
const MOST_PLACES: usize = 20_000;

/// One evaluated place.
pub(super) trait GridPlace: Clone + Send + Sync {
    fn at(&self) -> Vec3;
}

/// The places, and the triangles between them.
pub(super) struct SurfaceGrid<Place> {
    pub(super) places: Vec<Place>,
    /// Where the map shows each place.
    pub(super) drawn: Vec<Vec3>,
    pub(super) triangles: Vec<[usize; 3]>,
    /// The map has its largest number of places, and a side still needs one.
    pub(super) is_coarse: bool,
}

impl<Place: GridPlace> SurfaceGrid<Place> {
    /// Evaluate the corners of `start`, and divide each side that `is_long`.
    pub(super) fn new(
        start: &[[Vec3; 3]],
        evaluate: impl Fn(&Vec3) -> Result<Place, String> + Sync,
        is_long: impl Fn(&Place, &Place) -> bool,
    ) -> Result<Self, String> {
        let (corners, triangles) = shared_corners(start);
        let places = in_parallel(&corners, &evaluate).into_iter();
        let mut grid = Self {
            places: places.collect::<Result<_, _>>()?,
            drawn: corners,
            triangles,
            is_coarse: false,
        };
        grid.divide_long_sides(evaluate, is_long)?;
        Ok(grid)
    }

    /// Divide until no side `is_long`, or until the map is full.
    pub(super) fn divide_long_sides(
        &mut self,
        evaluate: impl Fn(&Vec3) -> Result<Place, String> + Sync,
        is_long: impl Fn(&Place, &Place) -> bool,
    ) -> Result<(), String> {
        let mut middles = HashMap::new();
        loop {
            let sides = self.long_sides(&is_long);
            self.is_coarse = sides.iter().any(Option::is_some);
            if !self.is_coarse || self.places.len() >= MOST_PLACES {
                break;
            }
            self.add_middles(&sides, &mut middles, &evaluate)?;
            self.divide(&sides, &middles);
        }
        Ok(())
    }

    /// For each triangle the first corner of its longest side that must divide.
    fn long_sides(&self, is_long: impl Fn(&Place, &Place) -> bool) -> Vec<Option<usize>> {
        let longest = |triangle: &[usize; 3]| {
            let sides = (0..3).filter(|first| {
                let [from, to] = side(triangle, *first).map(|index| &self.places[index]);
                is_long(from, to)
            });
            let length = |first: usize| {
                let [from, to] = side(triangle, first).map(|index| self.places[index].at());
                dist(from, to)
            };
            sides.max_by(|a, b| length(*a).total_cmp(&length(*b)))
        };
        self.triangles.iter().map(longest).collect()
    }

    fn add_middles(
        &mut self,
        sides: &[Option<usize>],
        middles: &mut HashMap<[usize; 2], usize>,
        evaluate: impl Fn(&Vec3) -> Result<Place, String> + Sync,
    ) -> Result<(), String> {
        let mut new = Vec::new();
        for (triangle, first) in self.triangles.iter().zip(sides) {
            let ends = first.map(|first| ordered(side(triangle, first)));
            if let Some(ends) = ends.filter(|ends| !middles.contains_key(ends)) {
                middles.insert(ends, self.places.len() + new.len());
                new.push(self.middle_of(ends));
            }
        }
        for place in in_parallel(&new, evaluate) {
            self.places.push(place?);
        }
        self.drawn.extend(new);
        Ok(())
    }

    fn middle_of(&self, ends: [usize; 2]) -> Vec3 {
        let [from, to] = ends.map(|index| self.drawn[index]);
        scale(add(from, to), 0.5)
    }

    fn divide(&mut self, sides: &[Option<usize>], middles: &HashMap<[usize; 2], usize>) {
        let old = std::mem::take(&mut self.triangles);
        for (triangle, first) in old.into_iter().zip(sides) {
            let Some(first) = *first else {
                self.triangles.push(triangle);
                continue;
            };
            let [from, to] = side(&triangle, first);
            let (middle, far) = (middles[&ordered([from, to])], triangle[(first + 2) % 3]);
            self.triangles
                .extend([[from, middle, far], [middle, to, far]]);
        }
    }
}

fn side(triangle: &[usize; 3], first: usize) -> [usize; 2] {
    [triangle[first], triangle[(first + 1) % 3]]
}

fn ordered([a, b]: [usize; 2]) -> [usize; 2] {
    [a.min(b), a.max(b)]
}

/// Each corner one time, and the triangles with the indices of their corners.
fn shared_corners(start: &[[Vec3; 3]]) -> (Vec<Vec3>, Vec<[usize; 3]>) {
    let mut corners = Vec::new();
    let mut known = HashMap::new();
    let mut index_of = |at: Vec3| {
        *known.entry(at.map(f64::to_bits)).or_insert_with(|| {
            corners.push(at);
            corners.len() - 1
        })
    };
    let triangles = start.iter().map(|triangle| triangle.map(&mut index_of));
    let triangles = triangles.collect();
    (corners, triangles)
}

/// The largest side of the box around the `triangles`.
pub(super) fn largest_side<'a>(triangles: impl Iterator<Item = &'a [Vec3; 3]>) -> f64 {
    let mut limits = [[f64::INFINITY; 3], [f64::NEG_INFINITY; 3]];
    for at in triangles.flatten() {
        for axis in 0..3 {
            limits[0][axis] = limits[0][axis].min(at[axis]);
            limits[1][axis] = limits[1][axis].max(at[axis]);
        }
    }
    let sides = (0..3).map(|axis| limits[1][axis] - limits[0][axis]);
    sides.fold(0.0, f64::max)
}

#[cfg(test)]
mod tests;
