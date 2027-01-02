// SPDX-License-Identifier: GPL-2.0-only
//! The measured results of a surface tool for the wire: `FeatureOutputs.surfaceReport` (#4405).
//! A value that the feature did not measure is absent, because zero is a measured value.
use super::{
    achieved::{
        current_operation, curve_joint, is_measured, joint, largest_distance, reached, source,
    },
    curve_edit::rail_gap::rail_lines,
    mesh_curves::source_lines,
    project_curve::vector_lines,
    surface_repair::{is_measured_mesh, mesh_lines},
    symmetry_align::{edge_name, end_name},
};
use crate::{
    document::PartDocument,
    eval::EvaluatedPart,
    feature::{FeatureId, surfacing_feature::SurfacingOperation},
    surfacing::{
        ContinuityOrder,
        align_rebuild::edge_continuity::SurfaceEdgeContinuityReport,
        fillets_blends::{
            ContactResult, FilletSide, FilletTrimType, SurfaceFilletSpec, contact_result,
            measured_radius_stations, measured_sides,
        },
        primary_surfaces::NurbsSurfacePatch,
    },
    tolerances::DIRECTION_TOL,
    vec3,
};
use oblikovati_api::wire::{
    FilletSideReport, RadiusStationReport, SurfaceAlignmentReport, SurfaceReport,
    UVDirectionsReport,
};

const MM_PER_CM: f64 = 10.0;
/// A smaller part of a contact line without a fillet is not a message to the user.
const SHORT: f64 = 1.0e-3;

/// The report of a feature that measures its result.
///
/// # Example
/// `let deviation = surface_report(doc, &evaluated, id).and_then(|report| report.max_deviation);`
pub(crate) fn surface_report(
    doc: &PartDocument,
    evaluated: &EvaluatedPart,
    id: FeatureId,
) -> Option<SurfaceReport> {
    let current = current_operation(doc, Some(evaluated), (id, is_reported))?;
    match &current {
        SurfacingOperation::SurfaceFillet { spec } => fillet_report(spec),
        SurfacingOperation::SymmetryAlignCurve { .. } => curve_report(&current),
        _ => patch_report(&current),
    }
}

fn patch_report(current: &SurfacingOperation) -> Option<SurfaceReport> {
    let result = current.build_patch().ok()?;
    if matches!(current, SurfacingOperation::ReverseUv { .. }) {
        return directions_report(&result);
    }
    let deviation = source(current).map(|source| largest_distance(source, &result));
    Some(SurfaceReport {
        max_deviation: deviation.map(Box::new),
        alignment: alignment(current, &result).map(Box::new),
        ..SurfaceReport::default()
    })
}

fn is_reported(operation: &SurfacingOperation) -> bool {
    use SurfacingOperation::{ReverseUv, SurfaceFillet};
    is_measured(operation) || matches!(operation, SurfaceFillet { .. } | ReverseUv { .. })
}

fn curve_report(operation: &SurfacingOperation) -> Option<SurfaceReport> {
    let SurfacingOperation::SymmetryAlignCurve { align, .. } = operation else {
        return None;
    };
    let (end, found) = curve_joint(operation)?;
    let alignment = SurfaceAlignmentReport {
        used_curve_end: end_name(end).into(),
        ..alignment_of(contract_continuity(align.continuity), &found)
    };
    Some(SurfaceReport {
        alignment: Some(Box::new(alignment)),
        ..SurfaceReport::default()
    })
}

/// The unit tangents of the surface at the middle of its domain. A pole has none.
fn directions_report(surface: &NurbsSurfacePatch) -> Option<SurfaceReport> {
    let middle = |(start, end): (f64, f64)| 0.5 * (start + end);
    let (u, v) = (middle(surface.u_domain()), middle(surface.v_domain()));
    let (_, along, across) = surface.eval_with_partials(u, v);
    let unit = |tangent| vec3::normalize(tangent, DIRECTION_TOL);
    let directions = UVDirectionsReport {
        u: unit(along)?,
        v: unit(across)?,
    };
    Some(SurfaceReport {
        uv_directions: Some(Box::new(directions)),
        ..SurfaceReport::default()
    })
}

/// The report uses cm, and the joint gives its gap in mm.
fn alignment(
    operation: &SurfacingOperation,
    result: &NurbsSurfacePatch,
) -> Option<SurfaceAlignmentReport> {
    let (requested, side) = match operation {
        SurfacingOperation::AlignSurface { continuity, .. } => (*continuity, None),
        SurfacingOperation::SymmetryPlaneAlign {
            base_surface,
            align,
        } => (align.continuity, Some(align.side_of(base_surface))),
        _ => return None,
    };
    let found = joint(operation, result)?;
    Some(SurfaceAlignmentReport {
        used_edge_key: side.map_or("", edge_name).into(),
        ..alignment_of(contract_continuity(requested), &found)
    })
}

