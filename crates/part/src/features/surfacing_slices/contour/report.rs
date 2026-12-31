// SPDX-License-Identifier: GPL-2.0-only
//! The sections of a contour for the wire: `FeatureOutputs.surfaceReport.sections` (#4405).
use crate::{
    document::PartDocument,
    eval::EvaluatedPart,
    feature::{
        FeatureId,
        surfacing_feature::{SectionCurve, SurfacingOperation, edge_nurbs},
    },
    features::surfacing_slices::achieved::current_operation,
    surfacing::NurbsCurve3D,
    tolerances::SPATIAL_CLOSURE_TOL_CM,
    vec3,
};
use oblikovati_api::wire::{SurfaceReport, SurfaceSectionReport};

/// One entry for each plane and each surface, also when they do not meet.
///
/// # Example
/// `let sections = section_report(doc, evaluated, id, || &edge_keys)?.sections;`
pub(crate) fn section_report<'a>(
    doc: &PartDocument,
    evaluated: &EvaluatedPart,
    id: FeatureId,
    keys: impl FnOnce() -> &'a [String],
) -> Option<SurfaceReport> {
    let is_contour = |made: &_| matches!(made, SurfacingOperation::ContourSections { .. });
    let made = current_operation(doc, Some(evaluated), (id, is_contour))?;
    let SurfacingOperation::ContourSections { planes, curves } = made else {
        return None;
    };
    let shown = keyed_curves(evaluated, id, keys());
    let places = section_places(planes.offsets().ok()?, surface_count(doc, id)?);
    let entries = places.map(|place| section_entry(place, &curves, &shown));
    Some(SurfaceReport {
        sections: Some(entries.collect()),
        ..SurfaceReport::default()
    })
}

/// The index and the offset of each plane, with the index of each surface.
fn section_places(offsets: Vec<f64>, surfaces: usize) -> impl Iterator<Item = (usize, f64, usize)> {
    let planes = offsets.into_iter().enumerate();
    planes.flat_map(move |(plane, at)| (0..surfaces).map(move |surface| (plane, at, surface)))
}

fn surface_count(doc: &PartDocument, id: FeatureId) -> Option<usize> {
    match doc.features().get(id).ok()?.definition() {
        crate::feature::part::PartFeatureDefinition::Surfacing(made) => {
            Some(made.input_refs().body_refs.len())
        }
        _ => None,
    }
}

type KeyedCurve<'a> = (&'a String, NurbsCurve3D);

fn keyed_curves<'a>(
    evaluated: &EvaluatedPart,
    id: FeatureId,
    keys: &'a [String],
) -> Vec<KeyedCurve<'a>> {
    let mut slots = evaluated.evaluation().ordered_body_slots();
    let Some((_, body)) = slots.find(|((feature, _), _)| *feature == id) else {
        return Vec::new();
    };
    let place: (&crate::history::DocumentEditHistory, _) =
        (evaluated.scope(), evaluated.document_guid());
    let read = |key: &'a String| Some((key, edge_nurbs(body, place, key)?));
    keys.iter().filter_map(read).collect()
}

fn section_entry(
    (plane, offset, surface): (usize, f64, usize),
    curves: &[SectionCurve],
    shown: &[KeyedCurve<'_>],
) -> SurfaceSectionReport {
    let own = curves
        .iter()
        .filter(|it| (it.plane, it.surface) == (plane, surface));
    let key = |section: &SectionCurve| {
        let found = shown.iter().find(|(_, edge)| is_same(edge, &section.curve));
        found.map(|(key, _)| (*key).clone())
    };
    SurfaceSectionReport {
        plane_index: plane as i64,
        offset,
        surface_index: surface as i64,
        curve_keys: Some(own.filter_map(key).collect()),
    }
}

/// The key of a body does not tell its curve, thus the poles do.
fn is_same(edge: &NurbsCurve3D, section: &NurbsCurve3D) -> bool {
    let poles = edge.control_points.iter().zip(&section.control_points);
    edge.control_points.len() == section.control_points.len()
        && poles
            .into_iter()
            .all(|(a, b)| vec3::dist(*a, *b) <= SPATIAL_CLOSURE_TOL_CM)
}
