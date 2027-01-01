// SPDX-License-Identifier: GPL-2.0-only
//! The locator with the curvature comb of a curve, and its panel (#4405).

use super::{
    Locator,
    LocatorAnchor::Edge,
    LocatorKind, LocatorOptions,
    angle_comb::{AUTO_SCALE, longest_needle},
    comb_stations::{CombPiece, comb_pieces},
    deviation::{MAX, MIN},
    gap::MODIFY_RANGE,
    list_field::{COMB_LOOK, PLOT},
    measurement::{LocatorReading, LocatorValue, ValueUnit, wrong_items},
    number_field::{COMB_SAMPLES, COMB_SCALE},
    panel::{range_fields, reset_button, section, switch},
};
use crate::{
    eval::EvaluatedPart,
    kernel::curve_projection::space_curve,
    vec3::{add, norm, scale},
};
use oblikovati_command_core::{PanelSection, PropertyPanelSpec};
use oblikovati_foundation::UnitsOfMeasure;

type Vec3 = [f64; 3];

/// The indexes in [`PLOT`].
const RADIUS: usize = 1;
const UNIT_NORMAL: usize = 2;
/// The indexes in [`COMB_LOOK`].
const ONLY_OUTLINE: usize = 1;
const ONLY_NEEDLES: usize = 2;
/// A straight place has no radius and no normal, thus it has no needle for them.
const LEAST_CURVATURE: f64 = 1.0e-9; // tol:display — 1/cm

fn is_on(options: &LocatorOptions, item: &str) -> bool {
    LocatorKind::CurveCurvature.shows(options, item)
}

pub(super) fn comb_sections(options: &LocatorOptions, units: &UnitsOfMeasure) -> Vec<PanelSection> {
    let shown = |item: &str| switch(item, item, is_on(options, item));
    let look = vec![
        PLOT.control(options),
        shown(AUTO_SCALE),
        COMB_SCALE.control(options, units),
        COMB_SAMPLES.control(options, units),
        COMB_LOOK.control(options),
    ];
    let mut range = vec![shown(MODIFY_RANGE)];
    if is_on(options, MODIFY_RANGE) {
        range.extend(range_fields(options));
    }
    range.push(reset_button());
    vec![
        section("options", "Options", look),
        section("range", MODIFY_RANGE, range),
    ]
}

/// The scale waits until it is not automatic.
pub(super) fn disable_automatic_scale(panel: &mut PropertyPanelSpec, options: &LocatorOptions) {
    panel.set_enabled(COMB_SCALE.id, !is_on(options, AUTO_SCALE));
}

/// What the browser tells about the options.
pub(super) fn comb_rows(options: &LocatorOptions, units: &UnitsOfMeasure) -> Vec<String> {
    let is_automatic = is_on(options, AUTO_SCALE);
    let word = if is_automatic { "on" } else { "off" };
    let mut rows = vec![
        PLOT.row(options),
        COMB_SAMPLES.row(options, units),
        COMB_LOOK.row(options),
        format!("{AUTO_SCALE}: {word}"),
    ];
    if !is_automatic {
        rows.push(COMB_SCALE.row(options, units));
    }
    let [start, end] = shown_part(options);
    rows.push(format!("Range: {start} to {end}"));
    rows
}

/// The part of the curve that has a comb.
fn shown_part(options: &LocatorOptions) -> [f64; 2] {
    match is_on(options, MODIFY_RANGE) {
        true => options.part(),
        false => [0.0, 1.0],
    }
}

/// A needle before it has the scale of the comb.
struct Needle {
    at: Vec3,
    /// The unit direction away from the center of the curvature; zero for a straight place.
    away: Vec3,
    amount: f64,
}

