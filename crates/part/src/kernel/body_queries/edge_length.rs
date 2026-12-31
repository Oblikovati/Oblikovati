// SPDX-License-Identifier: GPL-2.0-only
//! The exact length of a part of an edge (#4405).

use super::differential::edge_curve_and_range;
use martensite_tkbrep::topods::Shape;
use martensite_tkg3d::adaptor3d::Adaptor3dCurve;
use martensite_tkgeombase::gcpnts::AbscissaPoint;

/// The error of an integral in cm, which is less than one part in a million of 1 mm.
const LENGTH_ERROR_CM: f64 = 1.0e-8; // tol:integration

/// The length in cm from the start of an edge to the `part` (0 to 1) of its parameter range.
pub(crate) fn length_to(edge: &Shape, part: f64) -> Result<f64, String> {
    let (curve, start, end) = edge_curve_and_range(edge)?;
    let curve: &dyn Adaptor3dCurve = &curve;
    let to = start + (end - start) * part;
    AbscissaPoint::length_between_with_tolerance(curve, start, to, LENGTH_ERROR_CM)
        .map_err(|cause| format!("length to the part {part} of an edge: {cause}"))
}

/// The part (0 to 1) of the parameter range that is `length` cm along the edge from its start.
pub(crate) fn part_at_length(edge: &Shape, length: f64) -> Result<f64, String> {
    let full = length_to(edge, 1.0)?;
    if length <= 0.0 || length >= full {
        return Ok(if length <= 0.0 { 0.0 } else { 1.0 });
    }
    let (curve, start, end) = edge_curve_and_range(edge)?;
    let curve: &dyn Adaptor3dCurve = &curve;
    let guess = start + (end - start) * length / full;
    let found =
        AbscissaPoint::from_start_with_tolerance(curve, length, start, guess, LENGTH_ERROR_CM);
    let parameter = found.and_then(|found| found.parameter());
    let parameter =
        parameter.map_err(|cause| format!("place at {length} cm of an edge: {cause}"))?;
    Ok(((parameter - start) / (end - start)).clamp(0.0, 1.0))
}
