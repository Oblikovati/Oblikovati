// SPDX-License-Identifier: GPL-2.0-only
//! The options of New CV Curve and New Edit Point Curve that are not inputs of the curve: the pivot
//! that the new curve gets, and how the view helps to place its points (#4405).
use super::{curve_kept, panel_parts::toggle};
use crate::{
    document::{PartDocument, object_pivots::ObjectPivots},
    eval::PartEvaluationService,
    feature::{FeatureId, part::PartFeatureDefinition, surfacing_feature::SurfacingOperation},
    features::{panel_input::PanelInput, spec::prelude::*, wire_helpers::wire_err},
    surfacing::NurbsCurve3D,
    vec3,
};
use serde_json::Value;

const PIVOT: &str = "pivotPosition";
const FIRST_CV: &str = "First CV";
const PIVOTS: &[&str] = &["Origin", "Curve Center", FIRST_CV, BOX_CENTER, "Last CV"];
const BOX_CENTER: &str = "Bounding Box Center";
const DEGREE: &str = "degree";
/// The view draws lines between the points while the user places them.
const GUIDELINES: &str = "guidelines";
/// The view lists the points at a click when there are more than one.
const PICK_CHOOSER: &str = "pickChooser";

/// The degrees that the user can choose. The panel keeps another degree of an old curve.
pub(super) const DEGREE_FIELD: FieldBlueprint =
    radio(DEGREE, "Curve Degree", &["1", "2", "3", "5", "7"], "3");

pub(super) const FIELDS: [FieldBlueprint; 4] = [
    radio(PIVOT, "Pivot Position", PIVOTS, FIRST_CV),
    toggle(GUIDELINES, "Create Guidelines", false),
    toggle(PICK_CHOOSER, "Show Pick Chooser", false),
    // The window makes the curve, because a field cannot do it.
    FieldBlueprint::Button {
        id: "nextCurve",
        label: "Next Curve",
        press: |_| {},
    },
];

pub(super) const fn radio(
    id: &'static str,
    label: &'static str,
    options: &'static [&'static str],
    default_selected: &'static str,
) -> FieldBlueprint {
    FieldBlueprint::Choice {
        id,
        label,
        options,
        default_selected,
        radio: true,
    }
}

/// True when the panel shows `field`. The options are for a new curve: its pivot stays later.
pub(crate) fn is_shown(field: &str, values: &InitialPanelValues) -> bool {
    let is_option = FIELDS.iter().any(|option| option.id() == field);
    curve_kept::is_shown(field) && !(is_option && curve_kept::is_edit(values))
}

/// The degree of the curve; the options have no part in its arguments.
pub(super) fn read_degree(input: &mut PanelInput<'_>) -> Result<u32, DomainError> {
    input.not_applicable(&[PIVOT, GUIDELINES, PICK_CHOOSER]);
    let degree = input.choice(DEGREE)?;
    let degree = degree.parse();
    degree.map_err(|_| input.refuse(DEGREE, "a whole number of one or more"))
}

/// Give the new curve of `reply` the pivot that the panel tells.
pub(crate) fn store_pivot(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    (reply, command): (&str, &str),
    values: &InitialPanelValues,
) -> Result<(), DomainError> {
    if !["Surface.CvCurve", "Surface.EditPointCurve"].contains(&command) {
        return Ok(());
    }
    let Some(id) = new_feature(reply)? else {
        return Ok(());
    };
    if let Some(pivot) = pivot_at(doc, eval, id, chosen_position(values))? {
        doc.store_object_pivots(id, ObjectPivots::at(pivot));
    }
    Ok(())
}

fn chosen_position(values: &InitialPanelValues) -> &str {
    match values.get(PIVOT) {
        Some(PanelValue::Choice(position)) => position,
        _ => FIRST_CV,
    }
}

fn new_feature(reply: &str) -> Result<Option<FeatureId>, DomainError> {
    let reply: Value = serde_json::from_str(reply).map_err(|cause| wire_err(reply, cause))?;
    Ok(reply["id"].as_u64().map(FeatureId))
}

fn pivot_at(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    id: FeatureId,
    position: &str,
) -> Result<Option<[f64; 3]>, DomainError> {
    if position == BOX_CENTER {
        return box_center(doc, eval, id);
    }
    let feature = doc.features().get(id);
    let feature = feature.map_err(|cause| wire_err("pivot of a curve", cause))?;
    let PartFeatureDefinition::Surfacing(made) = feature.definition() else {
        return Ok(None);
    };
    let SurfacingOperation::Curve3D { curve, .. } = made.operation() else {
        return Ok(None);
    };
    Ok(place_on(curve, position))
}

fn place_on(curve: &NurbsCurve3D, position: &str) -> Option<[f64; 3]> {
    match position {
        "Origin" => Some([0.0; 3]),
        "Last CV" => curve.control_points.last().copied(),
        "Curve Center" => curve.sample_by_arc_length(3).get(1).copied(),
        _ => curve.control_points.first().copied(),
    }
}

fn box_center(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    id: FeatureId,
) -> Result<Option<[f64; 3]>, DomainError> {
    let part = eval.evaluate(doc)?;
    let mut slots = part.evaluation().ordered_body_slots();
    let Some((_, body)) = slots.find(|((feature, _), _)| *feature == id) else {
        return Ok(None);
    };
    let all = body.bounding_box(part.scope(), part.document_guid());
    let all = all.map_err(|cause| wire_err("pivot of a curve", cause))?;
    let [low, high] = [0, 3].map(|first| [all[first], all[first + 1], all[first + 2]]);
    Ok(Some(vec3::scale(vec3::add(low, high), 0.5)))
}

#[cfg(test)]
#[path = "curve_options_tests.rs"]
mod tests;
