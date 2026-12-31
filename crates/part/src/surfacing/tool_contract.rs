// SPDX-License-Identifier: GPL-2.0-only
//! Shared Class-A surface tool contract (`common-class-a-surface-tool` C1-C6, #4248).

use serde::{Deserialize, Serialize};

/// Boundary continuity order shared across Class-A surfacing tools (`common-class-a-surface-tool`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum ContinuityOrder {
    #[default]
    G0Position,
    G1Tangent,
    G2Curvature,
    G3CurvatureRate,
    ImpliedTangent,
    ImpliedCurvature,
    FreeBoundary,
}

impl ContinuityOrder {
    /// Minimum cross-boundary NURBS degree when Explicit Control is off (`C3`).
    /// Example: `ContinuityOrder::G2Curvature.minimum_cross_degree() == 5`.
    pub fn minimum_cross_degree(self) -> u32 {
        match self {
            Self::FreeBoundary | Self::G0Position => 1,
            Self::G1Tangent | Self::ImpliedTangent => 3,
            Self::G2Curvature | Self::ImpliedCurvature => 5,
            Self::G3CurvatureRate => 7,
        }
    }
}

/// Output patch topology structure for Class-A surfacing tools (`C3`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum SurfaceStructureMode {
    SingleSurface,
    #[default]
    MultipleSurfaces,
    Bezier,
}

/// Default document-level continuity check tolerances (`C1`).
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ClassAContinuityTolerances {
    /// G0 3D edge gap threshold in millimetres (default `0.01`).
    pub position_mm: f64,
    /// G1 surface-normal angle threshold in degrees (default `0.1`).
    pub tangent_deg: f64,
    /// G2 relative normal-curvature difference ratio (default `0.1` = 10%).
    pub curvature_ratio: f64,
    /// G3 relative curvature-derivative difference ratio (default `0.1` = 10%).
    pub curvature_rate_ratio: f64,
}

impl Default for ClassAContinuityTolerances {
    fn default() -> Self {
        Self {
            position_mm: 0.01,
            tangent_deg: 0.1,
            curvature_ratio: 0.1,
            curvature_rate_ratio: 0.1,
        }
    }
}

impl ClassAContinuityTolerances {
    /// Check whether a measured G0 gap (mm) passes tolerance.
    pub fn passes_g0(self, gap_mm: f64) -> bool {
        gap_mm.is_finite() && gap_mm.abs() <= self.position_mm
    }

    /// Check whether a measured G1 normal angle (degrees) passes tolerance.
    pub fn passes_g1(self, angle_deg: f64) -> bool {
        angle_deg.is_finite() && angle_deg.abs() <= self.tangent_deg
    }

    /// Check whether a measured G2 curvature difference (ratio) passes tolerance.
    pub fn passes_g2(self, ratio: f64) -> bool {
        ratio.is_finite() && ratio.abs() <= self.curvature_ratio
    }

    /// Check whether a measured G3 curvature-rate difference (ratio) passes tolerance.
    pub fn passes_g3(self, ratio: f64) -> bool {
        ratio.is_finite() && ratio.abs() <= self.curvature_rate_ratio
    }

    /// The highest continuity that all these differences permit, or `FreeBoundary` when the two
    /// sides do not touch. The differences are the gap (mm), the angle (degrees), and the ratios of
    /// the curvature and of its rate.
    ///
    /// Example: `tolerances.reached([0.0, 0.0, 0.5, 0.0]) == ContinuityOrder::G1Tangent`.
    pub fn reached(self, [gap, angle, curvature, rate]: [f64; 4]) -> ContinuityOrder {
        let levels = [
            (self.passes_g0(gap), ContinuityOrder::G0Position),
            (self.passes_g1(angle), ContinuityOrder::G1Tangent),
            (self.passes_g2(curvature), ContinuityOrder::G2Curvature),
            (self.passes_g3(rate), ContinuityOrder::G3CurvatureRate),
        ];
        let met = levels.into_iter().take_while(|(passes, _)| *passes);
        met.last()
            .map_or(ContinuityOrder::FreeBoundary, |(_, order)| order)
    }
}

#[cfg(test)]
#[path = "tool_contract_tests.rs"]
mod tests;
