// SPDX-License-Identifier: GPL-2.0-only
//! Proportional falloff curves for NURBS control-vertex (CV) sculpting (#4249).

use serde::{Deserialize, Serialize};
use std::f64::consts::PI;

/// Falloff curve for proportional CV modification (`cv-proportional-modification`, `soft-proportional-modification`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum ProportionalFalloff {
    #[default]
    Linear,
    Smooth,
    Bell,
}

impl ProportionalFalloff {
    /// Evaluate normalized influence weight in `[0.0, 1.0]` at Euclidean `distance` within `radius`.
    /// Example: `ProportionalFalloff::Linear.weight(2.5, 5.0) == 0.5`.
    pub fn weight(self, distance: f64, radius: f64) -> f64 {
        if !distance.is_finite() || !radius.is_finite() || radius <= 0.0 {
            return if distance == 0.0 { 1.0 } else { 0.0 };
        }
        if distance <= 0.0 {
            return 1.0;
        }
        if distance >= radius {
            return 0.0;
        }
        let t = (distance / radius).clamp(0.0, 1.0);
        let s = 1.0 - t;
        match self {
            Self::Linear => s,
            Self::Smooth => s * s * (3.0 - 2.0 * s),
            Self::Bell => 0.5 * (1.0 + (PI * t).cos()),
        }
    }
}
