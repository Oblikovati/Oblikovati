// SPDX-License-Identifier: GPL-2.0-only
//! The sizes of a rolled edge along its curve, and the model parameters that change them (#4405).

use super::{
    super::radius_law::eval_pchip_stations, RollMeasure, RollSide, RollStart, RolledEdgeSpec,
};
use serde::{Deserialize, Serialize};

/// A value along a curve: stations with a position (0 to 1) and a value, in the order of their
/// positions. One station is a constant value.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(transparent)]
pub struct RollLaw {
    stations: Vec<(f64, f64)>,
}

impl RollLaw {
    /// Example: `let radius = RollLaw::constant(0.3);`
    pub fn constant(value: f64) -> Self {
        Self {
            stations: vec![(0.0, value)],
        }
    }

    /// A law through two or more stations, whose positions rise in the range 0 to 1.
    ///
    /// Example: `let radius = RollLaw::through(vec![(0.0, 0.2), (1.0, 0.4)])?;`
    pub fn through(stations: Vec<(f64, f64)>) -> Result<Self, String> {
        if stations.len() < 2 {
            return Err(format!(
                "{} station(s): expected two or more stations",
                stations.len()
            ));
        }
        let is_place = |(at, value): &(f64, f64)| (0.0..=1.0).contains(at) && value.is_finite();
        let rises = stations.windows(2).all(|pair| pair[0].0 < pair[1].0);
        match rises && stations.iter().all(is_place) {
            true => Ok(Self { stations }),
            false => Err(format!(
                "stations {stations:?}: expected finite values at positions that rise from 0 to 1"
            )),
        }
    }

    /// The value at `position`: a smooth function, which rises only between stations that rise.
    pub fn eval(&self, position: f64) -> f64 {
        eval_pchip_stations(&self.stations, position)
    }

    /// The stations of a variable law; a constant value has none.
    pub fn stations(&self) -> Option<&[(f64, f64)]> {
        (self.stations.len() > 1).then_some(&self.stations)
    }

    pub(super) fn values(&self) -> impl Iterator<Item = f64> + '_ {
        self.stations.iter().map(|station| station.1)
    }

    /// Change the value that the rest of an argument place names: nothing for a constant value, and
    /// `stations/1/value` for a station.
    fn set(&mut self, rest: &str, value: f64) -> bool {
        let is_constant = self.stations.len() == 1;
        let index: Option<usize> = match rest.strip_prefix("stations/") {
            None => (rest.is_empty() && is_constant).then_some(0),
            Some(_) if is_constant => None,
            Some(place) => place.split('/').next().and_then(|index| index.parse().ok()),
        };
        let station = index.and_then(|index| self.stations.get_mut(index));
        station.map(|station| station.1 = value).is_some()
    }
}

/// A new value in the two units that a size can have.
#[derive(Clone, Copy)]
pub(crate) struct NewSize {
    pub(crate) cm: f64,
    pub(crate) degrees: f64,
    pub(crate) number: f64,
}

impl RolledEdgeSpec {
    /// Change the size at the place `key` of the arguments, for example `flange/length` or
    /// `primarySection/radiusStations/1/radius`. `false` when there is no such size.
    pub(crate) fn set_size(&mut self, key: &str, size: NewSize) -> bool {
        let key = key.to_ascii_lowercase();
        let of_gap = ["gapdistance", "gap"];
        if let Some(rest) = of_gap.iter().find_map(|name| key.strip_prefix(name)) {
            let gap = self.gap.as_mut();
            return gap.is_some_and(|gap| gap.distance.set(rest, size.cm));
        }
        let (number, place) = side_of(&key);
        let side = self.sides.get_mut(number);
        side.is_some_and(|side| side.set_size(place, size))
    }
}

/// The number of the side that an argument place names, and the place in that side.
fn side_of(key: &str) -> (usize, &str) {
    let parts = [("primary", 0), ("secondary", 1)];
    let named = parts
        .into_iter()
        .find_map(|(name, number)| Some((number, key.strip_prefix(name)?)));
    named.unwrap_or((0, key))
}

impl RollSide {
    /// `place` has small letters only, because `primarySection` and `section` name the same part.
    fn set_size(&mut self, place: &str, size: NewSize) -> bool {
        let of = |name: &str| place.strip_prefix(name);
        if place == "section/formfactor" {
            self.section.form_factor = size.number;
            return true;
        }
        if let (Some(rest), RollStart::Wall(wall)) = (of("wallangle"), &mut self.start) {
            return wall.angle.set(rest, size.degrees);
        }
        if let Some(rest) = of("flange/angle") {
            return self.flange.angle.set(rest, size.degrees);
        }
        if let Some(rest) = of("flange/length") {
            return self.flange.length.set(rest, size.cm);
        }
        let used = match self.section.measure {
            RollMeasure::Radius => "section/radius",
            RollMeasure::CenterRadius => "section/centerradius",
            RollMeasure::TangentOffset => "section/tangentoffset",
        };
        let rest = of(used).or_else(|| of("section/radius").filter(|rest| !rest.is_empty()));
        rest.is_some_and(|rest| self.section.size.set(rest, size.cm))
    }
}

#[cfg(test)]
#[path = "roll_sizes_tests.rs"]
mod tests;
