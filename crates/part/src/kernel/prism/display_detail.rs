// SPDX-License-Identifier: GPL-2.0-only
//! How fine the display mesh of a body is, and the setting of the view for it (#4405).
//!
//! Only the picture uses these limits. No modelling decision reads a display mesh.

use super::mesh::PrismMeshOptions;
use martensite_tkbrep::topods::Shape;
use martensite_tkmath::bnd::BoundingBox3;
use martensite_tktopalgo::brep_bnd_lib::BRepBndLib;

/// Relative chord-error floor as a fraction of bounding-box diagonal for large-scale display models.
/// Preserves `DISPLAY_MESH.chord_error` (0.002) for small parts (diagonal <= 4 units) while preventing
/// multi-million-triangle blowups on multi-metre surfacing models.
pub(crate) const DISPLAY_RELATIVE_CHORD_RATIO: f64 = 5e-4;
/// Above this bounding-box diagonal, relax angular deflection from 0.1 rad to 0.35 rad so
/// multi-span NURBS tensor-product grids (e.g. Rail/Skin panels) stay smooth and bounded.
const DISPLAY_LARGE_MODEL_DIAGONAL: f64 = 50.0;
pub(super) const DISPLAY_LARGE_MODEL_ANGULAR_ERROR: f64 = 0.35;
/// The angles in degrees at the two ends of the setting Draw Precision. With 5 degrees, the outline of
/// a circle that fills the window is less than one pixel from its exact place. The kernel needs 0.1 s
/// for the 10 600 triangles of a ball with 5 degrees, and 10 s for the 265 000 of 1 degree (#4405).
const COARSE_ANGLE: f64 = 20.0;
const FINE_ANGLE: f64 = 5.0;

/// The limits of a display mesh, and how much more a large body can deviate.
///
/// # Example
/// ```
/// use oblikovati_part::{DisplayDetail, PrismMeshOptions};
/// let usual = DisplayDetail::for_precision(DisplayDetail::USUAL_PRECISION);
/// assert_eq!(usual, DisplayDetail::from(PrismMeshOptions::DISPLAY));
/// ```
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DisplayDetail {
    pub(super) limits: PrismMeshOptions,
    /// The part of the length of a body that its mesh can always deviate.
    chord_ratio: f64,
    /// The angle in radians that the mesh of a large body can always have.
    large_angle: f64,
}

impl From<PrismMeshOptions> for DisplayDetail {
    fn from(limits: PrismMeshOptions) -> Self {
        Self {
            limits,
            chord_ratio: DISPLAY_RELATIVE_CHORD_RATIO,
            large_angle: DISPLAY_LARGE_MODEL_ANGULAR_ERROR,
        }
    }
}

impl DisplayDetail {
    /// The setting Draw Precision that gives [`PrismMeshOptions::DISPLAY`].
    pub const USUAL_PRECISION: f64 = 0.5;

    /// The limits for the setting Draw Precision from 0 (coarse) to 1 (fine).
    ///
    /// This is the only place that knows the scale of the setting, which is not decided yet: each
    /// end has 10 times more or less deviation than the middle, and an angle of 20 or 5 degrees.
    ///
    /// # Example
    /// ```
    /// use oblikovati_part::DisplayDetail;
    /// assert_ne!(DisplayDetail::for_precision(1.0), DisplayDetail::for_precision(0.5));
    /// ```
    pub fn for_precision(precision: f64) -> Self {
        let usual = Self::from(PrismMeshOptions::DISPLAY);
        let from_middle = 2.0 * precision.clamp(0.0, 1.0) - 1.0;
        let deviation = 10.0_f64.powf(-from_middle);
        let middle = usual.limits.angular_error;
        let end = if from_middle > 0.0 {
            FINE_ANGLE
        } else {
            COARSE_ANGLE
        };
        let angular_error = middle + (end.to_radians() - middle) * from_middle.abs();
        Self {
            limits: PrismMeshOptions {
                chord_error: usual.limits.chord_error * deviation,
                angular_error,
            },
            chord_ratio: usual.chord_ratio * deviation,
            large_angle: usual.large_angle * (angular_error / middle),
        }
    }

    pub(super) fn effective_chord_error(self, shape: &Shape) -> f64 {
        let chord_error = self.limits.chord_error;
        shape_diagonal(shape).map_or(chord_error, |diagonal| {
            chord_error.max(diagonal * self.chord_ratio)
        })
    }

    /// The limits for `shape`: the mesh of a large body can deviate more.
    pub(super) fn limits_for(self, shape: &Shape) -> PrismMeshOptions {
        let PrismMeshOptions {
            chord_error,
            angular_error,
        } = self.limits;
        let Some(diagonal) = shape_diagonal(shape) else {
            return self.limits;
        };
        let is_large = diagonal > DISPLAY_LARGE_MODEL_DIAGONAL
            || crate::kernel::checked_shape::has_high_span_bspline(shape);
        PrismMeshOptions {
            chord_error: chord_error.max(diagonal * self.chord_ratio),
            angular_error: match is_large {
                true => angular_error.max(self.large_angle),
                false => angular_error,
            },
        }
    }
}

fn shape_diagonal(shape: &Shape) -> Option<f64> {
    let mut bounds = BoundingBox3::default();
    BRepBndLib::add(shape, &mut bounds, false).ok()?;
    let sq = bounds.square_extent();
    if !sq.is_finite() || sq <= 0.0 {
        return None;
    }
    let diag = sq.sqrt();
    (diag.is_finite() && diag > 0.0).then_some(diag)
}

pub(crate) fn effective_chord_error(shape: &Shape, chord_error: f64) -> f64 {
    let limits = PrismMeshOptions {
        chord_error,
        ..PrismMeshOptions::DISPLAY
    };
    DisplayDetail::from(limits).effective_chord_error(shape)
}

#[cfg(test)]
#[path = "display_detail_tests.rs"]
mod tests;
