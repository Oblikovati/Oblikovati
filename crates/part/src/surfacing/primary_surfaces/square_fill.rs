// SPDX-License-Identifier: GPL-2.0-only
//! The options of a four-sided surface: how it goes from one boundary to the opposite one (#4405).
use super::{
    NurbsSurfacePatch, PrimarySurfaceError,
    coons::{CoonsBlend, square_blended_patch},
};
use crate::surfacing::{
    ClassAContinuityTolerances, ContinuityOrder, align_rebuild::rebuild_curve, curves::NurbsCurve3D,
};
use serde::{Deserialize, Serialize};

const CM_PER_MM: f64 = 0.1;
const REBUILD_DEGREE: usize = 3;
const MOST_SPANS: usize = 10;
/// The largest angle between the surface and its neighbour; at 90 degrees they make a corner.
const MOST_TURN_RAD: f64 = std::f64::consts::FRAC_PI_2;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum SquareBlendType {
    #[default]
    Linear,
    Cubic,
}

/// Lists of four are for the boundaries `c0`, `c1`, `d0` and `d1`; those of two are for the
/// opposite pairs.
///
/// # Example
/// ```
/// use oblikovati_part::surfacing::primary_surfaces::SquareFill;
/// assert!(SquareFill::default().is_plain());
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase", deny_unknown_fields)]
pub struct SquareFill {
    pub blend_type: SquareBlendType,
    /// The weight of the first boundary of each pair against the second one.
    pub weights: [f64; 2],
    /// How much the surface between each pair gives to the interior of a cubic blend.
    pub influence: [f64; 2],
    /// The boundaries that get uniform spans.
    pub rebuild: [bool; 4],
    /// The angle from the tangent plane of the neighbour to its normal.
    pub tangent_angles: [f64; 4],
    /// The continuity at each boundary. A free one and one with the position only are the same
    /// surface, because each boundary is a side of the surface.
    pub orders: [ContinuityOrder; 4],
    /// The degree rises where a continuity needs more control points, and no span is divided.
    pub keeps_spans: bool,
}

impl Default for SquareFill {
    fn default() -> Self {
        Self {
            blend_type: SquareBlendType::Linear,
            weights: [0.5; 2],
            influence: [1.0; 2],
            rebuild: [false; 4],
            tangent_angles: [0.0; 4],
            orders: [ContinuityOrder::FreeBoundary; 4],
            keeps_spans: false,
        }
    }
}

impl SquareFill {
    /// True when the surface is the plain Coons surface of its boundaries.
    pub fn is_plain(&self) -> bool {
        *self == Self::default()
    }

    /// The weight functions of this blend.
    pub(crate) fn blend(&self) -> CoonsBlend {
        let share = |weight: f64| match self.blend_type {
            SquareBlendType::Linear => [2.0 * (1.0 - weight), 2.0 * weight - 1.0, 0.0, 0.0],
            SquareBlendType::Cubic => {
                // The fourth degree part moves the middle, and keeps the zero slope of the ends.
                let side = 3.0 * (1.0 - 2.0 * weight);
                [0.0, 3.0 + side, -2.0 - 2.0 * side, side]
            }
        };
        CoonsBlend {
            to_second: self.weights.map(share),
            influence: self.influence,
        }
    }

    /// Refuse values that have no surface.
    ///
    /// # Example
    /// ```
    /// use oblikovati_part::surfacing::primary_surfaces::SquareFill;
    /// assert!(SquareFill::default().require_limits().is_ok());
    /// ```
    pub fn require_limits(&self) -> Result<(), PrimarySurfaceError> {
        let is_linear = self.blend_type == SquareBlendType::Linear;
        let refused = self.weight_refusal().or_else(|| self.angle_refusal());
        let cause = match refused {
            Some(cause) => cause,
            None if is_linear && self.influence != [1.0; 2] => {
                format!(
                    "influence factors {:?}: expected a cubic blend",
                    self.influence
                )
            }
            None => return Ok(()),
        };
        Err(PrimarySurfaceError::InvalidInput(cause))
    }

    fn weight_refusal(&self) -> Option<String> {
        let weight = self.weights.iter().find(|it| !(0.0..=1.0).contains(*it));
        let factor = self.influence.iter().find(|it| !it.is_finite());
        let weight = weight.map(|it| format!("boundary blend {it}: expected 0 to 1"));
        weight
            .or_else(|| factor.map(|it| format!("influence factor {it}: expected a finite number")))
    }

    fn angle_refusal(&self) -> Option<String> {
        let mut angles = self.tangent_angles.iter().copied();
        let angle = angles.find(|it| !(0.0..MOST_TURN_RAD).contains(&it.abs()))?;
        let angle = angle.to_degrees();
        Some(format!(
            "tangent angle of {angle} degrees: expected less than 90"
        ))
    }

    /// The boundaries, with uniform spans where the options ask for them.
    pub(crate) fn boundaries(
        &self,
        curves: [&NurbsCurve3D; 4],
    ) -> Result<[NurbsCurve3D; 4], PrimarySurfaceError> {
        let mut made = curves.map(Clone::clone);
        for (curve, _) in made.iter_mut().zip(self.rebuild).filter(|(_, on)| *on) {
            *curve = with_uniform_spans(curve).map_err(PrimarySurfaceError::InvalidInput)?;
        }
        Ok(made)
    }

    pub(crate) fn patch(
        &self,
        [c0, c1, d0, d1]: [&NurbsCurve3D; 4],
    ) -> Result<NurbsSurfacePatch, PrimarySurfaceError> {
        square_blended_patch([c0, c1], [d0, d1], &self.blend())
    }
}

/// The curve with the fewest uniform spans that stay in the position tolerance.
fn with_uniform_spans(curve: &NurbsCurve3D) -> Result<NurbsCurve3D, String> {
    let most = ClassAContinuityTolerances::default().position_mm * CM_PER_MM;
    let degree = curve.degree.max(REBUILD_DEGREE);
    let mut nearest = f64::INFINITY;
    for spans in 1..=MOST_SPANS {
        let made = rebuild_curve(curve, degree, spans)?;
        if made.max_deviation <= most {
            return Ok(made.curve);
        }
        nearest = nearest.min(made.max_deviation);
    }
    Err(format!(
        "rebuild of a boundary with {MOST_SPANS} spans is {nearest:.5} cm from the curve: \
         expected {most} cm or less"
    ))
}

#[cfg(test)]
#[path = "square_fill_tests.rs"]
mod tests;
