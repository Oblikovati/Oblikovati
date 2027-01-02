// SPDX-License-Identifier: GPL-2.0-only
//! What the view shows beside the previewed result of a mesh tool: the places of the problems, and the
//! map of the deviation from the source (#4405). It is only a picture of the preview.
use super::repair;
use crate::{
    document::PartDocument,
    feature::surfacing_feature::{
        MeshToolInputs, SurfacingMeshKind, SurfacingOperation, edited_mesh,
    },
    features::{
        field::{size, toggle},
        spec::{InitialPanelValues, prelude::*},
    },
    locators::{MapRamp, ShownLocator},
    surfacing::mesh::{
        TriangleMesh, defect_places, mended_mesh, vertex_gaps, weld_duplicate_vertices,
    },
    tolerances::GEOMETRIC_COINCIDENCE_TOL,
};

pub(super) const SHOW: &str = "showDeviationMap";
pub(super) const AUTO_RAMP: &str = "autoRamp";
pub(super) const RAMP: &str = "rampDistance";
pub(super) const ACCEPTABLE: &str = "acceptableDistance";
/// The fields that have an effect only with a map.
pub(super) const SETTINGS: &[&str] = &[AUTO_RAMP, RAMP, ACCEPTABLE];
const RAMP_CM: f64 = 0.1;
const ACCEPTABLE_CM: f64 = 0.01;

pub(super) const ROWS: &[FieldBlueprint] = &[
    toggle(SHOW, "Show Deviation Map", false),
    toggle(AUTO_RAMP, "Auto Ramp", true),
    size(RAMP, "Ramp Distance", Dimension::Length, "1 mm"),
    size(
        ACCEPTABLE,
        "Acceptable Distance",
        Dimension::Length,
        "0.1 mm",
    ),
];

pub(super) fn is_on(values: &InitialPanelValues) -> bool {
    values.get(SHOW) == Some(&PanelValue::Toggle(true))
}

/// Whether a switch of the panel asks for more than the result.
///
/// Example: `if !shows_display(values) { return None; }`
pub(crate) fn shows_display(values: &InitialPanelValues) -> bool {
    repair::shows_problems(values) || is_on(values)
}

/// The display of the operation of a previewed mesh tool; `None` when the switches of the panel ask for
/// nothing more than the result.
///
/// Example: `let marks = result_display(doc, &operation, values).map(|it| it.stations);`
pub(crate) fn result_display(
    doc: &PartDocument,
    operation: &SurfacingOperation,
    values: &InitialPanelValues,
) -> Option<ShownLocator> {
    let SurfacingOperation::MeshSurface { mesh, inputs, .. } = operation else {
        return None;
    };
    match repair::shows_problems(values) {
        true => problems(mesh, inputs),
        false if !is_on(values) => None,
        false => {
            let base = inputs.position.as_ref().map_or(mesh, |it| &it.target);
            deviation_map(doc, [base, &result_of(operation)?], values)
        }
    }
}

/// The mesh after the operation; a repair has no deviation map.
fn result_of(operation: &SurfacingOperation) -> Option<TriangleMesh> {
    let SurfacingOperation::MeshSurface {
        kind,
        mesh,
        iterations,
        factor,
        inputs,
    } = operation
    else {
        return None;
    };
    let has_map = *kind != SurfacingMeshKind::MeshRepair;
    let result = has_map.then(|| edited_mesh(*kind, mesh, (*iterations, *factor), inputs));
    result?.ok()
}

/// A repair that the user started shows only the problems that stay.
fn problems(mesh: &TriangleMesh, inputs: &MeshToolInputs) -> Option<ShownLocator> {
    let source = weld_duplicate_vertices(mesh, GEOMETRIC_COINCIDENCE_TOL).ok()?;
    let mesh = match inputs.only_check {
        true => source,
        false => mended_mesh(&source, inputs.unfolds),
    };
    let places = defect_places(&mesh, inputs.finds_crossings).into_iter();
    Some(ShownLocator {
        name: "Problems".into(),
        stations: places
            .map(|(kind, place)| (place, Some(kind.name().to_owned())))
            .collect(),
        ..Default::default()
    })
}

/// The result with the color of its distance from the source, or from the target, at each vertex.
fn deviation_map(
    doc: &PartDocument,
    [source, result]: [&TriangleMesh; 2],
    values: &InitialPanelValues,
) -> Option<ShownLocator> {
    let gaps = vertex_gaps(result, source);
    let ramp = ramp_for(doc, values, gaps.iter().copied().fold(0.0, f64::max))?;
    let triangles = result.triangles.iter();
    let triangles = triangles.map(|it| it.map(|at| (result.vertices[at], gaps[at])));
    Some(ShownLocator {
        name: "Deviation".into(),
        paint: ramp.paint(triangles, doc.parameters().units()),
        ..Default::default()
    })
}

fn ramp_for(doc: &PartDocument, values: &InitialPanelValues, largest: f64) -> Option<MapRamp> {
    let acceptable = length(doc, values, (ACCEPTABLE, ACCEPTABLE_CM))?;
    let typed = length(doc, values, (RAMP, RAMP_CM))?;
    let is_auto = values.get(AUTO_RAMP) != Some(&PanelValue::Toggle(false));
    // Without a deviation above the acceptable one, each color is the same with each ramp.
    let end = match is_auto && largest > acceptable {
        true => largest,
        false => typed,
    };
    MapRamp::of_sizes(acceptable, end).ok()
}

/// A length of the panel in cm, or the first value of its field.
fn length(
    doc: &PartDocument,
    values: &InitialPanelValues,
    (field, first): (&str, f64),
) -> Option<f64> {
    match values.get(field) {
        None => Some(first),
        Some(PanelValue::Quantity(size)) => Some(size.value),
        Some(PanelValue::Expression(text)) => {
            let size = doc.parameters().evaluate_expression(text);
            size.ok().map(|size| size.value)
        }
        Some(_) => None,
    }
}

#[cfg(test)]
#[path = "result_map_tests.rs"]
mod tests;
