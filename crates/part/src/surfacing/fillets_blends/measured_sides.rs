// SPDX-License-Identifier: GPL-2.0-only
//! The continuity that a surface fillet has with its two surfaces, measured on the result (#4405).

use super::super::{
    align_rebuild::surface_align::extract_cross_isoparm, primary_surfaces::NurbsSurfacePatch,
    surface_jet::SurfaceJet, surface_joint::JointDifference, symmetry::SurfaceBoundaryEdge,
    tool_contract::ClassAContinuityTolerances, tool_contract::ContinuityOrder,
    trim_extend::cos::closest_point_on_patch,
};
use super::surface_fillet::{SurfaceFilletSpec, build_fillet_patch_and_path, requested_orders};
use crate::vec3;

/// The number of places along the fillet.
const STATIONS: usize = 17;
const MM_PER_CM: f64 = 10.0;

/// The requested and the measured continuity of one side.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FilletSide {
    pub requested: ContinuityOrder,
    /// `FreeBoundary` when the fillet does not touch its surface.
    pub achieved: ContinuityOrder,
    pub max_angle_deg: f64,
    /// The largest difference of the normal curvatures as a part of the larger one.
    pub max_curvature_diff: f64,
    /// The largest difference of the curvature rates as a part of the larger one.
    pub max_rate_diff: f64,
}

/// Measure both sides of the fillet of `spec`.
///
/// # Example
/// `let [first, second] = measured_sides(&spec)?;`
pub fn measured_sides(spec: &SurfaceFilletSpec) -> Result<[FilletSide; 2], String> {
    let (fillet, _) = build_fillet_patch_and_path(spec)?;
    let [first, second] = requested_orders(spec);
    Ok([
        side(&fillet, SurfaceBoundaryEdge::VMin, &spec.surface_a, first)?,
        side(&fillet, SurfaceBoundaryEdge::VMax, &spec.surface_b, second)?,
    ])
}

fn side(
    fillet: &NurbsSurfacePatch,
    edge: SurfaceBoundaryEdge,
    surface: &NurbsSurfacePatch,
    requested: ContinuityOrder,
) -> Result<FilletSide, String> {
    let (mut gap, mut worst) = (0.0_f64, JointDifference::default());
    for i in 0..STATIONS {
        let place = i as f64 / (STATIONS - 1) as f64;
        let (apart, found) = joint(fillet, edge, surface, place)?;
        (gap, worst) = (gap.max(apart), worst.worst(found));
    }
    Ok(FilletSide::new(requested, gap * MM_PER_CM, worst))
}

impl FilletSide {
    fn new(requested: ContinuityOrder, gap_mm: f64, worst: JointDifference) -> Self {
        let found = [
            gap_mm,
            worst.angle_deg,
            worst.curvature_ratio,
            worst.rate_ratio,
        ];
        Self {
            requested,
            achieved: ClassAContinuityTolerances::default().reached(found),
            max_angle_deg: worst.angle_deg,
            max_curvature_diff: worst.curvature_ratio,
            max_rate_diff: worst.rate_ratio,
        }
    }
}

/// The end of a section that is on `edge` of the fillet.
fn end_at(edge: SurfaceBoundaryEdge, (first, last): (f64, f64)) -> f64 {
    match edge {
        SurfaceBoundaryEdge::VMin => first,
        _ => last,
    }
}

/// The gap in cm and the difference of the two surfaces across the edge at `place`.
fn joint(
    fillet: &NurbsSurfacePatch,
    edge: SurfaceBoundaryEdge,
    surface: &NurbsSurfacePatch,
    place: f64,
) -> Result<(f64, JointDifference), String> {
    let section = extract_cross_isoparm(fillet, edge, place)?;
    let end = end_at(edge, section.domain());
    let point = section.eval(end);
    let uv = closest_point_on_patch(surface, point, None);
    let missing = || format!("a normal at the edge of the fillet near {point:?} cm: it has none");
    let across = section.unit_tangent(end).ok_or_else(missing)?;
    let (u0, u1) = fillet.u_domain();
    let own = SurfaceJet::of_patch(fillet, [u0 + place * (u1 - u0), end]);
    let other = SurfaceJet::of_patch(surface, uv);
    let found = JointDifference::between(&own, &other, across).ok_or_else(missing)?;
    Ok((vec3::dist(point, surface.eval(uv[0], uv[1])), found))
}
