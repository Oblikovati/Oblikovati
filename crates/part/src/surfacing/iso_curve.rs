// SPDX-License-Identifier: GPL-2.0-only
//! The reference of an isoparametric curve: a curve inside a surface that no edge has (#4405).

use std::fmt;

/// The start of the text of each reference.
const PREFIX: &str = "iso:";
/// A click selects a curve at one of these equal steps of the range, thus the same click selects
/// the same curve again, and the number is short in the panel.
const STEPS: f64 = 10.0;

/// A curve on a face where one parameter is constant.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct IsoCurve {
    /// V is the constant parameter, else U.
    pub(crate) constant_v: bool,
    /// The constant parameter as a fraction of its range.
    pub(crate) at: f64,
    /// The reference key of the face as hex digits.
    pub(crate) face: String,
}

impl IsoCurve {
    /// Read a text such as `iso:u:0.5:<face key>`; `None` for a reference of another kind.
    ///
    /// # Example
    /// `let curve = IsoCurve::parse("iso:u:0.5:0a1b").unwrap()?;`
    pub(crate) fn parse(text: &str) -> Option<Result<Self, String>> {
        let parts = text.trim().strip_prefix(PREFIX)?;
        Some(Self::of_parts(parts).ok_or_else(|| {
            format!("{text:?}: expected iso:<u or v>:<fraction between 0 and 1>:<face key>")
        }))
    }

    fn of_parts(parts: &str) -> Option<Self> {
        let (direction, rest) = parts.split_once(':')?;
        let (at, face) = rest.split_once(':')?;
        let at: f64 = at.parse().ok()?;
        let is_inside = at > 0.0 && at < 1.0;
        (is_inside && ["u", "v"].contains(&direction) && !face.is_empty()).then(|| Self {
            constant_v: direction == "v",
            at,
            face: face.to_owned(),
        })
    }

    /// The step of the range that is nearest to `fraction`. The first and the last curve are edges.
    ///
    /// # Example
    /// `assert_eq!(IsoCurve::nearest_step(0.52), 0.5);`
    pub(crate) fn nearest_step(fraction: f64) -> f64 {
        (fraction * STEPS).round().clamp(1.0, STEPS - 1.0) / STEPS
    }
}

impl fmt::Display for IsoCurve {
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        let direction = if self.constant_v { "v" } else { "u" };
        write!(out, "{PREFIX}{direction}:{}:{}", self.at, self.face)
    }
}

#[cfg(test)]
#[path = "iso_curve_tests.rs"]
mod tests;
