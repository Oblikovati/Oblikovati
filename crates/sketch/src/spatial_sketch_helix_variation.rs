// SPDX-License-Identifier: GPL-2.0-only
//! A helix with a table of pitches and diameters, and with flat ends (#4405).
//!
//! The pitch is linear between two stations, thus the rise is quadratic and its slope is continuous
//! at each row. The radius goes through the rows on a monotone cubic, thus the curve has no corner
//! there and does not go beyond the given diameters.

use super::SpatialSketchHelix;
use crate::sketch::SketchEntityId;
use std::f64::consts::TAU;

/// What a helix has more than one constant pitch. Without rows and flat ends the curve is constant.
#[derive(Clone, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct HelixVariation {
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub rows: Vec<HelixRow>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub start: Option<HelixFlatEnd>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub end: Option<HelixFlatEnd>,
}

/// The sizes at one place. Before the first row, the curve has the sizes of the first row.
#[derive(Clone, Copy, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct HelixRow {
    /// Turns from the start, without the turns of a flat start.
    pub revolution: f64,
    /// Rise in one turn, in cm.
    pub pitch: f64,
    /// In cm.
    pub diameter: f64,
}

/// An end where the pitch goes to zero in the transition and stays zero in the flat part.
#[derive(Clone, Copy, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct HelixFlatEnd {
    pub transition_radians: f64,
    pub flat_radians: f64,
}

/// The place on the axis and the radius at one turn, with their changes for each turn.
#[derive(Clone, Copy, Debug)]
pub(super) struct HelixSection {
    pub(super) rise: f64,
    pub(super) pitch: f64,
    pub(super) radius: f64,
    pub(super) growth: f64,
}

/// The stations of a helix. A constant helix has none.
pub(super) struct HelixProfile {
    stations: Vec<Station>,
    /// The radius of a cone follows the rise, also in the ends.
    is_cone: bool,
    slope: f64,
    start_radius: f64,
    constant_pitch: f64,
    turns: f64,
}

#[derive(Clone, Copy, Debug)]
struct Station {
    turn: f64,
    section: HelixSection,
}

impl HelixVariation {
    /// Whether the helix has one pitch from its start to its end.
    ///
    /// # Example
    /// ```ignore
    /// assert!(HelixVariation::default().is_constant());
    /// ```
    pub fn is_constant(&self) -> bool {
        self.rows.is_empty() && self.start.is_none() && self.end.is_none()
    }

    /// The rows with natural ends.
    pub(crate) fn of_rows(rows: Vec<HelixRow>) -> Self {
        Self {
            rows,
            ..Self::default()
        }
    }

    pub(super) fn validate(&self, id: SketchEntityId) -> Result<(), String> {
        if self.rows.len() == 1 {
            return Err(format!(
                "spatial helix {id:?}: got 1 row, expected 2 or more"
            ));
        }
        let mut last = -1.0;
        for (index, row) in self.rows.iter().enumerate() {
            row.validate(last)
                .map_err(|cause| format!("spatial helix {id:?} row {}: {cause}", index + 1))?;
            last = row.revolution;
        }
        for (name, end) in [("start", self.start), ("end", self.end)] {
            end.map_or(Ok(()), |end| end.validate())
                .map_err(|cause| format!("spatial helix {id:?} flat {name}: {cause}"))?;
        }
        Ok(())
    }
}

impl HelixRow {
    fn validate(&self, last: f64) -> Result<(), String> {
        for (name, size) in [("pitch", self.pitch), ("diameter", self.diameter)] {
            if !size.is_finite() || size <= 0.0 {
                return Err(format!("{name} {size}: expected a finite positive length"));
            }
        }
        let turn = self.revolution;
        match turn.is_finite() && turn >= 0.0 && turn > last {
            true => Ok(()),
            false => Err(format!(
                "revolution {turn}: expected more than {}",
                last.max(0.0)
            )),
        }
    }
}

impl HelixFlatEnd {
    /// Without a transition the pitch jumps to zero, and the curve has a corner.
    fn validate(&self) -> Result<(), String> {
        let (transition, flat) = (self.transition_radians, self.flat_radians);
        if !transition.is_finite() || transition <= 0.0 {
            let degrees = transition.to_degrees();
            return Err(format!(
                "transition angle {degrees} deg: expected more than 0"
            ));
        }
        if !flat.is_finite() || flat < 0.0 {
            let degrees = flat.to_degrees();
            return Err(format!("flat angle {degrees} deg: expected 0 or more"));
        }
        Ok(())
    }
}

impl HelixProfile {
    pub(super) fn of(helix: &SpatialSketchHelix) -> Self {
        let mut stations = stations_of(helix);
        add_rises(&mut stations);
        add_growths(&mut stations);
        Self {
            turns: stations.last().map_or(helix.revolutions, |it| it.turn),
            stations,
            is_cone: helix.variation.rows.is_empty(),
            slope: helix.taper_radians.tan(),
            start_radius: helix.diameter * 0.5,
            constant_pitch: helix.pitch,
        }
    }

    /// The turns of the full curve, with its flat ends.
    pub(super) fn turns(&self) -> f64 {
        self.turns
    }

