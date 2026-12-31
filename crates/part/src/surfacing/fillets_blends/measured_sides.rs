// SPDX-License-Identifier: GPL-2.0-only
//! The continuity that a surface fillet has with its two surfaces, measured on the result (#4405).

use super::super::{
    align_rebuild::surface_align::extract_cross_isoparm, primary_surfaces::NurbsSurfacePatch,
    symmetry::SurfaceBoundaryEdge, tool_contract::ClassAContinuityTolerances,
    tool_contract::ContinuityOrder, trim_extend::cos::closest_point_on_patch,
};
use super::fillet_solver::surface_normal_curvature;
use super::surface_fillet::{SurfaceFilletSpec, build_fillet_patch_and_stations, requested_orders};
use crate::vec3;

/// The number of places along the fillet.
const STATIONS: usize = 17;
/// tol:curvature - 1e-6 / cm; a smaller curvature is the noise of a flat surface.
const FLAT: f64 = 1e-6;

/// The requested and the measured continuity of one side.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FilletSide {
    pub requested: ContinuityOrder,
    /// G2 is the highest result, because the rate of the curvature is not measured.
    pub achieved: ContinuityOrder,
    pub max_angle_deg: f64,
    /// The largest difference of the normal curvatures as a part of the larger one.
    pub max_curvature_diff: f64,
}

/// Measure both sides of the fillet of `spec`.
///
/// # Example
/// `let [first, second] = measured_sides(&spec)?;`
pub fn measured_sides(spec: &SurfaceFilletSpec) -> Result<[FilletSide; 2], String> {
    let (fillet, _) = build_fillet_patch_and_stations(spec)?;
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
    let (mut angle, mut curvature) = (0.0_f64, 0.0_f64);
    for i in 0..STATIONS {
        let place = i as f64 / (STATIONS - 1) as f64;
        let (turn, bend) = joint(fillet, edge, surface, place)?;
        (angle, curvature) = (angle.max(turn), curvature.max(bend));
    }
    Ok(FilletSide {
        requested,
        achieved: reached(angle, curvature),
        max_angle_deg: angle,
        max_curvature_diff: curvature,
    })
}

fn reached(angle: f64, curvature: f64) -> ContinuityOrder {
    let limits = ClassAContinuityTolerances::default();
    if !limits.passes_g1(angle) {
        return ContinuityOrder::G0Position;
    }
    if curvature > limits.curvature_ratio {
        return ContinuityOrder::G1Tangent;
    }
    ContinuityOrder::G2Curvature
}

/// The end of a section that is on `edge` of the fillet.
fn end_at(edge: SurfaceBoundaryEdge, (first, last): (f64, f64)) -> f64 {
    match edge {
        SurfaceBoundaryEdge::VMin => first,
        _ => last,
    }
}

/// The angle in degrees and the relative difference of the curvatures across the edge at `place`.
fn joint(
    fillet: &NurbsSurfacePatch,
    edge: SurfaceBoundaryEdge,
    surface: &NurbsSurfacePatch,
    place: f64,
) -> Result<(f64, f64), String> {
    let section = extract_cross_isoparm(fillet, edge, place)?;
    let end = end_at(edge, section.domain());
    let point = section.eval(end);
    let [u, v] = closest_point_on_patch(surface, point, None);
    let missing = || format!("a normal at the edge of the fillet near {point:?} cm: it has none");
    let normal = surface.normal(u, v).ok_or_else(missing)?;
    let across = section.unit_tangent(end).ok_or_else(missing)?;
    let (u0, u1) = fillet.u_domain();
    let own = fillet.normal(u0 + place * (u1 - u0), end);
    let angle = angle_between(own.ok_or_else(missing)?, normal);
    let expected = surface_normal_curvature(surface, u, v, across, 1.0);
    let bends = [section.curvature_vector(end), expected].map(|bend| vec3::dot(bend, normal));
    Ok((angle, relative_difference(bends[0], bends[1])))
}

/// The angle between two lines: a normal can point to each side.
fn angle_between(a: [f64; 3], b: [f64; 3]) -> f64 {
    vec3::norm(vec3::cross(a, b))
        .atan2(vec3::dot(a, b).abs())
        .to_degrees()
}

fn relative_difference(a: f64, b: f64) -> f64 {
    let largest = a.abs().max(b.abs());
    match largest < FLAT {
        true => 0.0,
        false => (a - b).abs() / largest,
    }
}