pub(super) fn alignment_of(
    requested: &str,
    found: &SurfaceEdgeContinuityReport,
) -> SurfaceAlignmentReport {
    SurfaceAlignmentReport {
        requested: requested.into(),
        achieved: reached(found).to_lowercase(),
        max_g0_gap: found.max_position_gap_mm / MM_PER_CM,
        max_g1_angle_deg: found.max_tangent_angle_deg,
        max_g2_curv_diff: found.max_curvature_rel_err,
        max_g3_rate_diff: Some(Box::new(found.max_curvature_rate_rel_err)),
        ..SurfaceAlignmentReport::default()
    }
}

fn contract_continuity(order: ContinuityOrder) -> &'static str {
    match order {
        ContinuityOrder::G0Position => "g0",
        ContinuityOrder::G1Tangent => "g1",
        ContinuityOrder::G2Curvature => "g2",
        ContinuityOrder::G3CurvatureRate => "g3",
        _ => "none",
    }
}

/// Only a circular section has a radius.
fn fillet_report(spec: &SurfaceFilletSpec) -> Option<SurfaceReport> {
    let sides = measured_sides(spec).ok()?;
    let stations = measured_radius_stations(spec).map(|stations| {
        let stations = stations.into_iter();
        let report = |(position, radius)| RadiusStationReport { position, radius };
        stations.map(report).collect()
    });
    let sides = (1..)
        .zip(&sides)
        .map(|(side, found)| side_report(side, found));
    Some(SurfaceReport {
        radius_stations: stations,
        sides: Some(sides.collect()),
        ..SurfaceReport::default()
    })
}

fn side_report(side: i64, found: &FilletSide) -> FilletSideReport {
    FilletSideReport {
        side,
        requested: contract_continuity(found.requested).into(),
        achieved: contract_continuity(found.achieved).into(),
        max_g1_angle_deg: found.max_angle_deg,
        max_g2_curv_diff: found.max_curvature_diff,
        ..Default::default()
    }
}

/// What the user must know of the result of a feature, one line for each fact: the continuity at
/// the two sides of a fillet, the part of its contact line that it uses, the vector of a
/// projection, the gap at a rail, and the problems of a mesh.
///
/// # Example
/// `let lines = result_lines(doc, &evaluated, id); // "Side 1: G2"`
pub(crate) fn result_lines(
    doc: &PartDocument,
    evaluated: &EvaluatedPart,
    id: FeatureId,
) -> Vec<String> {
    let has_lines = |operation: &SurfacingOperation| {
        matches!(operation, SurfacingOperation::SurfaceFillet { .. }) || is_measured_mesh(operation)
    };
    match current_operation(doc, Some(evaluated), (id, has_lines)) {
        Some(SurfacingOperation::SurfaceFillet { spec }) => fillet_lines(&spec),
        Some(mesh) => mesh_lines(&mesh),
        _ => {
            let mut lines = vector_lines(doc, evaluated, id);
            lines.extend(rail_lines(doc, evaluated, id));
            lines.extend(source_lines(doc, id));
            lines
        }
    }
}

/// The operation of a mesh tool that measures its result, with its source mesh as it is now.
///
/// Example: `let operation = measured_mesh(doc, &evaluated, id)?;`
pub(crate) fn measured_mesh(
    doc: &PartDocument,
    evaluated: &EvaluatedPart,
    id: FeatureId,
) -> Option<SurfacingOperation> {
    current_operation(doc, Some(evaluated), (id, is_measured_mesh))
}

fn fillet_lines(spec: &SurfaceFilletSpec) -> Vec<String> {
    let sides = measured_sides(spec).into_iter().flatten();
    let side = |(number, found): (usize, FilletSide)| {
        let achieved = contract_continuity(found.achieved).to_uppercase();
        format!("Side {number}: {achieved}")
    };
    let mut lines: Vec<_> = (1..).zip(sides).map(side).collect();
    if let (Some(contact), Ok(Some(used))) = (&spec.contact, contact_result(spec)) {
        lines.extend(contact_lines(spec, contact.range, &used));
    }
    lines
}

/// A fillet ends where no ball touches both surfaces, and a short one trims nothing.
fn contact_lines(spec: &SurfaceFilletSpec, range: [f64; 2], used: &ContactResult) -> Vec<String> {
    let [start, end] = used.part.map(|part| 100.0 * part);
    let is_short = used.part.iter().zip(range);
    let is_short = is_short.fold(false, |short, (part, asked)| {
        short || (part - asked).abs() > SHORT
    });
    let stays = spec.trim_type == FilletTrimType::Automatic && !used.is_trimmed;
    let range = is_short.then(|| format!("Range: {start:.1} % to {end:.1} % of the contact line"));
    let trim = stays.then(|| "Not trimmed: the fillet does not divide both surfaces".to_owned());
    range.into_iter().chain(trim).collect()
}
