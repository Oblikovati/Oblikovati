// SPDX-License-Identifier: GPL-2.0-only
//! The approximated form of a keypoint arc or circle, which is exact without it (#4405).
use crate::surfacing::{align_rebuild::fitted_curve, curves::NurbsCurve3D};
use serde::{Deserialize, Serialize};

const LARGEST_DEVIATION_CM: f64 = 1.0e-3; // tol:fit — 0.01 mm from the exact curve
const MOST_SPANS: usize = 100;

/// A curve without weights. The spans are the smallest number; the curve gets more of them when
/// it would be more than 0.01 mm from the exact curve.
/// Example: `KeypointForm { degree: 6, spans: 1 }`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct KeypointForm {
    pub degree: usize,
    pub spans: usize,
}

impl KeypointForm {
    /// The approximation of `exact`.
    /// Example: `form.of(&shape.curve()?)?`.
    pub fn of(&self, exact: &NurbsCurve3D) -> Result<NurbsCurve3D, String> {
        let (mut few, mut enough) = (self.spans, self.spans);
        let mut made = loop {
            match self.near(exact, enough)? {
                Some(curve) => break curve,
                None if enough >= MOST_SPANS => return Err(self.refusal()),
                None => (few, enough) = (enough + 1, (2 * enough).min(MOST_SPANS)),
            }
        };
        // The distance decreases with the spans, thus the halves find the smallest number.
        while few < enough {
            let middle = few.midpoint(enough);
            match self.near(exact, middle)? {
                Some(curve) => (enough, made) = (middle, curve),
                None => few = middle + 1,
            }
        }
        Ok(made)
    }

    /// The approximation with `spans` spans, when it is near enough.
    fn near(&self, exact: &NurbsCurve3D, spans: usize) -> Result<Option<NurbsCurve3D>, String> {
        let fit = fitted_curve(exact, self.degree, spans)?;
        Ok((fit.max_deviation <= LARGEST_DEVIATION_CM).then_some(fit.curve))
    }

    fn refusal(&self) -> String {
        let Self { degree, spans } = self;
        format!(
            "degree {degree} and {spans} spans: expected a curve within 0.01 mm of the exact one \
             with {MOST_SPANS} spans or less"
        )
    }
}

#[cfg(test)]
#[path = "keypoint_form_tests.rs"]
mod tests;
