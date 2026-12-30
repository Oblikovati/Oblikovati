// SPDX-License-Identifier: GPL-2.0-only
//! The pictures of the editors as the window shows them, and what a user can see in them.

use crate::steps::drawing::frame_probe::pictures_at;
use crate::world::BddWorld;

/// Each picture has this many probes on a side, thus two pictures of different size compare.
pub const SIDE: usize = 48;

/// A picture with `SIDE` probes on each side.
#[derive(Clone, Debug)]
pub struct Picture {
    pub pixels: Vec<[f64; 3]>,
}

impl Picture {
    pub fn new(pixels: Vec<[u8; 3]>) -> Self {
        let pixels = pixels.into_iter().map(|it| it.map(f64::from)).collect();
        Self { pixels }
    }

    /// The picture that an area of the screen shows now; example: `Picture::of(world, place)`.
    pub fn of(world: &mut BddWorld, place: [i16; 4]) -> Self {
        Self::new(pictures_at(world, &[place], SIDE).remove(0))
    }

    pub fn at(&self, column: usize, row: usize) -> [f64; 3] {
        self.pixels[row * SIDE + column]
    }

    /// The middle, where a body is in front of its background.
    pub fn middle(&self) -> impl Iterator<Item = [f64; 3]> {
        let part = SIDE / 3..2 * SIDE / 3;
        part.clone()
            .flat_map(move |row| part.clone().map(move |column| self.at(column, row)))
    }

    pub fn color(&self) -> [f64; 3] {
        mean(self.middle())
    }

    pub fn light(&self) -> f64 {
        self.color().iter().sum::<f64>() / 3.
    }

    /// The mean distance of the brightness from its mean, in the middle.
    pub fn contrast(&self) -> f64 {
        let mean = self.light();
        let levels = self.middle().map(|it| (level(it) - mean).abs());
        let (sum, count) = levels.fold((0., 0.), |(sum, count), it| (sum + it, count + 1.));
        sum / count
    }

    pub fn difference(&self, other: &Self) -> f64 {
        let pairs = self.pixels.iter().zip(&other.pixels);
        let apart = pairs.map(|(a, b)| distance(*a, *b)).sum::<f64>();
        apart / self.pixels.len() as f64
    }

    /// The share of all probes that `test` accepts.
    pub fn share(&self, test: impl Fn([f64; 3]) -> bool) -> f64 {
        let count = self.pixels.iter().filter(|it| test(**it)).count();
        count as f64 / self.pixels.len() as f64
    }

    /// The picture with rows in the place of columns.
    pub fn turned(&self) -> Self {
        let places = (0..SIDE * SIDE).map(|index| (index / SIDE, index % SIDE));
        let pixels = places.map(|(row, column)| self.at(row, column)).collect();
        Self { pixels }
    }

    /// The part of the neighbor rows that are equal; a pattern along the axes has many.
    pub fn equal_rows(&self) -> f64 {
        let same = |row: &usize| {
            let pairs = (0..SIDE).map(|at| distance(self.at(at, *row), self.at(at, row + 1)));
            pairs.sum::<f64>() / (SIDE as f64) < 2.
        };
        (0..SIDE - 1).filter(same).count() as f64 / (SIDE - 1) as f64
    }
}

pub fn level(color: [f64; 3]) -> f64 {
    color.iter().sum::<f64>() / 3.
}

pub fn distance(a: [f64; 3], b: [f64; 3]) -> f64 {
    (0..3).map(|at| (a[at] - b[at]).abs()).sum::<f64>() / 3.
}

pub fn mean(pixels: impl Iterator<Item = [f64; 3]>) -> [f64; 3] {
    let start = ([0.; 3], 0.);
    let (sum, count) = pixels.fold(start, |(sum, count), it| {
        (std::array::from_fn(|at| sum[at] + it[at]), count + 1.)
    });
    sum.map(|it| it / count)
}
