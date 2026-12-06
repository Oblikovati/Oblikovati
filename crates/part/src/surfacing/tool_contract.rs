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

    /// Check whether two signed normal curvatures (`mm^-1`) pass G2 tolerance (`C1`).
    pub fn passes_g2(self, k1: f64, k2: f64) -> bool {
        if !k1.is_finite() || !k2.is_finite() {
            return false;
        }
        let max_k = k1.abs().max(k2.abs());
        if max_k < 1e-6 {
            return true;
        }
        (k1 - k2).abs() / max_k <= self.curvature_ratio
    }
}

/// Shared Class-A surfacing tool lifecycle state machine (`C4` / `C5`).
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum ClassAToolLifecycle {
    #[default]
    SelectingInputs,
    Preview {
        stale: bool,
    },
    Failed {
        reason: String,
    },
    Committed,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn continuity_degree_and_tolerance_defaults_match_spec() {
        assert_eq!(ContinuityOrder::G0Position.minimum_cross_degree(), 1);
        assert_eq!(ContinuityOrder::G1Tangent.minimum_cross_degree(), 3);
        assert_eq!(ContinuityOrder::G2Curvature.minimum_cross_degree(), 5);
        assert_eq!(ContinuityOrder::G3CurvatureRate.minimum_cross_degree(), 7);

        let tol = ClassAContinuityTolerances::default();
        assert!(tol.passes_g0(0.01));
        assert!(!tol.passes_g0(0.011));
        assert!(tol.passes_g1(0.1));
        assert!(!tol.passes_g1(0.15));
        assert!(tol.passes_g2(0.0, 5e-7));
        assert!(tol.passes_g2(1.0, 0.91));
        assert!(!tol.passes_g2(1.0, 0.85));
    }
}