    pub(super) fn at(&self, turn: f64) -> HelixSection {
        let next = self.stations.iter().skip(1).position(|it| turn <= it.turn);
        let last = self.stations.len().saturating_sub(2);
        let from = next.unwrap_or(last);
        let section = match self.stations.get(from..from + 2) {
            Some([a, b]) => between(a, b, turn),
            _ => self.constant_section(turn),
        };
        if self.is_cone {
            self.on_cone(section)
        } else {
            section
        }
    }

    fn constant_section(&self, turn: f64) -> HelixSection {
        HelixSection {
            rise: self.constant_pitch * turn,
            pitch: self.constant_pitch,
            radius: self.start_radius,
            growth: 0.0,
        }
    }

    fn on_cone(&self, section: HelixSection) -> HelixSection {
        HelixSection {
            radius: self.start_radius + section.rise * self.slope,
            growth: section.pitch * self.slope,
            ..section
        }
    }
}

fn station(turn: f64, pitch: f64, radius: f64) -> Station {
    let section = HelixSection {
        rise: 0.0,
        pitch,
        radius,
        growth: 0.0,
    };
    Station { turn, section }
}

/// The turn, the pitch, and the radius of each station.
fn stations_of(helix: &SpatialSketchHelix) -> Vec<Station> {
    let variation = &helix.variation;
    if variation.is_constant() {
        return Vec::new();
    }
    let of_row = |row: &HelixRow| station(row.revolution, row.pitch, row.diameter * 0.5);
    let mut stations: Vec<_> = variation.rows.iter().map(of_row).collect();
    if stations.is_empty() {
        let at = |turn| station(turn, helix.pitch, helix.diameter * 0.5);
        stations = vec![at(0.0), at(helix.revolutions)];
    }
    if stations[0].turn > 0.0 {
        let first = stations[0];
        stations.insert(0, Station { turn: 0.0, ..first });
    }
    add_flat_end(&mut stations, variation.end);
    add_flat_start(&mut stations, variation.start);
    stations
}

fn add_flat_end(stations: &mut Vec<Station>, end: Option<HelixFlatEnd>) {
    let (Some(end), Some(last)) = (end, stations.last().copied()) else {
        return;
    };
    let level = last.turn + end.transition_radians / TAU;
    let radius = last.section.radius;
    stations.push(station(level, 0.0, radius));
    if end.flat_radians > 0.0 {
        stations.push(station(level + end.flat_radians / TAU, 0.0, radius));
    }
}

/// The flat part comes first, and all other stations come later.
fn add_flat_start(stations: &mut Vec<Station>, start: Option<HelixFlatEnd>) {
    let Some(start) = start else {
        return;
    };
    let flat = start.flat_radians / TAU;
    let shift = flat + start.transition_radians / TAU;
    let radius = stations[0].section.radius;
    let turns = if flat > 0.0 {
        vec![0.0, flat]
    } else {
        vec![0.0]
    };
    for it in stations.iter_mut() {
        it.turn += shift;
    }
    let lead = turns.into_iter().map(|turn| station(turn, 0.0, radius));
    stations.splice(0..0, lead);
}

fn add_rises(stations: &mut [Station]) {
    for index in 1..stations.len() {
        let (from, to) = (stations[index - 1], stations[index]);
        let mean = 0.5 * (from.section.pitch + to.section.pitch);
        stations[index].section.rise = from.section.rise + mean * (to.turn - from.turn);
    }
}

/// The slopes of the monotone cubic through the radii (Fritsch and Butland).
fn add_growths(stations: &mut [Station]) {
    let slope = |[a, b]: &[Station; 2]| (b.section.radius - a.section.radius) / (b.turn - a.turn);
    let slopes: Vec<f64> = stations.array_windows().map(slope).collect();
    let last = stations.len().saturating_sub(1);
    for (index, it) in stations.iter_mut().enumerate() {
        it.section.growth = match index {
            0 => slopes[0],
            _ if index == last => slopes[last - 1],
            _ => middle_slope(slopes[index - 1], slopes[index]),
        };
    }
}

/// The harmonic mean of two slopes in one direction, or zero at a largest or smallest radius.
fn middle_slope(before: f64, after: f64) -> f64 {
    if before * after <= 0.0 {
        return 0.0;
    }
    2.0 * before * after / (before + after)
}

fn between(from: &Station, to: &Station, turn: f64) -> HelixSection {
    let (a, b, length) = (from.section, to.section, to.turn - from.turn);
    let along = turn - from.turn;
    let part = along / length;
    let change = b.pitch - a.pitch;
    let step = b.radius - a.radius;
    // The cubic with the radii a, b and the slopes a.growth, b.growth at its ends.
    let square = 3.0 * step - length * (2.0 * a.growth + b.growth);
    let cube = length * (a.growth + b.growth) - 2.0 * step;
    HelixSection {
        rise: a.rise + along * (a.pitch + 0.5 * change * part),
        pitch: a.pitch + change * part,
        radius: a.radius + part * (length * a.growth + part * (square + part * cube)),
        growth: a.growth + part * (2.0 * square + 3.0 * cube * part) / length,
    }
}

#[cfg(test)]
#[path = "spatial_sketch_helix_variation_tests.rs"]
mod tests;
