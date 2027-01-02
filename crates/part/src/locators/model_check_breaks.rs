// SPDX-License-Identifier: GPL-2.0-only
//! The places at the knots of a surface or a curve where it is not continuous (#4405).

use super::{comb_stations::comb_pieces, model_check_panel::Check, pick::amount_text};
use crate::{
    kernel::{
        body_queries::{
            bezier_pieces::{Piece, edge_pieces},
            edge_stations::Spacing,
            knot_lines::knot_lines,
        },
        curve_projection::space_curve,
    },
    tolerances::SINGULARITY_TOL,
    vec3::{dot, norm, normalize, sub},
};
use martensite_tkbrep::topods::Shape;
use oblikovati_foundation::{Dimension, UnitsOfMeasure};

type Vec3 = [f64; 3];

/// A problem of an object, before its object is known.
pub(super) struct Found {
    pub(super) check: Check,
    /// The type of the problem and its value.
    pub(super) problem: String,
    pub(super) value: String,
    pub(super) limit: String,
    pub(super) at: Vec3,
    /// How many times worse than its limit the value is. The worst one is in the table of the objects.
    pub(super) badness: f64,
    /// The value and the limit as numbers; `None` for a problem that is not a size.
    pub(super) measured: Option<Measured>,
}

/// A value and its limit as numbers, which a request gets beside the texts.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Measured {
    pub(super) value: f64,
    pub(super) limit: f64,
    /// "cm", "deg", or empty for a number.
    pub(super) unit: &'static str,
}

impl Found {
    /// A problem with a value, or only a name when the value is empty.
    pub(super) fn new(check: Check, name: &str, [value, limit]: [String; 2], at: Vec3) -> Self {
        Self {
            check,
            problem: format!("{name} {value}").trim_end().to_owned(),
            value,
            limit,
            at,
            badness: 1.0,
            measured: None,
        }
    }

    pub(super) fn measured(self, [value, limit]: [f64; 2], unit: &'static str) -> Self {
        let measured = Some(Measured { value, limit, unit });
        Self { measured, ..self }
    }

    pub(super) fn worse_by(self, badness: f64) -> Self {
        Self { badness, ..self }
    }
}

/// The places of a check on a line of knots.
const KNOT_STATIONS: Spacing = Spacing::PerSpan(5);
/// A curvature in 1/cm below this is the one of a line.
const NO_CURVATURE: f64 = 1.0e-6; // tol:constant-curvature

/// A place at a knot, with the gap in cm, the angle in radians, and the part of the larger curvature
/// that the two sides differ.
pub(super) struct KnotBreak {
    differences: [f64; 3],
    at: Vec3,
}

pub(super) fn surface_breaks(face: &Shape) -> Result<Vec<KnotBreak>, String> {
    let mut found = Vec::new();
    for line in knot_lines(face)? {
        let stations = line.stations(face, KNOT_STATIONS)?.into_iter();
        found.extend(stations.map(|it| KnotBreak {
            differences: [
                it.gap_cm,
                it.joint.angle_deg.to_radians(),
                it.joint.curvature_ratio,
            ],
            at: it.at,
        }));
    }
    Ok(found)
}

/// The curvature is a vector, thus the curve also breaks when it bends to another side.
pub(super) fn curve_breaks(edge: &Shape) -> Result<Vec<KnotBreak>, String> {
    let pieces = edge_pieces(edge, [0.0, 1.0])?;
    let turns = pieces
        .array_windows()
        .filter_map(|[before, after]| turn_between(before, after));
    let combs = comb_pieces(&space_curve(edge)?, [0.0, 1.0], 2)?;
    let bends = combs.array_windows().filter_map(|[before, after]| {
        let (a, b) = (before.last()?, after.first()?);
        let larger = norm(a.curvature).max(norm(b.curvature));
        let ratio = norm(sub(a.curvature, b.curvature)) / larger;
        (larger > NO_CURVATURE).then_some(KnotBreak {
            differences: [0.0, 0.0, ratio],
            at: a.at,
        })
    });
    Ok(turns.chain(bends).collect())
}

fn turn_between(before: &Piece, after: &Piece) -> Option<KnotBreak> {
    let (before, after): (Vec<_>, Vec<_>) = (
        before.control_points().collect(),
        after.control_points().collect(),
    );
    let [.., from, at] = before.as_slice() else {
        return None;
    };
    let [start, to, ..] = after.as_slice() else {
        return None;
    };
    let first = normalize(sub(*at, *from), SINGULARITY_TOL)?;
    let second = normalize(sub(*to, *start), SINGULARITY_TOL)?;
    let angle = dot(first, second).clamp(-1.0, 1.0).acos();
    Some(KnotBreak {
        differences: [norm(sub(*start, *at)), angle, 0.0],
        at: *at,
    })
}

const NAMES: [&str; 3] = [
    "Internal Gap",
    "Internal Tangent Discontinuity",
    "Internal Curvature Discontinuity",
];

/// The table has one column for the three types, thus the value also tells its type.
fn broken(level: usize, texts: [String; 2], at: Vec3) -> Found {
    let found = Found::new(Check::TangentBreaks, NAMES[level], texts, at);
    Found {
        value: format!("G{level} {}", found.value),
        ..found
    }
}

/// A request has angles in degrees.
fn with_numbers(found: Found, level: usize, sizes: [f64; 2]) -> Found {
    match level {
        0 => found.measured(sizes, "cm"),
        1 => found.measured(sizes.map(f64::to_degrees), "deg"),
        _ => found.measured(sizes, ""),
    }
}

/// The largest break of each type that is above its limit.
pub(super) fn largest_breaks(
    breaks: &[KnotBreak],
    limits: [f64; 3],
    units: &UnitsOfMeasure,
) -> Vec<Found> {
    let text = |level: usize, value: f64| match level {
        0 => amount_text(value, Dimension::Length, units),
        1 => amount_text(value, Dimension::Angle, units),
        _ => format!("{value:.3}"),
    };
    let found = (0..3).filter_map(|level| {
        let sizes = breaks.iter().map(|it| (it.differences[level], it.at));
        let (value, at) = sizes.max_by(|a, b| a.0.total_cmp(&b.0))?;
        let texts = [value, limits[level]].map(|it| text(level, it));
        let found = || broken(level, texts, at).worse_by(value / limits[level]);
        (value > limits[level]).then(|| with_numbers(found(), level, [value, limits[level]]))
    });
    found.collect()
}
