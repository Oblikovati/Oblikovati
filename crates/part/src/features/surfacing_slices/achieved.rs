// SPDX-License-Identifier: GPL-2.0-only
//! The measured results of an accepted surface tool, for the edit panel (#4405): how far a rebuild or
//! a smoothing moved its surface or its curve, and how smooth an alignment is.
use super::{achieved_curve::moved_curve_distance, align_panel, curve_edit, surface_offset};
use crate::{
    document::PartDocument,
    eval::EvaluatedPart,
    feature::{FeatureId, part::PartFeatureDefinition, surfacing_feature::SurfacingOperation},
    features::{
        field::{FieldBlueprint, note},
        spec::InitialPanelValues,
        wire_surfacing_refs::live_snapshot,
    },
    surfacing::{
        ClassAContinuityTolerances, ContinuityOrder,
        align_rebuild::{
            aligned_part, edge_continuity::SurfaceEdgeContinuityReport, measure_mirror_joint,
            measure_mirrored_end, measure_part_of_edge,
        },
        blend_curve::CurveEnd,
        primary_surfaces::NurbsSurfacePatch,
    },
    vec3,
};
use oblikovati_command_core::PanelValue;
use oblikovati_foundation::{Dimension, Quantity};

/// The fields are results. They are thus texts, because each size of a panel gets a parameter.
pub(crate) const FIELD: &str = "achievedDeviation";
pub(crate) const REACHED: &str = "reachedContinuity";
pub(crate) const RATE: &str = "curvatureRate";
pub(crate) const USED_SPANS: &str = "usedSpans";
pub(crate) const FIELDS: &[&str] = &[FIELD, REACHED, RATE, USED_SPANS];
pub(super) const ROW: FieldBlueprint = note(FIELD, "Achieved Deviation");
pub(super) const REACHED_ROW: FieldBlueprint = note(REACHED, "Reached Continuity");
pub(super) const RATE_ROW: FieldBlueprint = note(RATE, "Curvature Rate");
pub(super) const USED_SPANS_ROW: FieldBlueprint = note(USED_SPANS, "Used Spans");

pub(crate) use super::{
    achieved_curve::missed_tolerance,
    achieved_report::{measured_mesh, result_lines, surface_report},
};

/// The number of places on the aligned edge.
const STATIONS: usize = 17;
const PERCENT: f64 = 100.0;

/// Only a feature that exists has a result, thus a panel for a new feature does not have the row.
pub(crate) fn is_shown(field: &str, values: &InitialPanelValues) -> bool {
    let measured = |value: &PanelValue| matches!(value, PanelValue::Text(text) if !text.is_empty());
    !FIELDS.contains(&field) || values.get(field).is_some_and(measured)
}

/// The rows of results in the panel of `command`. Nobody can type in them.
pub(crate) fn disabled(command: &str) -> &'static [&'static str] {
    match command {
        "Surface.Rebuild"
        | "Surface.Fair"
        | align_panel::COMMAND
        | surface_offset::COMMAND
        | curve_edit::COMMAND
        | curve_edit::REBUILD_COMMAND => FIELDS,
        _ => &[],
    }
}

/// A result is not an input, and it is not the result of changed inputs.
pub(crate) fn forget(values: &mut InitialPanelValues) {
    values.retain(|field, _| !FIELDS.contains(&field.as_str()));
}

/// Add the measured results of a feature that has them.
pub(crate) fn show(doc: &PartDocument, id: FeatureId, shown: &mut InitialPanelValues) {
    let moved = moved_curve_distance(doc, id);
    if let Some(distance) = moved.or_else(|| surface_offset::achieved_deviation(doc, id)) {
        show_distance(doc, distance, shown);
    }
    let Some(operation) = current_operation(doc, None, (id, is_measured)) else {
        return;
    };
    if let Some((_, report)) = curve_joint(&operation) {
        return show_joint(&report, shown);
    }
    show_surface(doc, &operation, shown);
}

