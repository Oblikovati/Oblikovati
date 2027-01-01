// SPDX-License-Identifier: GPL-2.0-only
//! The approximated form of a keypoint arc or circle, which is exact without it (#4405).
use crate::surfacing::{align_rebuild::rebuild_curve, curves::NurbsCurve3D};
use serde::{Deserialize, Serialize};

const LARGEST_DEVIATION_CM: f64 = 1.0e-3; // tol:fit — 0.01 mm from the exact curve
const MOST_SPANS: usize = 64;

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
        for spans in self.spans..=MOST_SPANS {
            let rebuilt = rebuild_curve(exact, self.degree, spans)?;
            if rebuilt.max_deviation <= LARGEST_DEVIATION_CM {
                return Ok(rebuilt.curve);
            }
        }
        let Self { degree, spans } = self;
        Err(format!(
            "degree {degree} and {spans} spans: expected a curve within 0.01 mm of the exact one \
             with {MOST_SPANS} spans or less"
        ))
    }
}

#[cfg(test)]
#[path = "keypoint_form_tests.rs"]
mod tests;
