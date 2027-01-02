// SPDX-License-Identifier: GPL-2.0-only
//! The needles of the comb of a curve: their direction, their length, and their lines (#4405).

use super::{
    LocatorOptions,
    angle_comb::{AUTO_SCALE, longest_needle},
    comb_options::{CUT, INVERT, LIMIT_MAX, LIMIT_MIN, TORSION, is_on},
    comb_stations::Station,
    list_field::{COMB_LOOK, PLOT},
    number_field::{COMB_SCALE, CUTOFF, RADIUS_MAX, RADIUS_MIN},
};
use crate::vec3::{add, dot, norm, scale};

type Vec3 = [f64; 3];

/// The indexes in [`PLOT`].
pub(super) const RADIUS: usize = 1;
pub(super) const UNIT_NORMAL: usize = 2;
/// The indexes in [`COMB_LOOK`].
const ONLY_OUTLINE: usize = 1;
const ONLY_NEEDLES: usize = 2;
/// A straight place has no radius and no normal, thus it has no needle for them.
const LEAST_CURVATURE: f64 = 1.0e-9; // tol:display — 1/cm
/// The number of dashes of the needle at a straight place.
const DASHES: usize = 5;

/// A needle before it has the scale of the comb.
#[derive(Clone, Copy, Debug)]
pub(super) struct Needle {
    pub(super) at: Vec3,
    /// The unit direction away from the center of the curvature; zero for a straight place.
    away: Vec3,
    /// A torsion to the left has a negative amount, and its needle is on the other side.
    pub(super) amount: f64,
    /// The radius has no end here, thus the needle has the length of the largest radius.
    is_endless: bool,
}

/// One needle for each place. `None` is a place that has no needle.
pub(super) type NeedlePiece = Vec<Option<Needle>>;

impl Needle {
    fn new(station: &Station, options: &LocatorOptions) -> Option<Self> {
        let size = norm(station.curvature);
        let is_straight = size <= LEAST_CURVATURE;
        let amount = match PLOT.of(options) {
            _ if is_on(options, TORSION) => (!is_straight).then_some(station.torsion)?,
            RADIUS => (!is_straight).then(|| limited_radius(size.recip(), options))?,
            UNIT_NORMAL => (!is_straight).then_some(1.0)?,
            _ => size,
        };
        let side = if is_on(options, INVERT) { 1.0 } else { -1.0 };
        Some(Self {
            at: station.at,
            away: scale(station.curvature, side / size.max(LEAST_CURVATURE)),
            amount,
            is_endless: false,
        })
    }

    fn end(&self, comb: Scale) -> Vec3 {
        let length = (comb.factor * self.amount).clamp(-comb.longest, comb.longest);
        add(self.at, scale(self.away, length))
    }

    fn lines(&self, comb: Scale) -> Vec<Vec<Vec3>> {
        let end = self.end(comb);
        if !self.is_endless {
            return vec![vec![self.at, end]];
        }
        let steps = (2 * DASHES - 1) as f64;
        let at = |step: usize| crate::vec3::lerp(self.at, end, step as f64 / steps);
        (0..DASHES)
            .map(|dash| vec![at(2 * dash), at(2 * dash + 1)])
            .collect()
    }
}

fn limited_radius(radius: f64, options: &LocatorOptions) -> f64 {
    let radius = match is_on(options, LIMIT_MIN) {
        true => radius.max(RADIUS_MIN.of(options)),
        false => radius,
    };
    match is_on(options, LIMIT_MAX) {
        true => radius.min(RADIUS_MAX.of(options)),
        false => radius,
    }
}

/// The needles at the places of one piece of the curve.
///
/// # Example
/// `let needles = needles_of(&piece, &options);`
pub(super) fn needles_of(piece: &[Station], options: &LocatorOptions) -> NeedlePiece {
    let mut needles: NeedlePiece = piece.iter().map(|it| Needle::new(it, options)).collect();
    let is_radius = PLOT.of(options) == RADIUS && !is_on(options, TORSION);
    if is_radius && is_on(options, LIMIT_MAX) && !is_on(options, CUT) {
        let known = needles.clone();
        for (index, station) in piece.iter().enumerate() {
            let missing = || endless(index, station.at, &known, RADIUS_MAX.of(options));
            needles[index] = needles[index].or_else(missing);
        }
    }
    needles
}

/// A straight place has no side of its own, thus its needle has the side of the nearest one.
fn endless(index: usize, at: Vec3, known: &[Option<Needle>], amount: f64) -> Option<Needle> {
    let known = known.iter().enumerate();
    let known = known.filter_map(|(place, needle)| Some((place, needle.as_ref()?)));
    let (_, nearest) = known.min_by_key(|(place, _)| place.abs_diff(index))?;
    Some(Needle {
        at,
        away: nearest.away,
        amount,
        is_endless: true,
    })
}

/// How long the needles are.
#[derive(Clone, Copy)]
struct Scale {
    /// The length in cm of a needle with the amount 1.
    factor: f64,
    /// The largest length in cm.
    longest: f64,
}

impl Scale {
    fn of(options: &LocatorOptions, pieces: &[NeedlePiece]) -> Self {
        let longest = match is_on(options, CUT) {
            true => CUTOFF.of(options),
            false => f64::INFINITY,
        };
        let factor = match is_on(options, AUTO_SCALE) {
            true => automatic_factor(pieces),
            false => COMB_SCALE.of(options),
        };
        Self { factor, longest }
    }
}

fn automatic_factor(pieces: &[NeedlePiece]) -> f64 {
    let all = || pieces.iter().flatten().flatten();
    let largest = all().map(|it| it.amount.abs());
    longest_needle(all().map(|it| it.at)) / largest.fold(LEAST_CURVATURE, f64::max)
}

/// The needles and the line along their ends, as the user wants to see them.
pub(super) fn comb_lines(options: &LocatorOptions, pieces: &[NeedlePiece]) -> Vec<Vec<Vec3>> {
    let comb = Scale::of(options, pieces);
    let look = COMB_LOOK.of(options);
    let mut lines = Vec::new();
    if look != ONLY_OUTLINE {
        let all = pieces.iter().flatten().flatten();
        lines.extend(all.flat_map(|it| it.lines(comb)));
    }
    if look != ONLY_NEEDLES {
        lines.extend(pieces.iter().flat_map(|piece| outline(piece, comb)));
    }
    lines
}

/// The place, the end, and the amount of each needle.
pub(super) fn needle_ends(
    options: &LocatorOptions,
    pieces: &[NeedlePiece],
) -> Vec<(Vec3, Vec3, f64)> {
    let comb = Scale::of(options, pieces);
    let all = pieces.iter().flatten().flatten();
    all.map(|it| (it.at, it.end(comb), it.amount)).collect()
}

/// The line along the ends of the needles. A place without a needle divides it.
fn outline(piece: &[Option<Needle>], comb: Scale) -> Vec<Vec<Vec3>> {
    let parts = piece.split(Option::is_none);
    let line = |part: &[Option<Needle>]| part.iter().flatten().map(|it| it.end(comb)).collect();
    parts
        .map(line)
        .filter(|line: &Vec<Vec3>| line.len() > 1)
        .collect()
}

/// Keep only the curvature square to a surface with this unit normal.
///
/// # Example
/// `assert_eq!(square_to([3.0, 0.0, 4.0], [0.0, 0.0, 1.0]), [0.0, 0.0, 4.0]);`
pub(super) fn square_to(curvature: Vec3, normal: Vec3) -> Vec3 {
    scale(normal, dot(curvature, normal))
}