fn show_surface(
    doc: &PartDocument,
    operation: &SurfacingOperation,
    shown: &mut InitialPanelValues,
) {
    let Ok(result) = operation.build_patch() else {
        return;
    };
    if let Some(source) = source(operation) {
        show_distance(doc, largest_distance(source, &result), shown);
    }
    if let Some(report) = joint(operation, &result) {
        show_joint(&report, shown);
    }
}

fn show_joint(report: &SurfaceEdgeContinuityReport, shown: &mut InitialPanelValues) {
    shown.extend(joint_texts(report).map(|(id, text)| (id.into(), PanelValue::Text(text))));
}

/// The distance is in the length unit of the document.
fn show_distance(doc: &PartDocument, distance: f64, shown: &mut InitialPanelValues) {
    let length = Quantity::new(distance, Dimension::Length);
    if let Ok(text) = doc.parameters().units().format_precise(length) {
        shown.insert(FIELD.into(), PanelValue::Text(text));
    }
}

/// The stored operation keeps the source as it was at the start, thus the source is read again. An
/// edge of a body is only in the evaluated part, for example the contact line of a fillet.
pub(super) fn current_operation(
    doc: &PartDocument,
    evaluated: Option<&EvaluatedPart>,
    (id, is_wanted): (FeatureId, fn(&SurfacingOperation) -> bool),
) -> Option<SurfacingOperation> {
    let feature = doc.features().get(id).ok()?;
    let PartFeatureDefinition::Surfacing(surface) = feature.definition() else {
        return None;
    };
    if !is_wanted(surface.operation()) {
        return None;
    }
    let edges = &surface.input_refs().sketch_curve_refs;
    let snapshot = match evaluated {
        Some(part) => live_snapshot(doc, part, edges),
        None => doc.to_eval_snapshot(),
    };
    surface.resolve_with_snapshot(&snapshot, Some(id)).ok()
}

pub(super) fn is_measured(operation: &SurfacingOperation) -> bool {
    use SurfacingOperation::{AlignSurface, SymmetryAlignCurve, SymmetryPlaneAlign};
    source(operation).is_some()
        || matches!(
            operation,
            AlignSurface { .. } | SymmetryPlaneAlign { .. } | SymmetryAlignCurve { .. }
        )
}

/// The aligned end of a curve, and the differences between the curve and its image there.
pub(super) fn curve_joint(
    operation: &SurfacingOperation,
) -> Option<(CurveEnd, SurfaceEdgeContinuityReport)> {
    let SurfacingOperation::SymmetryAlignCurve { align, .. } = operation else {
        return None;
    };
    let (curve, end) = operation.mirror_aligned_curve()?.ok()?;
    Some((end, measure_mirrored_end(&curve, end, &align.plane)))
}

/// The differences between the fixed surface, or the image, and the result along the aligned edge.
pub(super) fn joint(
    operation: &SurfacingOperation,
    result: &NurbsSurfacePatch,
) -> Option<SurfaceEdgeContinuityReport> {
    let report = match operation {
        SurfacingOperation::AlignSurface { .. } => return pair_joint(operation, result),
        SurfacingOperation::SymmetryPlaneAlign {
            base_surface,
            align,
        } => measure_mirror_joint(result, &align.plane, align.side_of(base_surface), STATIONS),
        _ => return None,
    };
    report.ok()
}

/// The new shape of the fixed surface, when the alignment changes it.
fn changed_fixed(operation: &SurfacingOperation) -> Result<Option<NurbsSurfacePatch>, String> {
    let changed = operation.for_fixed_surface().map(|it| it.build_patch());
    changed.transpose().map_err(|cause| cause.to_string())
}

