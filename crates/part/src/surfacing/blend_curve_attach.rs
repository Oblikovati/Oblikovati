// SPDX-License-Identifier: GPL-2.0-only
//! Closest-endpoint attachment and per-side continuity/scale/flip options for Class-A Blend Curves
//! (Milestone M49, #4250, UI-COMPARE §5).

use super::blend_curve::{BlendCurveSpec, BlendEndpointState, CurveEnd, build_blend_curve};
use super::curves::NurbsCurve3D;
use super::tool_contract::ContinuityOrder;
use crate::vec3;
use serde::{Deserialize, Serialize};

/// Per-side continuity, tangent/curvature scale, and flip options for blending two 3D NURBS curves.
///
/// Supports backwards-compatible deserialization from legacy single `continuity` / `scale` fields
/// via `#[serde(default)]`, defaulting to `G1Tangent` and `1.0` scale on both sides (Alias parity).
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BlendBetweenCurvesOptions {
    /// Legacy single-continuity fallback when `start_continuity` / `end_continuity` are omitted.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub continuity: Option<ContinuityOrder>,
    /// Legacy single-scale fallback when `start_scale` / `end_scale` are omitted.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub scale: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub start_continuity: Option<ContinuityOrder>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub end_continuity: Option<ContinuityOrder>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub start_scale: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub end_scale: Option<f64>,
    #[serde(default)]
    pub flip_start: bool,
    #[serde(default)]
    pub flip_end: bool,
    /// Optional explicit attachment end on curve A (`None` = auto closest-endpoint pairing).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub end_a: Option<CurveEnd>,
    /// Optional explicit attachment end on curve B (`None` = auto closest-endpoint pairing).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub end_b: Option<CurveEnd>,
}

impl Default for BlendBetweenCurvesOptions {
    fn default() -> Self {
        Self {
            continuity: None,
            scale: None,
            start_continuity: Some(ContinuityOrder::G1Tangent),
            end_continuity: Some(ContinuityOrder::G1Tangent),
            start_scale: Some(1.0),
            end_scale: Some(1.0),
            flip_start: false,
            flip_end: false,
            end_a: None,
            end_b: None,
        }
    }
}

impl BlendBetweenCurvesOptions {
    /// Resolve the effective continuity on the start (curve A) side (default: `G1Tangent`).
    pub fn effective_start_continuity(&self) -> ContinuityOrder {
        self.start_continuity
            .or(self.continuity)
            .unwrap_or(ContinuityOrder::G1Tangent)
    }

    /// Resolve the effective continuity on the end (curve B) side (default: `G1Tangent`).
    pub fn effective_end_continuity(&self) -> ContinuityOrder {
        self.end_continuity
            .or(self.continuity)
            .unwrap_or(ContinuityOrder::G1Tangent)
    }

    /// Resolve the effective tangent/curvature scale on the start side (default: `1.0`).
    pub fn effective_start_scale(&self) -> f64 {
        self.start_scale.or(self.scale).unwrap_or(1.0)
    }

    /// Resolve the effective tangent/curvature scale on the end side (default: `1.0`).
    pub fn effective_end_scale(&self) -> f64 {
        self.end_scale.or(self.scale).unwrap_or(1.0)
    }
}

/// Output of `build_blend_between_curves`: the blend curve and the resolved attachment ends.
#[derive(Clone, Debug, PartialEq)]
pub struct BlendBetweenCurvesResult {
    pub curve: NurbsCurve3D,
    pub end_a: CurveEnd,
    pub end_b: CurveEnd,
}

/// Choose the closest pair of endpoints `(end_a, end_b)` between `curve_a` and `curve_b`.
///
/// Ties break deterministically in order `(End, Start)`, `(End, End)`, `(Start, Start)`, `(Start, End)`.
pub fn closest_curve_endpoints(
    curve_a: &NurbsCurve3D,
    curve_b: &NurbsCurve3D,
) -> (CurveEnd, CurveEnd) {
    let (a0, a1) = curve_a.domain();
    let (b0, b1) = curve_b.domain();
    let pa_start = curve_a.eval(a0);
    let pa_end = curve_a.eval(a1);
    let pb_start = curve_b.eval(b0);
    let pb_end = curve_b.eval(b1);

    let candidates = [
        (CurveEnd::End, CurveEnd::Start, vec3::dist(pa_end, pb_start)),
        (CurveEnd::End, CurveEnd::End, vec3::dist(pa_end, pb_end)),
        (
            CurveEnd::Start,
            CurveEnd::Start,
            vec3::dist(pa_start, pb_start),
        ),
        (
            CurveEnd::Start,
            CurveEnd::End,
            vec3::dist(pa_start, pb_end),
        ),
    ];

    let mut best = (CurveEnd::End, CurveEnd::Start);
    let mut best_dist = f64::INFINITY;
    for (ea, eb, d) in candidates {
        if d + crate::tolerances::SINGULARITY_TOL < best_dist {
            best_dist = d;
            best = (ea, eb);
        }
    }
    best
}

/// Build a Class-A blend curve between `curve_a` and `curve_b` using closest-endpoint attachment
/// by default, outward-facing tangents (no reverse loops), and independent per-side continuity/scale/flip.
pub fn build_blend_between_curves(
    curve_a: &NurbsCurve3D,
    curve_b: &NurbsCurve3D,
    options: &BlendBetweenCurvesOptions,
) -> Result<BlendBetweenCurvesResult, String> {
    let (auto_a, auto_b) = closest_curve_endpoints(curve_a, curve_b);
    let end_a = options.end_a.unwrap_or(auto_a);
    let end_b = options.end_b.unwrap_or(auto_b);

    let mut start = BlendEndpointState::from_curve_start(curve_a, end_a)?;
    let mut end = BlendEndpointState::from_curve_end(curve_b, end_b)?;
    if options.flip_start {
        start = start.flipped_tangent();
    }
    if options.flip_end {
        end = end.flipped_tangent();
    }

    let spec = BlendCurveSpec {
        start,
        end,
        continuity_a: options.effective_start_continuity(),
        continuity_b: options.effective_end_continuity(),
        scale_a: options.effective_start_scale(),
        scale_b: options.effective_end_scale(),
    };
    let curve = build_blend_curve(&spec)?;
    Ok(BlendBetweenCurvesResult {
        curve,
        end_a,
        end_b,
    })
}

#[cfg(test)]
#[path = "blend_curve_attach_tests.rs"]
mod tests;
