// SPDX-License-Identifier: GPL-2.0-only
//! The tapers of the two sides of an extrusion (#4424).
use super::*;
use crate::history::DocumentSnapshot;

impl SketchPrismDefinition {
    /// Inspect the taper of the second side. Without one, the two sides have the same taper.
    ///
    /// # Example
    /// ```ignore
    /// # use oblikovati_part::feature::sketch_prism::SketchPrismDefinition;
    /// # fn inspect(def: &SketchPrismDefinition) { let _taper_b = def.second_taper(); }
    /// ```
    pub fn second_taper(&self) -> Option<DatumAngle> {
        self.second_taper
    }

    /// Give the second side of a two-sided extrusion its own taper; a taper of zero is a value.
    ///
    /// # Example
    /// ```ignore
    /// # use oblikovati_part::feature::{sketch_prism::SketchPrismDefinition, work_geometry::DatumAngle};
    /// # fn update(def: SketchPrismDefinition, angle: DatumAngle) { let _b = def.with_second_taper(Some(angle)); }
    /// ```
    pub fn with_second_taper(
        mut self,
        angle: Option<DatumAngle>,
    ) -> Result<Self, SketchPrismError> {
        self.second_taper = angle;
        validation::validate_sources(&self).map_err(|cause| self.decline(cause))?;
        Ok(self)
    }

    /// The angles of the first side and of the second side, in radians.
    pub(super) fn taper_angles(
        &self,
        snapshot: &DocumentSnapshot,
    ) -> Result<[f64; 2], SketchPrismError> {
        let resolve = |source: DatumAngle| {
            let angle = source.resolve(&snapshot.parameters);
            let angle = angle.map_err(|cause| SketchPrismCause::Definition(cause.to_string()));
            let angle = angle.map_err(|cause| self.decline(cause))?;
            validation::require_taper_angle(angle).map_err(|cause| self.decline(cause))?;
            Ok(angle)
        };
        let first = self.taper.map_or(Ok(0.), resolve)?;
        let second = self.second_taper.map_or(Ok(first), resolve)?;
        Ok([first, second])
    }

    /// The angle on the side that the sweep goes to, and the angle on the side behind the profile.
    ///
    /// A sweep between two bounds always goes along the normal, also when the first side is the
    /// other one.
    pub(super) fn swept_tapers(&self, [first, second]: [f64; 2]) -> [f64; 2] {
        let is_reversed = matches!(self.extent, Some(SketchPrismExtent::Directional { .. }))
            && self.direction == SketchPrismDirection::Negative
            && self.has_second_side();
        match is_reversed {
            true => [second, first],
            false => [first, second],
        }
    }

    /// Two distances, or two end conditions. The two sides of a symmetric sweep are one input.
    pub(super) fn has_second_side(&self) -> bool {
        let second = matches!(
            self.extent,
            Some(SketchPrismExtent::Directional {
                second: Some(_),
                ..
            })
        );
        second || self.second_depth.is_some()
    }
}

/// The distance from the start of the sweep to the profile, for a tapered sweep that goes through
/// the profile. The sides of such a sweep lean from the profile, and not from one end.
pub(super) fn neutral_distance(profile: f64, depth: f64, tapers: [f64; 2]) -> Option<f64> {
    let is_inside = profile * depth > 0. && profile.abs() < depth.abs();
    (is_inside && tapers != [0.; 2]).then_some(profile)
}
