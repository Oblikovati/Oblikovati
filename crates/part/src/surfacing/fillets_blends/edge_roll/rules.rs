// SPDX-License-Identifier: GPL-2.0-only
//! The values that a rolled edge can have. They are checked before any geometry is made (#4405).

use super::{
    super::surface_fillet::SurfaceFilletMode, RollEnd, RollLaw, RollPiece, RollSide, RollStart,
    RolledEdgeSpec, WallDirection,
};
use std::ops::RangeInclusive;

/// The radius and the length of a fillet flange and of a tube flange, in cm.
const SIZE_LIMITS: RangeInclusive<f64> = 0.001..=100.0;
/// The size of the section of a panel gap, in cm.
const CENTER_RADIUS_LIMITS: RangeInclusive<f64> = 0.01..=10.0;
/// The distance of a panel gap, in cm.
const GAP_LIMITS: RangeInclusive<f64> = 1.0e-4..=100.0; // tol:input-range — 0.001 mm
/// The largest angle of a wall from its reference direction, in degrees.
const WALL_ANGLE_LIMIT: f64 = 89.0;
const FORM_FACTOR_LIMITS: RangeInclusive<f64> = 0.1..=2.0;
const MM_PER_CM: f64 = 10.0;

impl RolledEdgeSpec {
    /// Refuse a value that the tool cannot have, with its name and the expected range.
    ///
    /// Example: `spec.validate()?;`
    pub fn validate(&self) -> Result<(), String> {
        let count = if self.gap.is_some() { 2 } else { 1 };
        if self.sides.len() != count {
            let found = self.sides.len();
            return Err(format!("{found} sides of the roll: expected {count}"));
        }
        self.sides.iter().try_for_each(|side| {
            side.validate(match self.gap {
                Some(_) => CENTER_RADIUS_LIMITS,
                None => SIZE_LIMITS,
            })
        })?;
        self.validate_gap()?;
        self.validate_piece()
    }

    fn validate_piece(&self) -> Result<(), String> {
        let has_piece =
            self.piece == RollPiece::FirstRoll || self.other_pieces().contains(&self.piece);
        match has_piece {
            true => Ok(()),
            false => Err(format!(
                "{:?}: expected a surface that the roll makes",
                self.piece
            )),
        }
    }

    fn validate_gap(&self) -> Result<(), String> {
        if self.show_wall && matches!(self.sides[0].start, RollStart::Contact) {
            return Err("the wall of a tube: expected a roll with a wall".into());
        }
        let Some(gap) = &self.gap else {
            return Ok(());
        };
        in_range("gap distance", &gap.distance, &GAP_LIMITS)?;
        let has_flanges = self.sides.iter().all(|side| side.flange.create);
        match gap.closeout && !has_flanges {
            true => Err("closeout flanges: expected a flange on the two sides".into()),
            false => Ok(()),
        }
    }
}

impl RollSide {
    fn validate(&self, sizes: RangeInclusive<f64>) -> Result<(), String> {
        in_range("radius", &self.section.size, &sizes)?;
        in_range("flange length", &self.flange.length, &SIZE_LIMITS)?;
        let factor = self.section.form_factor;
        if !FORM_FACTOR_LIMITS.contains(&factor) {
            return Err(format!(
                "form factor {factor}: expected {FORM_FACTOR_LIMITS:?}"
            ));
        }
        let [start, end] = self.range;
        if !(0.0 <= start && start < end && end <= 1.0) {
            return Err(format!(
                "range {start} to {end}: expected a start less than the end, both from 0 to 1"
            ));
        }
        self.validate_mode()?;
        self.validate_end()
    }

    fn validate_mode(&self) -> Result<(), String> {
        use SurfaceFilletMode::{Circular, G1Tangent, G2Curvature};
        let mode = self.section.mode;
        match matches!(mode, Circular | G1Tangent | G2Curvature) {
            true => Ok(()),
            false => Err(format!(
                "section {mode:?}: expected {Circular:?}, {G1Tangent:?}, or {G2Curvature:?}"
            )),
        }
    }

    fn validate_end(&self) -> Result<(), String> {
        degrees_within("flange angle", &self.flange.angle, 180.0)?;
        match (&self.start, self.flange.end) {
            (RollStart::Contact, RollEnd::Tangent) => {
                Err("the flange end Tangent of a tube: expected a sweep or a draft angle".into())
            }
            (RollStart::Wall(_), RollEnd::Draft(_)) => {
                Err("the draft angle of a fillet with a wall: expected a sweep or Tangent".into())
            }
            (RollStart::Contact, RollEnd::Draft(pull)) => direction("pull direction", pull),
            (RollStart::Contact, RollEnd::Sweep) => Ok(()),
            (RollStart::Wall(wall), _) => {
                if let WallDirection::Draft(vector) = wall.direction {
                    direction("wall direction", vector)?;
                }
                degrees_within("wall angle", &wall.angle, WALL_ANGLE_LIMIT)
            }
        }
    }
}

fn in_range(name: &str, law: &RollLaw, range: &RangeInclusive<f64>) -> Result<(), String> {
    match law.values().find(|value| !range.contains(&rounded(*value))) {
        None => Ok(()),
        Some(value) => Err(format!(
            "{name} {} mm: expected {} to {} mm",
            in_mm(value),
            in_mm(*range.start()),
            in_mm(*range.end())
        )),
    }
}

/// A length in mm without the noise of the last digits.
fn in_mm(cm: f64) -> f64 {
    rounded(cm * MM_PER_CM)
}

/// A change of the unit leaves noise in the last digits. Without it, 89 degrees is at the limit and
/// not after it.
fn rounded(value: f64) -> f64 {
    const DIGITS: f64 = 1.0e9;
    (value * DIGITS).round() / DIGITS
}

fn degrees_within(name: &str, law: &RollLaw, most: f64) -> Result<(), String> {
    let mut angles = law.values().map(rounded);
    match angles.find(|angle| !(-most..=most).contains(angle)) {
        None => Ok(()),
        Some(angle) => Err(format!(
            "{name} {angle} degrees: expected -{most} to {most} degrees"
        )),
    }
}

fn direction(name: &str, vector: [f64; 3]) -> Result<(), String> {
    match super::roll_rail::unit(vector) {
        Some(_) => Ok(()),
        None => Err(format!(
            "{name} {vector:?}: expected a vector that is not zero"
        )),
    }
}

#[cfg(test)]
#[path = "rules_tests.rs"]
mod tests;
