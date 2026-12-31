// SPDX-License-Identifier: GPL-2.0-only
//! How far an accepted rebuild or smoothing moved its surface, for the edit panel (#4405).
use crate::{
    document::PartDocument,
    feature::{FeatureId, part::PartFeatureDefinition, surfacing_feature::SurfacingOperation},
    features::{
        field::{FieldBlueprint, note},
        spec::InitialPanelValues,
    },
    surfacing::primary_surfaces::NurbsSurfacePatch,
    vec3,
};
use oblikovati_command_core::PanelValue;
use oblikovati_foundation::{Dimension, Quantity};

/// The field is a result. It is thus a text, because each size of a panel gets a parameter.
pub(crate) const FIELD: &str = "achievedDeviation";
pub(super) const ROW: FieldBlueprint = note(FIELD, "Achieved Deviation");

/// Only a feature that exists has a result, thus a panel for a new feature does not have the row.
pub(crate) fn is_shown(field: &str, values: &InitialPanelValues) -> bool {
    let measured = |value: &PanelValue| matches!(value, PanelValue::Text(text) if !text.is_empty());
    field != FIELD || values.get(FIELD).is_some_and(measured)
}

/// Add the measured distance, in the length unit of the document, for a feature that has one.
pub(crate) fn show(doc: &PartDocument, id: FeatureId, shown: &mut InitialPanelValues) {
    let Some(distance) = deviation_cm(doc, id) else {
        return;
    };
    let length = Quantity::new(distance, Dimension::Length);
    if let Ok(text) = doc.parameters().units().format_precise(length) {
        shown.insert(FIELD.into(), PanelValue::Text(text));
    }
}

/// The stored operation keeps the source as it was at the start, thus the source is read again.
fn deviation_cm(doc: &PartDocument, id: FeatureId) -> Option<f64> {
    let feature = doc.features().get(id).ok()?;
    let PartFeatureDefinition::Surfacing(surface) = feature.definition() else {
        return None;
    };
    source(surface.operation())?;
    let snapshot = doc.to_eval_snapshot();
    let current = surface.resolve_with_snapshot(&snapshot, Some(id)).ok()?;
    let result = current.build_patch().ok()?;
    Some(largest_distance(source(&current)?, &result))
}

fn source(operation: &SurfacingOperation) -> Option<&NurbsSurfacePatch> {
    match operation {
        SurfacingOperation::RebuildSurface { base_surface, .. }
        | SurfacingOperation::FairSurface { base_surface, .. } => Some(base_surface),
        _ => None,
    }
}

/// Largest distance in cm from the source to the surface of the result. The place on the result
/// with the same parameters can be farther away than the surface, but it is never nearer. The
/// search is thus necessary only where that place is farther than the largest distance until now.
pub(super) fn largest_distance(source: &NurbsSurfacePatch, result: &NurbsSurfacePatch) -> f64 {
    let mut largest = 0.0_f64;
    for (u, v) in places(source, result) {
        let at = place(source, u, v);
        if vec3::dist(at, place(result, u, v)) > largest {
            largest = largest.max(result.closest_point_uv(at).2);
        }
    }
    largest
}

/// Parts of the two domains, from 0 to 1, with some places in each span of the two surfaces.
fn places(source: &NurbsSurfacePatch, result: &NurbsSurfacePatch) -> Vec<(f64, f64)> {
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
