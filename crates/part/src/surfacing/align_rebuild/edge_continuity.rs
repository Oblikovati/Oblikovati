// SPDX-License-Identifier: GPL-2.0-only
//! How smooth two surfaces are along a common edge (Milestone M49 P2, #4254, #4405).

use super::align_both::AlignSide;
#[cfg(test)]
use super::surface_align_helpers::continuity_rank;
use super::surface_align_helpers::edge_curve_end;
use super::surface_align_refine::{closest_param_on_curve_norm, extract_boundary_curve};
use crate::surfacing::{
    blend_curve::{CurveEnd, CurveJunctionContinuity},
    curves::NurbsCurve3D,
    primary_surfaces::NurbsSurfacePatch,
    surface_jet::SurfaceJet,
    surface_joint::JointDifference,
    symmetry::SurfaceBoundaryEdge,
    tool_contract::{ClassAContinuityTolerances, ContinuityOrder},
};
use crate::vec3;
use serde::{Deserialize, Serialize};

const MM_PER_CM: f64 = 10.0;
const HALF_TURN_DEG: f64 = 180.0;

/// Aggregated worst-case continuity metrics measured along a shared surface edge.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SurfaceEdgeContinuityReport {
    /// Number of parameter samples evaluated along the shared edge.
    pub samples: usize,
    /// Maximum Euclidean position gap across the edge in millimetres (`cm * 10`).
    pub max_position_gap_mm: f64,
    /// Maximum angle between the surfaces in degrees (`0.0..=180.0`, 180 for a fold).
    pub max_tangent_angle_deg: f64,
    /// Maximum difference of the normal curvatures across the edge, as a part of the larger one.
    pub max_curvature_rel_err: f64,
    /// Maximum difference of the curvature rates across the edge, as a part of the larger one.
    pub max_curvature_rate_rel_err: f64,
}

impl SurfaceEdgeContinuityReport {
    /// Return whether every sampled point along the edge satisfies `order` within `tolerances`.
    ///
    /// # Example
    /// `report.meets(ContinuityOrder::G2Curvature, ClassAContinuityTolerances::default())`
    #[cfg(test)]
    pub fn meets(&self, order: ContinuityOrder, tolerances: ClassAContinuityTolerances) -> bool {
        // `None` is a free edge, which is below G0.
        continuity_rank(order) <= continuity_rank(self.reached(tolerances))
    }

    /// The highest continuity at each sampled point, or `FreeBoundary` for an open edge.
    ///
    /// # Example
    /// `let level = report.reached(ClassAContinuityTolerances::default());`
    pub fn reached(&self, tolerances: ClassAContinuityTolerances) -> ContinuityOrder {
        tolerances.reached([
            self.max_position_gap_mm,
            self.max_tangent_angle_deg,
            self.max_curvature_rel_err,
            self.max_curvature_rate_rel_err,
        ])
    }
}

/// Measure worst-case G0/G1/G2/G3 continuity between `(master, master_edge)` and
/// `(slave, slave_edge)` across `samples` evenly spaced parameter stations along the edge.
/// Example: `let report = measure_surface_edge_continuity(&m, SurfaceBoundaryEdge::UMax, &s, SurfaceBoundaryEdge::UMin, 17)?;`.
pub fn measure_surface_edge_continuity(
    master: &NurbsSurfacePatch,
    master_edge: SurfaceBoundaryEdge,
    slave: &NurbsSurfacePatch,
    slave_edge: SurfaceBoundaryEdge,
    samples: usize,
) -> Result<SurfaceEdgeContinuityReport, String> {
    let sides = [(master, master_edge), (slave, slave_edge)];
    measure_part_of_edge(sides, [0.0, 1.0], samples)
}

