// SPDX-License-Identifier: GPL-2.0-only
//! The panel of Place Tool.
use super::{
    super::{object_copy::KIND_OBJECT_COPY, panel_parts::toggle},
    COMMAND, SPEC,
    motion::{steps, wrong_points},
};
use crate::{
    feature::FeatureId,
    features::{
        field::{note, one_pick, picks},
        panel_input::{PanelInput, PanelRequest, point_of_text},
        spec::{open_section, prelude::*},
    },
};
use oblikovati_api::{
    types::WORK_POINT_POSITION,
    wire::{METHOD_WORK_POINTS_CREATE, featureargs::KIND_MOVE_BODY},
};
use oblikovati_foundation::Quantity;
use oblikovati_parameters::ParameterSheet;
use serde_json::{Value, json};

const OBJECT: &str = "object";
const FROM: &str = "from";
const TO: &str = "to";
/// On while the user picks the targets. The panel does not show it, because Next changes it.
const TARGETS: &str = "picksTargets";
const DELETE_POINTS: &str = "deletePoints";
const SET_AXES: &str = "setLocalAxis";
const KEEP: &str = "keepOriginal";

/// The picked places in the unit of the document. They show what the tool will do, and the user
/// cannot type in them.
pub(crate) const SHOWN_POINTS: &[&str] = &[
    "fromOrigin",
    "fromVector",
    "fromPlane",
    "toOrigin",
    "toVector",
    "toPlane",
];
const NO_POINT: [f64; 3] = [0.0, 0.0, 10.0];

pub(super) const SELECT_OBJECT: &str = "Select a single object to place.";
const SELECT_FROM: &str = "Select the From origin, vector and plane points, then press Next.";
const SELECT_TO: &str = "Select the same number of To points.";

const FIELDS: [FieldBlueprint; 15] = [
    one_pick(OBJECT, "Object", SelectorKind::Body),
    picks(FROM, "From Points", SelectorKind::Vertex, 1, Some(3)),
    picks(TO, "To Points", SelectorKind::Vertex, 1, Some(3)),
    toggle(TARGETS, "Pick Targets", false),
    note(SHOWN_POINTS[0], "From Origin"),
    note(SHOWN_POINTS[1], "From Vector"),
    note(SHOWN_POINTS[2], "From Plane"),
    note(SHOWN_POINTS[3], "To Origin"),
    note(SHOWN_POINTS[4], "To Vector"),
    note(SHOWN_POINTS[5], "To Plane"),
    toggle(DELETE_POINTS, "Delete points when finished", true),
    toggle(SET_AXES, "Set Local Axis of From (object)", true),
    toggle(KEEP, "Keep original", false),
    FieldBlueprint::Button {
        id: "reset",
        label: "Reset",
        press: reset,
    },
    FieldBlueprint::Button {
        id: "next",
        label: "Next",
        press: next,
    },
];

pub(super) const SECTIONS: &[SectionBlueprint] =
    &[open_section("place_tool", "Place Tool Control", &FIELDS)];

fn reset(values: &mut InitialPanelValues) {
    for field in [FROM, TO, TARGETS] {
        values.remove(field);
    }
}

/// Without a source point the targets have no meaning, thus the panel stays at the sources.
fn next(values: &mut InitialPanelValues) {
    let has_source = !items(values, FROM).is_empty();
    values.insert(TARGETS.into(), PanelValue::Toggle(has_source));
}

fn items<'a>(values: &'a InitialPanelValues, field: &str) -> &'a [String] {
    match values.get(field) {
        Some(PanelValue::Selection(items)) => items,
        _ => &[],
    }
}

fn picks_targets(values: &InitialPanelValues) -> bool {
    values.get(TARGETS) == Some(&PanelValue::Toggle(true))
}

/// A click goes to the points of the current step only.
pub(crate) fn is_shown(field: &str, values: &InitialPanelValues) -> bool {
    match field {
        FROM => !picks_targets(values),
        TO => picks_targets(values),
        TARGETS => false,
        _ => true,
    }
}

pub(crate) fn prompt(values: &InitialPanelValues) -> &'static str {
    match (items(values, OBJECT).is_empty(), picks_targets(values)) {
        (true, _) => SELECT_OBJECT,
        (false, false) => SELECT_FROM,
        (false, true) => SELECT_TO,
    }
}

/// Why these points do not give a place.
pub(crate) fn refusal(field: &str, values: &InitialPanelValues) -> Option<String> {
    if ![FROM, TO].contains(&field) || !is_shown(field, values) {
        return None;
    }
    let places = items(values, field).iter();
    let places: Vec<_> = places.filter_map(|item| point_of_text(item)).collect();
    wrong_points(&places).map(|reason| format!("placement is refused: {reason}"))
}