/// The joint of two surfaces, in the part of the edge that the user wants to align. The alignment
/// can change the fixed surface too.
fn pair_joint(
    operation: &SurfacingOperation,
    result: &NurbsSurfacePatch,
) -> Option<SurfaceEdgeContinuityReport> {
    let SurfacingOperation::AlignSurface {
        master_surface: fixed,
        master_edge: side,
        slave_surface: moved,
        slave_edge: edge,
        options,
        ..
    } = operation
    else {
        return None;
    };
    let part = aligned_part((moved, *edge), options.unwrap_or_default().spread).ok()?;
    let changed = changed_fixed(operation).ok()?;
    let fixed = (changed.as_ref().unwrap_or(fixed), *side);
    measure_part_of_edge([fixed, (result, *edge)], part, STATIONS).ok()
}

pub(super) fn joint_texts(report: &SurfaceEdgeContinuityReport) -> [(&'static str, String); 2] {
    let rate = report.max_curvature_rate_rel_err * PERCENT;
    [
        (REACHED, reached(report).into()),
        (RATE, format!("{rate:.1} % difference")),
    ]
}

/// The highest continuity that each place of the edge has.
pub(super) fn reached(report: &SurfaceEdgeContinuityReport) -> &'static str {
    match report.reached(ClassAContinuityTolerances::default()) {
        ContinuityOrder::G3CurvatureRate => "G3",
        ContinuityOrder::G2Curvature => "G2",
        ContinuityOrder::G1Tangent => "G1",
        ContinuityOrder::G0Position => "G0",
        _ => "None",
    }
}

pub(super) fn source(operation: &SurfacingOperation) -> Option<&NurbsSurfacePatch> {
    match operation {
        SurfacingOperation::RebuildSurface { base_surface, .. }
        | SurfacingOperation::FairSurface { base_surface, .. } => Some(base_surface),
        _ => None,
    }
}

/// Largest distance in cm from the source to the surface of the result.
pub(super) fn largest_distance(source: &NurbsSurfacePatch, result: &NurbsSurfacePatch) -> f64 {
    let at = |(u, v): (f64, f64)| ((u, v), place(source, u, v));
    largest_gap(places(source, result).into_iter().map(at), result)
}

/// Largest distance in cm from some points to the surface of the result; each point has its parts of
/// the two domains. The place on the result with the same parameters can be farther away than the
/// surface, but it is never nearer. The search is thus necessary only where that place is farther
/// than the largest distance until now.
pub(super) fn largest_gap(
    points: impl Iterator<Item = ((f64, f64), [f64; 3])>,
    result: &NurbsSurfacePatch,
) -> f64 {
    let mut largest = 0.0_f64;
    for ((u, v), at) in points {
        if vec3::dist(at, place(result, u, v)) > largest {
            largest = largest.max(result.closest_point_uv(at).2);
        }
    }
    largest
}

/// Parts of the two domains, from 0 to 1, with some places in each span of the two surfaces.
pub(super) fn places(source: &NurbsSurfacePatch, result: &NurbsSurfacePatch) -> Vec<(f64, f64)> {
    let both = [source, result];
    let along_u = both.map(|it| spans(&it.u_knots, it.u_degree));
    let along_v = both.map(|it| spans(&it.v_knots, it.v_degree));
    let steps = |[a, b]: [usize; 2]| (a.max(b) * 4).max(16);
    let (rows, columns) = (steps(along_u), steps(along_v));
    let part = |i: usize, of: usize| i as f64 / of as f64;
    let row = |i: usize| (0..=columns).map(move |j| (part(i, rows), part(j, columns)));
    (0..=rows).flat_map(row).collect()
}

fn place(surface: &NurbsSurfacePatch, u: f64, v: f64) -> [f64; 3] {
    let ((u0, u1), (v0, v1)) = (surface.u_domain(), surface.v_domain());
    surface.eval(u0 + u * (u1 - u0), v0 + v * (v1 - v0))
}

/// The spans of a clamped knot vector.
fn spans(knots: &[f64], degree: usize) -> usize {
    knots.len().saturating_sub(2 * degree + 1)
}