/// As `measure_surface_edge_continuity`, for the part of the edge of the second surface between two
/// fractions of its parameter domain.
///
/// # Example
/// `let report = measure_part_of_edge([(&m, UMax), (&s, UMin)], [0.25, 0.75], 17)?;`
pub fn measure_part_of_edge(
    [first, second]: [AlignSide<'_>; 2],
    [start, end]: [f64; 2],
    samples: usize,
) -> Result<SurfaceEdgeContinuityReport, String> {
    let n = samples.max(2);
    let first = EdgeOfSurface::new(first.0, first.1)?;
    let second = EdgeOfSurface::new(second.0, second.1)?;
    let parts = (0..n).map(|i| start + (end - start) * i as f64 / (n - 1) as f64);
    let mut report = zero_continuity_report(n);
    // A corner where the edges of a surface meet in one point has no tangent plane.
    let measured = parts.filter(|part| merge_place(&mut report, &first, (&second, *part)));
    match measured.count() {
        0 => Err("surface edge: expected a tangent plane at one of its places, found none".into()),
        _ => Ok(report),
    }
}

/// Add the differences at one place of the second edge. False where a surface has no tangent plane.
fn merge_place(
    report: &mut SurfaceEdgeContinuityReport,
    first: &EdgeOfSurface<'_>,
    (second, part): (&EdgeOfSurface<'_>, f64),
) -> bool {
    let place = second.point(part);
    let beside = closest_param_on_curve_norm(&first.curve, place);
    let gap = vec3::dist(first.point(beside), place) * MM_PER_CM;
    report.max_position_gap_mm = report.max_position_gap_mm.max(gap);
    let found = joint(first, beside, second, part);
    found.map(|found| merge_joint(report, found)).is_some()
}

/// One side of a surface, and the curve there.
struct EdgeOfSurface<'a> {
    surface: &'a NurbsSurfacePatch,
    side: SurfaceBoundaryEdge,
    curve: NurbsCurve3D,
}

impl<'a> EdgeOfSurface<'a> {
    fn new(surface: &'a NurbsSurfacePatch, side: SurfaceBoundaryEdge) -> Result<Self, String> {
        Ok(Self {
            surface,
            side,
            curve: extract_boundary_curve(surface, side)?,
        })
    }

    fn parameter(&self, part: f64) -> f64 {
        let (start, end) = self.curve.domain();
        start + part * (end - start)
    }

    fn point(&self, part: f64) -> [f64; 3] {
        self.curve.eval(self.parameter(part))
    }

    fn jet(&self, part: f64) -> SurfaceJet {
        let along = self.parameter(part);
        let ((u0, u1), (v0, v1)) = (self.surface.u_domain(), self.surface.v_domain());
        let uv = match self.side {
            SurfaceBoundaryEdge::UMin => [u0, along],
            SurfaceBoundaryEdge::UMax => [u1, along],
            SurfaceBoundaryEdge::VMin => [along, v0],
            SurfaceBoundaryEdge::VMax => [along, v1],
        };
        SurfaceJet::of_patch(self.surface, uv)
    }

    /// The unit direction in the surface that is square to the edge and goes into the surface.
    fn inward(&self, jet: &SurfaceJet) -> Option<[f64; 3]> {
        let [du, dv] = jet.first;
        let (along, across) = match self.side {
            SurfaceBoundaryEdge::UMin | SurfaceBoundaryEdge::UMax => (dv, du),
            SurfaceBoundaryEdge::VMin | SurfaceBoundaryEdge::VMax => (du, dv),
        };
        let square = vec3::normalize(vec3::cross(jet.normal()?, along), 0.0)?;
        let is_inward =
            (vec3::dot(square, across) > 0.0) == (edge_curve_end(self.side) == CurveEnd::Start);
        Some(vec3::scale(square, if is_inward { 1.0 } else { -1.0 }))
    }
}

/// The difference at one place. A fold has two equal tangent planes, but the second surface goes
/// back over the first one.
fn joint(
    first: &EdgeOfSurface<'_>,
    beside: f64,
    second: &EdgeOfSurface<'_>,
    part: f64,
) -> Option<JointDifference> {
    let (a, b) = (first.jet(beside), second.jet(part));
    let (into_first, into_second) = (first.inward(&a)?, second.inward(&b)?);
    let mut found = JointDifference::between(&a, &b, into_second)?;
    if vec3::dot(into_first, into_second) > 0.0 {
        found.angle_deg = HALF_TURN_DEG - found.angle_deg;
    }
    Some(found)
}

pub(super) fn zero_continuity_report(samples: usize) -> SurfaceEdgeContinuityReport {
    SurfaceEdgeContinuityReport {
        samples,
        max_position_gap_mm: 0.0,
        max_tangent_angle_deg: 0.0,
        max_curvature_rel_err: 0.0,
        max_curvature_rate_rel_err: 0.0,
    }
}

fn merge_joint(report: &mut SurfaceEdgeContinuityReport, found: JointDifference) {
    let raise = |value: &mut f64, other: f64| *value = value.max(other);
    raise(&mut report.max_tangent_angle_deg, found.angle_deg);
    raise(&mut report.max_curvature_rel_err, found.curvature_ratio);
    raise(&mut report.max_curvature_rate_rel_err, found.rate_ratio);
}

/// Add the differences between two curve ends.
///
/// Example: `merge_junction_max(&mut report, &junction);`
pub(super) fn merge_junction_max(
    report: &mut SurfaceEdgeContinuityReport,
    found: &CurveJunctionContinuity,
) {
    report.max_position_gap_mm = report.max_position_gap_mm.max(found.position_gap_mm);
    let found = JointDifference {
        angle_deg: found.tangent_angle_deg,
        curvature_ratio: found.curvature_relative_dev,
        rate_ratio: found.curvature_rate_relative_dev,
        ..JointDifference::default()
    };
    merge_joint(report, found);
}
