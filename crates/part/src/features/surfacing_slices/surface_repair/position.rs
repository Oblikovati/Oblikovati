// SPDX-License-Identifier: GPL-2.0-only
//! Mesh Positioning: move a mesh to its best place on another mesh or surface (#4405).
use super::{
    KIND_EDIT_MESH, result_map,
    wire_add::{above_zero, resolve_mesh_target},
};
use crate::{
    feature::surfacing_feature::{MeshToolInputs, SurfacingGeometryRef},
    features::{
        field::{note, picks, quantity, size},
        panel_input::{PanelInput, PanelRequest, point_text},
        spec::{InitialPanelValues, prelude::*},
        surfacing_slices::{
            panel_parts::{number, shown_surfaces},
            source_args::SourceArgs,
        },
        wire_helpers::wire_err,
    },
    surfacing::mesh::{MeshPosition, TriangleMesh, target_deviation},
};
use oblikovati_api::wire::featureargs::MeshPointPair;
use serde_json::{Value, json};

pub(super) const POSITION: &str = "position";
const TARGET: &str = "target";
const PAIRS: &str = "pointPairs";
const STEPS: &str = "maxIterations";
/// The argument `tolerance` has this field, because the other operations show another text.
pub(super) const TOLERANCE: &str = "positionTolerance";
const FROM: &str = "source_surface_points";
const TO: &str = "target_surface_points";
const UNDO_ALL: &str = "undoAll";
pub(super) const KEYS: &[&str] = &[TARGET, PAIRS, STEPS, "tolerance"];
/// The average, the standard deviation, and the largest distance.
pub(super) const RESULTS: &[&str] = &["deviationAverage", "standardDeviation", "deviationMaximum"];
const RESULT_LABELS: [&str; 3] = [
    "Deviation Average",
    "Standard Deviation",
    "Deviation Maximum",
];
const MOST_STEPS: usize = 1000;
/// The end of the search in cm when the request has none.
const TOLERANCE_CM: f64 = 1e-7; // tol:metric — the default of the contract, 0.000001 mm

pub(super) const FIELDS: &[&str] = &[
    TARGET,
    FROM,
    TO,
    RESULTS[0],
    RESULTS[1],
    RESULTS[2],
    result_map::SHOW,
    result_map::AUTO_RAMP,
    result_map::RAMP,
    result_map::ACCEPTABLE,
    STEPS,
    TOLERANCE,
    "reset",
    UNDO_ALL,
];

pub(super) const ROWS: &[FieldBlueprint] = &[
    picks(TARGET, "Pick Destination", SelectorKind::Face, 1, Some(1)),
    picks(FROM, "Source Points", SelectorKind::Vertex, 0, None),
    picks(TO, "Target Points", SelectorKind::Vertex, 0, None),
    note(RESULTS[0], RESULT_LABELS[0]),
    note(RESULTS[1], RESULT_LABELS[1]),
    note(RESULTS[2], RESULT_LABELS[2]),
];

pub(super) const UNDO_BUTTON: FieldBlueprint = FieldBlueprint::Button {
    id: UNDO_ALL,
    label: "Undo All",
    press: |values| values.retain(|field, _| field == "operation"),
};

pub(super) const ADVANCED: SectionBlueprint = SectionBlueprint {
    id: "mesh_position_advanced",
    title: "Advanced Controls",
    collapsed: true,
    fields: &[
        quantity(STEPS, "Max iterations", Dimension::Unitless, "50"),
        size(
            TOLERANCE,
            "Convergence tolerance",
            Dimension::Length,
            "0.000001 mm",
        ),
    ],
};

pub(super) fn request(
    input: &mut PanelInput<'_>,
    surface: Value,
) -> Result<PanelRequest, DomainError> {
    input.single_pick(TARGET)?;
    let args = json!({
        "operation": POSITION,
        "surface": surface,
        TARGET: input.surfaces(TARGET)?.remove(0),
        PAIRS: picked_pairs(input)?,
        STEPS: input.count(STEPS)?,
        "tolerance": input.expression(TOLERANCE)?,
    });
    Ok(PanelRequest::feature(KIND_EDIT_MESH, args))
}

