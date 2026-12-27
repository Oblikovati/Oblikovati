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
    apply_direct_edit_patch(doc, eval, &mut recipe, req)?;
    let updated = DirectEditDefinition::from_recipe(recipe).map_err(|c| wire_err(SUBJECT, c))?;
    Ok(PartFeatureDefinition::DirectEdit(Box::new(updated)))
}

fn apply_direct_edit_patch(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    recipe: &mut crate::feature::direct_edit::DirectEditRecipe,
    req: &EditFeatureArgs,
) -> Result<(), DomainError> {
    let first = recipe
        .operations
        .first_mut()
        .ok_or_else(|| wire_err(SUBJECT, "sub-operation"))?;
    let args = req.args.0.as_ref().unwrap_or(&Value::Null);
    require_same_mode(args, &first.kind)?;
    let body = json_selector_str(args, "body")?;
    let number = req
        .scalars
        .as_deref()
        .unwrap_or_default()
        .iter()
        .find(|e| e.index == 0);
    if body.is_none() && number.is_none() {
        let msg = format!("{SUBJECT} scalars={:?} args={args}", req.scalars);
        return Err(wire_err(msg, "scalar 0 or a body argument"));
    }
    if let Some(n) = number {
        set_number(&mut first.kind, &n.value, evaluate(doc, &n.value)?)?;
    }
    if let Some(b) = body {
        recipe.body = resolve_body_selector(&eval.evaluate(doc)?, b, "body")?;
    }
    Ok(())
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
    qty: Quantity,
) -> Result<(), DomainError> {
    let mode = kind.mode().label();
    let err = |exp: &str| Err(wire_err(format!("{SUBJECT} {mode} scalar {text:?}"), exp));
    let (v, dim, plain) = (
        qty.value,
        qty.dimension,
        qty.dimension == Dimension::Unitless,
    );
    match kind {
        DirectEditOperationKind::Scale {
            uniform, factors, ..
        } if plain && v > 0.0 => {
            (*uniform, *factors) = (v, [v; 3]);
        }
        DirectEditOperationKind::Move { translation, .. } if plain || dim == Dimension::Length => {
            translation[0] = v;
        }
        DirectEditOperationKind::Rotate { angle_deg, .. } if plain || dim == Dimension::Angle => {
            *angle_deg = if plain { v } else { v.to_degrees() };
        }
        _ => return err(expected_scalar_kind(kind)),
    }
    Ok(())
}

fn expected_scalar_kind(kind: &DirectEditOperationKind) -> &'static str {
    match kind {
        DirectEditOperationKind::Scale { .. } => "a factor of more than zero",
        DirectEditOperationKind::Move { .. } => "a length",
        DirectEditOperationKind::Rotate { .. } => "an angle",
        DirectEditOperationKind::Size { .. } | DirectEditOperationKind::Delete { .. } => {
            "no number; this mode has none that can change"
        }
    }
}
