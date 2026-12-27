// SPDX-License-Identifier: GPL-2.0-only
use std::error::Error;

/// Two setback lengths, a distance and angle in radians, or a tangent arc radius in working units.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum SketchCornerSize {
    Chamfer([f64; 2]),
    ChamferDistanceAngle { distance: f64, angle: f64 },
    Fillet(f64),
}
/// Constructed trim points and an optional arc center and direction.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SketchCornerSeed {
    pub endpoints: [[f64; 2]; 2],
    pub arc: Option<([f64; 2], bool)>,
}
/// Injected geometry constructor for the selected corner branch.
pub trait SketchCornerConstruction {
    /// Construct within both finite source segments and check metric residuals against the supplied bound.
    /// Example: `backend.construct_corner(points, size, bound)?`.
    fn construct_corner(
        &self,
        points: [[f64; 2]; 3],
        size: SketchCornerSize,
        maximum_residual: f64,
    ) -> Result<SketchCornerSeed, Box<dyn Error>>;
}