fn picked_pairs(input: &mut PanelInput<'_>) -> Result<Vec<Value>, DomainError> {
    let (from, to) = (input.points(FROM)?, input.points(TO)?);
    if from.len() != to.len() {
        let expected = format!("{} points, one for each source point", from.len());
        return Err(input.refuse(TO, expected));
    }
    let pairs = from.into_iter().zip(to);
    let pair = |(from, to)| json!({ "from": from, "to": to });
    Ok(pairs.map(pair).collect())
}

/// The target and the settings of the search. The reference of the target goes to `refs`.
pub(super) fn inputs(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    (source, mesh): (SourceArgs<'_>, &TriangleMesh),
    refs: &mut Vec<SurfacingGeometryRef>,
) -> Result<MeshToolInputs, DomainError> {
    let key = source.required(TARGET)?;
    let (reference, target) = resolve_mesh_target(doc, eval, (source, TARGET), key)?;
    if target == *mesh {
        return Err(same_mesh(source, key));
    }
    refs.push(reference);
    let position = MeshPosition {
        target,
        pairs: pairs_of(source)?,
        steps: steps_of(source)?,
        tolerance: above_zero(doc, source, ("tolerance", TOLERANCE_CM))?,
    };
    Ok(inputs_of(position))
}

fn inputs_of(position: MeshPosition) -> MeshToolInputs {
    MeshToolInputs {
        position: Some(position),
        ..Default::default()
    }
}

fn same_mesh(source: SourceArgs<'_>, key: &str) -> DomainError {
    let label = format!("{} {key:?}", source.label(TARGET));
    wire_err(label, "another mesh than the one that moves")
}

fn steps_of(source: SourceArgs<'_>) -> Result<u32, DomainError> {
    let steps = source.count(STEPS, 50)?;
    let label = format!("{} {steps}", source.label(STEPS));
    match (1..=MOST_STEPS).contains(&steps) {
        true => Ok(steps as u32),
        false => Err(wire_err(label, format!("1 to {MOST_STEPS}"))),
    }
}

/// No pairs, or three and more of them.
fn pairs_of(source: SourceArgs<'_>) -> Result<Vec<[[f64; 3]; 2]>, DomainError> {
    let refuse = |cause: String| wire_err(source.label(PAIRS), cause);
    let Some(given) = source.args.get(PAIRS).filter(|it| !it.is_null()) else {
        return Ok(Vec::new());
    };
    let pairs = serde_json::from_value::<Vec<MeshPointPair>>(given.clone());
    let pairs = pairs.map_err(|cause| refuse(format!("a list of from and to: {cause}")))?;
    let pairs: Option<Vec<_>> = pairs.into_iter().map(places_of).collect();
    let pairs = pairs.ok_or_else(|| refuse("x, y and z in cm for each from and to".into()))?;
    match pairs.len() {
        count @ (1 | 2) => Err(refuse(format!("no pairs, or 3 or more, got {count}"))),
        _ => Ok(pairs),
    }
}

fn places_of(pair: MeshPointPair) -> Option<[[f64; 3]; 2]> {
    let place = |at: Option<Vec<f64>>| <[f64; 3]>::try_from(at?).ok();
    Some([place(pair.from)?, place(pair.to)?])
}

/// The distances of the moved mesh from its target.
pub(super) fn result_lines(made: &TriangleMesh, inputs: &MeshToolInputs) -> Vec<String> {
    let position = inputs.position.as_ref();
    let sizes = position.and_then(|it| target_deviation(made, &it.target).ok());
    let lines = RESULT_LABELS.into_iter().zip(sizes.into_iter().flatten());
    lines
        .map(|(label, size)| format!("{label}: {:.4} mm", 10.0 * size))
        .collect()
}

pub(super) fn shown(def: &PartFeatureDefinition, inputs: &MeshToolInputs) -> InitialPanelValues {
    let (Some(position), PanelValue::Selection(mut keys)) = (&inputs.position, shown_surfaces(def))
    else {
        return InitialPanelValues::new();
    };
    let target = keys.split_off(keys.len().min(1));
    let points = |side: usize| {
        let places = position.pairs.iter().map(|pair| point_text(pair[side]));
        PanelValue::Selection(places.collect())
    };
    panel_map([
        ("surfaces", PanelValue::Selection(keys)),
        (TARGET, PanelValue::Selection(target)),
        (FROM, points(0)),
        (TO, points(1)),
        (STEPS, number(f64::from(position.steps))),
        (TOLERANCE, expr_val(position.tolerance, "cm")),
    ])
}

#[cfg(test)]
#[path = "position_tests.rs"]
mod tests;