/// Fill the fields that show the points when the tool starts.
pub(crate) fn show_points(
    command: &str,
    values: &mut InitialPanelValues,
    parameters: &ParameterSheet,
) {
    if command != COMMAND {
        return;
    }
    let picked = [FROM, TO].map(|field| items(values, field).to_vec());
    let places = picked
        .iter()
        .flat_map(|items| (0..3).map(|at| items.get(at)));
    let shown = places.map(|item| shown_place(item.map(String::as_str), parameters));
    let shown: Vec<_> = shown.collect();
    let fields = SHOWN_POINTS.iter().map(|id| (*id).to_owned());
    values.extend(fields.zip(shown.into_iter().map(PanelValue::Text)));
}

pub(crate) fn follow_edit(values: &mut InitialPanelValues, parameters: &ParameterSheet) {
    show_points(COMMAND, values, parameters);
}

fn shown_place(item: Option<&str>, parameters: &ParameterSheet) -> String {
    let length = Dimension::Length;
    let units = parameters.units();
    let shown = |cm: f64| units.to_preferred(Quantity::new(cm, length));
    let place = item.map_or(Some(NO_POINT), |item| Some(point_of_text(item)?.map(shown)));
    let Some([x, y, z]) = place else {
        return item.unwrap_or_default().to_owned();
    };
    format!("{x:.4}, {y:.4}, {z:.4}")
}

fn points(input: &mut PanelInput<'_>, field: &'static str) -> Result<Vec<[f64; 3]>, DomainError> {
    input.required_picks(field)?;
    let points = input.points(field)?;
    match wrong_points(&points) {
        Some(reason) => Err(input.refuse(field, reason)),
        None => Ok(points),
    }
}

pub(super) fn request(input: &mut PanelInput<'_>) -> Result<PanelRequest, DomainError> {
    input.not_applicable(SHOWN_POINTS);
    input.not_applicable(&[TARGETS, SET_AXES]);
    let (from, to) = (points(input, FROM)?, points(input, TO)?);
    if from.len() != to.len() {
        return Err(input.refuse(TO, format!("{} points, as in From", from.len())));
    }
    let marks = marks(input, [&from, &to])?;
    let index = input.body_index(OBJECT)?;
    if !input.toggle(KEEP)? {
        return Ok(moved(index, &from, &to).and(marks));
    }
    let source = json!({ "referenceKey": input.body_keys(OBJECT)?.remove(0) });
    let copy = PanelRequest::feature(KIND_OBJECT_COPY, json!({ "source": source }));
    // The copy is the newest body, thus it is the last one.
    let copies = input.part.evaluation().ordered_body_slots().count();
    let rest = [moved(copies, &from, &to)].into_iter().chain(marks);
    Ok(copy.and(rest.collect()))
}

fn moved(index: usize, from: &[[f64; 3]], to: &[[f64; 3]]) -> PanelRequest {
    let args = json!({ "bodyIndex": index, "operations": steps(from, to) });
    PanelRequest::feature(KIND_MOVE_BODY, args)
}

/// The work points that keep the picked places when the user does not delete them.
fn marks(
    input: &mut PanelInput<'_>,
    picked: [&Vec<[f64; 3]>; 2],
) -> Result<Vec<PanelRequest>, DomainError> {
    if input.toggle(DELETE_POINTS)? {
        return Ok(Vec::new());
    }
    let mark = |at: &[f64; 3]| -> PanelRequest {
        let place: Value = json!({ "kind": WORK_POINT_POSITION.0, "at": at });
        PanelRequest::call(METHOD_WORK_POINTS_CREATE, place)
    };
    Ok(picked.into_iter().flatten().map(mark).collect())
}

/// The first From point becomes the pivot of the placed object.
pub(crate) fn store_pivot(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    command: &str,
    values: &InitialPanelValues,
) -> Result<(), DomainError> {
    if command != COMMAND || values.get(SET_AXES) == Some(&PanelValue::Toggle(false)) {
        return Ok(());
    }
    let part = eval.evaluate(doc)?;
    let mut input = PanelInput::new(doc, &part, &SPEC, values);
    let pivot = input.points(TO)?[0];
    if let Some(id) = placed_object(&mut input)? {
        doc.set_object_pivot(id, pivot);
    }
    Ok(())
}

/// The feature that made the object, after the move: a kept original has its copy at the end.
fn placed_object(input: &mut PanelInput<'_>) -> Result<Option<FeatureId>, DomainError> {
    let index = input.body_index(OBJECT)?;
    let is_copy = input.toggle(KEEP)?;
    let mut slots = input.part.evaluation().ordered_body_slots();
    let placed = match is_copy {
        true => slots.last(),
        false => slots.nth(index),
    };
    Ok(placed.map(|((id, _), _)| id))
}
