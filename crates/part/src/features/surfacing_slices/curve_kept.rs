// SPDX-License-Identifier: GPL-2.0-only
//! The inputs of a curve that its panel keeps but does not show: the knots, the weights, and the
//! attachment of each end. Without them, each edit of such a curve is refused (#4405).
use super::panel_parts::shown_reference;
use crate::{
    feature::surfacing_feature::{
        CurveEditRecipe, CurveSnapAt, CurveSnapRecipe, SurfacingFeatureDefinition,
    },
    features::{field::picks, panel_input::PanelInput, spec::prelude::*},
    surfacing::ContinuityOrder,
};
use serde_json::{Value, json};

const KNOTS: &str = "knots";
const WEIGHTS: &str = "weights";
/// The field with the curve of an attachment, the field with its settings, and its argument.
const ENDS: [[&str; 3]; 2] = [
    ["startTarget", "startAttachment", "startSnap"],
    ["endTarget", "endAttachment", "endSnap"],
];

pub(super) const FIELDS: [FieldBlueprint; 6] = [
    kept(KNOTS, "Knots"),
    kept(WEIGHTS, "Weights"),
    picks(ENDS[0][0], "Start Target", SelectorKind::Curve, 0, Some(1)),
    kept(ENDS[0][1], "Start Attachment"),
    picks(ENDS[1][0], "End Target", SelectorKind::Curve, 0, Some(1)),
    kept(ENDS[1][1], "End Attachment"),
];

const fn kept(id: &'static str, label: &'static str) -> FieldBlueprint {
    FieldBlueprint::Text {
        id,
        label,
        required: false,
    }
}

/// True when the panel shows `field`.
pub(crate) fn is_shown(field: &str) -> bool {
    let is_end = ENDS
        .iter()
        .any(|[target, settings, _]| [*target, *settings].contains(&field));
    !is_end && ![KNOTS, WEIGHTS].contains(&field)
}

/// True when the values come from a curve that the panel changes.
pub(super) fn is_edit(values: &InitialPanelValues) -> bool {
    values.contains_key(KNOTS)
}

/// Add the kept inputs to the arguments of a curve with `points` points.
pub(super) fn add_args(input: &mut PanelInput<'_>, args: &mut Value) -> Result<(), DomainError> {
    let spacing = args["parametrization"]
        .as_str()
        .unwrap_or_default()
        .to_owned();
    let count = args["points"].as_array().map_or(0, Vec::len);
    if let Some(knots) = kept_knots(input, (&spacing, count))? {
        args[KNOTS] = knots;
    }
    if let Some(text) = input.note(WEIGHTS)? {
        args[WEIGHTS] = parsed(input, WEIGHTS, &text)?;
    }
    for [target, settings, argument] in ENDS {
        if let Some(attached) = attachment(input, target, settings)? {
            args[argument] = attached;
        }
    }
    Ok(())
}

/// The knots belong to a number of points and to a parametrization. When the user changes one of
/// them in the panel, the solver makes new knots.
fn kept_knots(
    input: &mut PanelInput<'_>,
    current: (&str, usize),
) -> Result<Option<Value>, DomainError> {
    let Some(text) = input.note(KNOTS)? else {
        return Ok(None);
    };
    let kept = parsed(input, KNOTS, &text)?;
    let is_current = kept["for"] == json!([current.0, current.1]);
    Ok(is_current.then(|| kept["values"].clone()))
}

fn attachment(
    input: &mut PanelInput<'_>,
    target: &'static str,
    settings: &'static str,
) -> Result<Option<Value>, DomainError> {
    let text = input.note(settings)?;
    if input.optional_pick(target)?.is_none() {
        return Ok(None);
    }
    let text = text.unwrap_or_else(|| "{}".into());
    let mut attached = parsed(input, settings, &text)?;
    attached["target"] = input.curves(target)?.remove(0);
    Ok(Some(attached))
}

fn parsed(input: &PanelInput<'_>, field: &str, text: &str) -> Result<Value, DomainError> {
    serde_json::from_str(text).map_err(|_| input.refuse(field, format!("JSON, got {text:?}")))
}

/// The kept inputs of `curve` as panel values.
pub(super) fn show(curve: &SurfacingFeatureDefinition, spacing: &str) -> InitialPanelValues {
    let Some(CurveEditRecipe::Snapped {
        base_points,
        weights,
        knots,
        start_snap,
        end_snap,
        ..
    }) = curve.curve_edit_recipe()
    else {
        return InitialPanelValues::new();
    };
    let owner = json!([spacing.to_lowercase(), base_points.len()]);
    let knots = knots.as_ref().map(|it| kept_with_owner(owner, it));
    let weights = weights.as_ref().map(|it| json!(it));
    let mut shown = panel_map([(KNOTS, text(knots)), (WEIGHTS, text(weights))]);
    shown.extend(shown_ends(curve, [*start_snap, *end_snap]));
    shown
}

fn kept_with_owner(owner: Value, knots: &[f64]) -> Value {
    json!({ "for": owner, "values": knots })
}

fn shown_ends(
    curve: &SurfacingFeatureDefinition,
    snaps: [Option<CurveSnapRecipe>; 2],
) -> InitialPanelValues {
    let refs = &curve.input_refs().sketch_curve_refs;
    let ends = ENDS.into_iter().zip(snaps);
    let ends = ends.flat_map(|([target, settings, _], snap)| {
        let picked = snap.and_then(|snap| shown_reference(refs.get(snap.target_ref_index)?));
        [
            (target.to_owned(), sel_val(picked.into_iter().collect())),
            (settings.to_owned(), text(snap.map(settings_of))),
        ]
    });
    ends.collect()
}

fn text(value: Option<Value>) -> PanelValue {
    PanelValue::Text(value.map_or_else(String::new, |value| value.to_string()))
}

pub(super) fn settings_of(snap: CurveSnapRecipe) -> Value {
    let mut settings = json!({
        "continuity": continuity_name(snap.continuity),
        "scale": snap.scale.to_string(),
        "flip": snap.flip,
    });
    match snap.at {
        CurveSnapAt::Start => settings["at"] = json!("start"),
        CurveSnapAt::End => settings["at"] = json!("end"),
        CurveSnapAt::Param(at) => {
            settings["at"] = json!("param");
            settings["t"] = json!(at);
        }
    }
    settings
}

fn continuity_name(order: ContinuityOrder) -> &'static str {
    match order {
        ContinuityOrder::G1Tangent => "g1",
        ContinuityOrder::G2Curvature => "g2",
        ContinuityOrder::G3CurvatureRate => "g3",
        _ => "g0",
    }
}
