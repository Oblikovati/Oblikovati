// SPDX-License-Identifier: GPL-2.0-only
//! The `features.edit` arguments of `Modify.DirectEdit`: another body, or another number.
use crate::{
    document::PartDocument,
    eval::PartEvaluationService,
    feature::{
        direct_edit::{DirectEditDefinition, DirectEditOperationKind},
        part::PartFeatureDefinition,
    },
    features::wire_helpers::{
        dto::{json_selector_str, resolve_body_selector},
        wire_err,
    },
};
use oblikovati_api::wire::EditFeatureArgs;
use oblikovati_foundation::{Dimension, DomainError, Quantity};
use serde_json::Value;

const SUBJECT: &str = "edit directEdit";

pub(super) fn apply_edit(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    def: &PartFeatureDefinition,
    req: &EditFeatureArgs,
) -> Result<PartFeatureDefinition, DomainError> {
    let PartFeatureDefinition::DirectEdit(d) = def else {
        return Err(wire_err(SUBJECT, "DirectEdit definition"));
    };
    let mut recipe = d.recipe();
    let first = recipe.operations.first_mut();
    let first = first.ok_or_else(|| wire_err(SUBJECT, "sub-operation"))?;
    let args = req.args.0.as_ref().unwrap_or(&Value::Null);
    require_same_mode(args, &first.kind)?;
    let body = json_selector_str(args, "body")?;
    let scalars = req.scalars.as_deref().unwrap_or_default();
    let number = scalars.iter().find(|entry| entry.index == 0);
    if body.is_none() && number.is_none() {
        let got = format!("{SUBJECT} scalars={scalars:?} args={args}");
        return Err(wire_err(got, "scalar 0 or a body argument"));
    }
    if let Some(number) = number {
        set_number(
            &mut first.kind,
            &number.value,
            evaluate(doc, &number.value)?,
        )?;
    }
    if let Some(body) = body {
        recipe.body = resolve_body_selector(&eval.evaluate(doc)?, body, "body")?;
    }
    let updated = DirectEditDefinition::from_recipe(recipe);
    let updated = updated.map_err(|cause| wire_err(SUBJECT, cause))?;
    Ok(PartFeatureDefinition::DirectEdit(Box::new(updated)))
}

/// Another mode needs other inputs, such as an axis, and an edit has no arguments for them.
fn require_same_mode(args: &Value, kind: &DirectEditOperationKind) -> Result<(), DomainError> {
    let current = kind.mode().label();
    match args.get("mode").filter(|mode| !mode.is_null()) {
        Some(mode)
            if !mode
                .as_str()
                .is_some_and(|mode| mode.eq_ignore_ascii_case(current)) =>
        {
            let expected = format!("{current:?}; make a new feature for another mode");
            Err(wire_err(format!("{SUBJECT} mode {mode}"), expected))
        }
        _ => Ok(()),
    }
}

fn evaluate(doc: &PartDocument, text: &str) -> Result<Quantity, DomainError> {
    let subject = format!("{SUBJECT} scalar {text:?}");
    let quantity = doc.parameters().evaluate_expression(text.trim());
    let quantity = quantity.map_err(|cause| wire_err(&subject, cause))?;
    match quantity.value.is_finite() {
        true => Ok(quantity),
        false => Err(wire_err(subject, "a finite number")),
    }
}

/// A number without a unit is a length in cm, or an angle in degrees.
fn set_number(
    kind: &mut DirectEditOperationKind,
    text: &str,
    quantity: Quantity,
) -> Result<(), DomainError> {
    let mode = kind.mode().label();
    let refuse = |expected: &str| {
        Err(wire_err(
            format!("{SUBJECT} {mode} scalar {text:?}"),
            expected,
        ))
    };
    let (value, dimension) = (quantity.value, quantity.dimension);
    let is_plain = dimension == Dimension::Unitless;
    match kind {
        DirectEditOperationKind::Scale {
            uniform, factors, ..
        } if is_plain && value > 0.0 => (*uniform, *factors) = (value, [value; 3]),
        DirectEditOperationKind::Scale { .. } => return refuse("a factor of more than zero"),
        DirectEditOperationKind::Move { translation, .. }
            if is_plain || dimension == Dimension::Length =>
        {
            translation[0] = value;
        }
        DirectEditOperationKind::Move { .. } => return refuse("a length"),
        DirectEditOperationKind::Rotate { angle_deg, .. } if is_plain => *angle_deg = value,
        DirectEditOperationKind::Rotate { angle_deg, .. } if dimension == Dimension::Angle => {
            *angle_deg = value.to_degrees();
        }
        DirectEditOperationKind::Rotate { .. } => return refuse("an angle"),
        DirectEditOperationKind::Size { .. } | DirectEditOperationKind::Delete { .. } => {
            return refuse("no number; this mode has none that can change");
        }
    }
    Ok(())
}
