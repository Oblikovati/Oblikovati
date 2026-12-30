// SPDX-License-Identifier: GPL-2.0-only
//! The pictures of the editors as the window shows them, and what a user can see in them.

use super::{form, windows};
use crate::{
    a11y::A11yNode,
    steps::{
        drawing::frame_probe::pictures_at,
        shell::live_controls::{eventually, nodes},
    },
    world::BddWorld,
};

pub(super) const PREVIEW: &str = "Appearance Preview";
pub(super) const SAMPLE: &str = "Texture Preview";
/// Each picture has this many probes on a side, thus two pictures of different size compare.
const SIDE: usize = 48;
/// The mean difference of a channel that a user sees.
const VISIBLE: f64 = 0.6;

/// A picture with `SIDE` probes on each side.
#[derive(Clone, Debug)]
pub(crate) struct Picture {
    pixels: Vec<[f64; 3]>,
}

impl Picture {
    pub(crate) fn new(pixels: Vec<[u8; 3]>) -> Self {
        let pixels = pixels.into_iter().map(|it| it.map(f64::from)).collect();
        Self { pixels }
    }

    /// The picture that an area of the screen shows now; example: `Picture::of(world, place)`.
    pub(in crate::steps::shell) fn of(world: &mut BddWorld, place: [i16; 4]) -> Self {
        Self::new(pictures_at(world, &[place], SIDE).remove(0))
    }

    pub(super) fn at(&self, column: usize, row: usize) -> [f64; 3] {
        self.pixels[row * SIDE + column]
    }

    /// The middle, where a body is in front of its background.
    fn middle(&self) -> impl Iterator<Item = [f64; 3]> {
        let part = SIDE / 3..2 * SIDE / 3;
        part.clone()
            .flat_map(move |row| part.clone().map(move |column| self.at(column, row)))
    }

    pub(super) fn color(&self) -> [f64; 3] {
        mean(self.middle())
    }

    pub(super) fn light(&self) -> f64 {
        self.color().iter().sum::<f64>() / 3.
    }

    /// The mean distance of the brightness from its mean, in the middle.
    pub(super) fn contrast(&self) -> f64 {
        let mean = self.light();
        let levels = self.middle().map(|it| (level(it) - mean).abs());
        let (sum, count) = levels.fold((0., 0.), |(sum, count), it| (sum + it, count + 1.));
        sum / count
    }

    pub(in crate::steps::shell) fn difference(&self, other: &Self) -> f64 {
        let pairs = self.pixels.iter().zip(&other.pixels);
        let apart = pairs.map(|(a, b)| distance(*a, *b)).sum::<f64>();
        apart / self.pixels.len() as f64
    }

    /// The share of all probes that `test` accepts.
    pub(super) fn share(&self, test: impl Fn([f64; 3]) -> bool) -> f64 {
        let count = self.pixels.iter().filter(|it| test(**it)).count();
        count as f64 / self.pixels.len() as f64
    }

    /// The picture with rows in the place of columns.
    pub(super) fn turned(&self) -> Self {
        let places = (0..SIDE * SIDE).map(|index| (index / SIDE, index % SIDE));
        let pixels = places.map(|(row, column)| self.at(row, column)).collect();
        Self { pixels }
    }

    /// The part of the neighbor rows that are equal; a pattern along the axes has many.
    pub(super) fn equal_rows(&self) -> f64 {
        let same = |row: &usize| {
            let pairs = (0..SIDE).map(|at| distance(self.at(at, *row), self.at(at, row + 1)));
            pairs.sum::<f64>() / (SIDE as f64) < 2.
        };
        (0..SIDE - 1).filter(same).count() as f64 / (SIDE - 1) as f64
    }
}

pub(super) fn level(color: [f64; 3]) -> f64 {
    color.iter().sum::<f64>() / 3.
}

fn distance(a: [f64; 3], b: [f64; 3]) -> f64 {
    (0..3).map(|at| (a[at] - b[at]).abs()).sum::<f64>() / 3.
}

fn mean(pixels: impl Iterator<Item = [f64; 3]>) -> [f64; 3] {
    let start = ([0.; 3], 0.);
    let (sum, count) = pixels.fold(start, |(sum, count), it| {
        (std::array::from_fn(|at| sum[at] + it[at]), count + 1.)
    });
    sum.map(|it| it / count)
}

pub(super) fn is_blue([r, g, b]: [f64; 3]) -> bool {
    b > r + 40. && b > 60. && g < b + 20.
}

pub(super) fn is_gold([r, g, b]: [f64; 3]) -> bool {
    r > b + 40. && g > b + 15. && r >= g - 5.
}

/// The nodes of all pictures that the editors show now.
fn shown(world: &BddWorld) -> Vec<A11yNode> {
    let nodes = nodes(world);
    let windows = [windows::EDITOR, windows::TEXTURE];
    let parts = windows.map(|window| form::part_of(&nodes, window));
    let is_picture = |node: &A11yNode| {
        let is_slot = node.role.contains("button") && node.name.ends_with(" Image");
        let names = [PREVIEW, SAMPLE, "Appearance Gradient Ramp"];
        node.bounds.is_some() && (is_slot || names.contains(&&*node.name))
    };
    parts.into_iter().flatten().filter(is_picture).collect()
}

/// Keep the pictures before a change, thus a later step can compare them.
pub(super) fn remember(world: &mut BddWorld) {
    let shown = shown(world);
    let places: Vec<_> = shown.iter().filter_map(|node| node.bounds).collect();
    let pictures = pictures_at(world, &places, SIDE);
    let pictures = pictures.into_iter().map(Picture::new);
    let names = shown.iter().map(|node| node.name.clone());
    let memory = &mut world.shell.appearance;
    memory.before = names.clone().zip(pictures).collect();
    memory.places = names.zip(places).collect();
}

pub(super) fn now(world: &mut BddWorld, name: &str) -> Picture {
    let shown = shown(world);
    let node = shown.iter().find(|node| node.name == name);
    let node = node.unwrap_or_else(|| panic!("picture {name:?}: expected it on the screen"));
    let place = node.bounds.expect("a picture on the screen has an area");
    Picture::of(world, place)
}

pub(super) fn before(world: &BddWorld, name: &str) -> Picture {
    let kept = world.shell.appearance.before.get(name);
    kept.cloned()
        .unwrap_or_else(|| panic!("picture {name:?}: expected it before the last change"))
}

/// Wait until `failure` accepts the picture.
pub(super) fn await_look(
    world: &mut BddWorld,
    name: &str,
    failure: impl Fn(&Picture) -> Option<String>,
) {
    eventually("picture of an editor", || {
        let picture = now(world, name);
        failure(&picture).map_or(Ok(()), |cause| Err(format!("{name}: {cause}")))
    });
}

pub(super) fn await_change(world: &mut BddWorld, name: &str) {
    let old = before(world, name);
    await_look(world, name, |picture| {
        let apart = picture.difference(&old);
        (apart < VISIBLE).then(|| format!("expected a different picture, got {apart:.2}"))
    });
}

/// A pattern has light and dark parts in the middle.
pub(super) fn await_pattern(world: &mut BddWorld, name: &str) {
    await_look(world, name, |picture| {
        let contrast = picture.contrast();
        (contrast < 4.).then(|| format!("expected a pattern, got contrast {contrast:.1}"))
    });
}