impl Needle {
    fn new((at, curvature): (Vec3, Vec3), plot: usize) -> Option<Self> {
        let size = norm(curvature);
        let is_straight = size <= LEAST_CURVATURE;
        let amount = match plot {
            RADIUS => (!is_straight).then(|| size.recip())?,
            UNIT_NORMAL => (!is_straight).then_some(1.0)?,
            _ => size,
        };
        let away = scale(curvature, -size.max(LEAST_CURVATURE).recip());
        Some(Self { at, away, amount })
    }

    fn end(&self, factor: f64) -> Vec3 {
        add(self.at, scale(self.away, factor * self.amount))
    }
}

impl EvaluatedPart {
    pub(super) fn curve_curvature_reading(
        &self,
        locator: &Locator,
    ) -> Result<LocatorReading, String> {
        let [Edge(key)] = locator.anchors.as_slice() else {
            return Err(wrong_items(locator.kind, &locator.anchors));
        };
        let options = &locator.options;
        let curve = space_curve(&self.locator_edge(key)?)?;
        let samples = COMB_SAMPLES.of(options) as usize;
        let pieces = comb_pieces(&curve, shown_part(options), samples)?;
        Ok(reading(options, &pieces))
    }
}

fn reading(options: &LocatorOptions, pieces: &[CombPiece]) -> LocatorReading {
    let plot = PLOT.of(options);
    let needle = |station: &(Vec3, Vec3)| Needle::new(*station, plot);
    let needles = pieces
        .iter()
        .map(|piece| piece.iter().map(needle).collect());
    let pieces: Vec<Vec<Option<Needle>>> = needles.collect();
    LocatorReading {
        values: extreme(plot, &pieces).into_iter().collect(),
        lines: comb_lines(options, &pieces),
        ..LocatorReading::default()
    }
}

/// The needles and the line along their ends, as the user wants to see them.
fn comb_lines(options: &LocatorOptions, pieces: &[Vec<Option<Needle>>]) -> Vec<Vec<Vec3>> {
    let factor = needle_scale(options, pieces);
    let look = COMB_LOOK.of(options);
    let mut lines = Vec::new();
    if look != ONLY_OUTLINE {
        let all = pieces.iter().flatten().flatten();
        lines.extend(all.map(|it| vec![it.at, it.end(factor)]));
    }
    if look != ONLY_NEEDLES {
        lines.extend(pieces.iter().flat_map(|piece| outline(piece, factor)));
    }
    lines
}

/// The length in cm of a needle with the amount 1.
fn needle_scale(options: &LocatorOptions, pieces: &[Vec<Option<Needle>>]) -> f64 {
    if !is_on(options, AUTO_SCALE) {
        return COMB_SCALE.of(options);
    }
    let all = || pieces.iter().flatten().flatten();
    let largest = all().map(|it| it.amount).fold(LEAST_CURVATURE, f64::max);
    longest_needle(all().map(|it| it.at)) / largest
}

/// The line along the ends of the needles. A place without a needle divides it.
fn outline(piece: &[Option<Needle>], factor: f64) -> Vec<Vec<Vec3>> {
    let parts = piece.split(Option::is_none);
    let line = |part: &[Option<Needle>]| part.iter().flatten().map(|it| it.end(factor)).collect();
    parts
        .map(line)
        .filter(|line: &Vec<Vec3>| line.len() > 1)
        .collect()
}

/// The place where the curve bends most: the largest curvature, or the smallest radius.
fn extreme(plot: usize, pieces: &[Vec<Option<Needle>>]) -> Option<LocatorValue> {
    let all = pieces.iter().flatten().flatten();
    let by_amount = |a: &&Needle, b: &&Needle| a.amount.total_cmp(&b.amount);
    let (name, unit, found) = match plot {
        UNIT_NORMAL => return None,
        RADIUS => (MIN, ValueUnit::Length, all.min_by(by_amount)?),
        _ => (MAX, ValueUnit::Curvature, all.max_by(by_amount)?),
    };
    Some(LocatorValue {
        name,
        amount: Some(found.amount),
        unit,
        at: found.at,
        is_tie: false,
    })
}
