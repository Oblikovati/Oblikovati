// SPDX-License-Identifier: GPL-2.0-only
//! How smooth two surfaces are at a common point. Each tool that tells a continuity uses this
//! function: the fillet, Align Surface, and the continuity checks (#4405).

use super::surface_jet::{SurfaceJet, section_curvature, section_curvature_rate};
use crate::vec3::{cross, dot, norm, scale};

/// tol:curvature - 1e-6 / cm; a smaller curvature is the noise of a flat surface.
const FLAT: f64 = 1e-6;

/// The differences of two surfaces at a common point.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) struct JointDifference {
    /// The angle between the two normals, without their orientation: 0 to 90 degrees.
    pub(crate) angle_deg: f64,
    /// The difference of the normal curvatures as a part of the larger one.
    pub(crate) curvature_ratio: f64,
    /// The difference of the curvature rates as a part of the larger one.
    pub(crate) rate_ratio: f64,
    /// The normal curvature (1/cm) of each surface across the joint, positive to the side of the
    /// normal of the first one.
    pub(crate) curvatures: [f64; 2],
}

impl JointDifference {
    /// Compare two surfaces on their sections in the direction `across` the joint. `None` where one
    /// of them has no tangent plane.
    ///
    /// # Example
    /// `let found = JointDifference::between(&first, &second, [1.0, 0.0, 0.0])?;`
    pub(crate) fn between(
        first: &SurfaceJet,
        second: &SurfaceJet,
        across: [f64; 3],
    ) -> Option<Self> {
        let (normal, other) = (first.normal()?, second.normal()?);
        // Two surfaces that continue each other can have opposite normals.
        let other = scale(other, if dot(normal, other) < 0.0 { -1.0 } else { 1.0 });
        let bends = [(first, normal), (second, other)].map(|(jet, up)| {
            let curvature = section_curvature(jet, up, across)?;
            Some([curvature, section_curvature_rate(jet, up, across)?])
        });
        let [[bend, rate], [other_bend, other_rate]] = [bends[0]?, bends[1]?];
        let angle = norm(cross(normal, other)).atan2(dot(normal, other));
        let (curvatures, rates) = ([bend, other_bend], [rate, other_rate]);
        Some(Self::of_sections(angle.to_degrees(), curvatures, rates))
    }

    /// The difference of two sections with these curvatures (1/cm) and curvature rates (1/cm²).
    ///
    /// Example: `JointDifference::of_sections(0.0, [2.0, 1.0], [0.0; 2]).curvature_ratio` is `0.5`.
    pub(crate) fn of_sections(angle_deg: f64, curvatures: [f64; 2], rates: [f64; 2]) -> Self {
        Self {
            angle_deg,
            curvature_ratio: relative_difference(curvatures),
            rate_ratio: relative_difference(rates),
            curvatures,
        }
    }

    /// The larger one of each difference, and the curvatures with the larger difference.
    pub(crate) fn worst(self, other: Self) -> Self {
        let is_first = self.curvature_ratio >= other.curvature_ratio;
        Self {
            curvatures: if is_first { self } else { other }.curvatures,
            angle_deg: self.angle_deg.max(other.angle_deg),
            curvature_ratio: self.curvature_ratio.max(other.curvature_ratio),
            rate_ratio: self.rate_ratio.max(other.rate_ratio),
        }
    }
}

/// The difference as a part of the larger value, and 0 for two values that are only noise.
///
/// Example: `relative_difference([2.0, 1.0])` is `0.5`.
pub(crate) fn relative_difference([a, b]: [f64; 2]) -> f64 {
    let largest = a.abs().max(b.abs());
    match largest < FLAT {
        true => 0.0,
        false => (a - b).abs() / largest,
    }
}

#[cfg(test)]
#[path = "surface_joint_tests.rs"]
mod tests;
