// SPDX-License-Identifier: GPL-2.0-only
//! `features.edit` with the arguments of `features.add`.
//!
//! The panel of a feature gives all of its arguments. An edit replaces some of them, and the add
//! path reads the result again, so an edit has the same checks and meaning as a new feature (#4308).
use super::{
    PartFeatureSlice,
    add_registry::add_feature_definition,
    linked_args::{SizeLinks, adopt_parameters},
    own_sizes::OwnSizes,
    panel_edit::{definition, linked_values, part_before},
    panel_input::PanelInput,
    spec_for,
    wire_helpers::wire_err,
};
use crate::{
    document::PartDocument,
    eval::PartEvaluationService,
    feature::{FeatureId, part::PartFeatureDefinition},
};
use oblikovati_api::wire::{EditFeatureArgs, FeatureScalar, ScalarEdit};
use oblikovati_foundation::DomainError;
use serde_json::{Value, json};

/// An argument that `features.get` also shows as a number.
pub(crate) struct ScalarArg {
    pub(crate) key: &'static str,
    pub(crate) label: &'static str,
    pub(crate) unit: &'static str,
}

/// The numbers of a feature; a number that the feature does not use is absent.
pub(crate) fn scalar_list<const N: usize>(
    args: &[ScalarArg; N],
    values: [Option<f64>; N],
) -> Vec<FeatureScalar> {
    let shown = (0..).zip(args).zip(values);
    let shown = shown.filter_map(|((index, arg), value)| Some((index, arg, value?)));
    shown
        .map(|(index, arg, value)| super::wire_helpers::scalar(index, arg.label, arg.unit, value))
        .collect()
}

/// Make the definition again with the arguments and the numbers of `request`.
pub(crate) fn edit_with_args(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    request: &EditFeatureArgs,
    scalars: &[ScalarArg],
) -> Result<PartFeatureDefinition, DomainError> {
    let (kind, linked) = current_args(doc, eval, FeatureId(request.id))?;
    let mut args = linked.clone();
    change_args(&mut args, request, (scalars, &kind))?;
    make_again(doc, eval, FeatureId(request.id), (&kind, &linked, args))
}

/// Make the feature `id`, which has the arguments `linked`, with `args` as a new feature does.
pub(crate) fn make_again(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    id: FeatureId,
    (kind, linked, mut args): (&str, &Value, Value),
) -> Result<PartFeatureDefinition, DomainError> {
    let (sizes, mut before) = (OwnSizes::of(doc, id), part_before(doc, id)?);
    sizes.take_arguments(&mut before, linked, &mut args)?;
    let made = add_feature_definition(&mut before, eval, kind, &args, SizeLinks::Make)?;
    let definition = made.1.with_curve_key_type_of(definition(doc, id)?);
    adopt_parameters(doc, &before, &definition)?;
    sizes.follow(doc, &before)?;
    Ok(definition)
}

/// Put the numbers and the arguments of `request` into the arguments of the feature.
fn change_args(
    args: &mut Value,
    request: &EditFeatureArgs,
    (scalars, kind): (&[ScalarArg], &str),
) -> Result<(), DomainError> {
    for edit in request.scalars.iter().flatten() {
        let (key, text) = scalar_text(edit, scalars, kind)?;
        args[key] = json!(text);
    }
    replace_args(args, request.args.0.as_ref())
}

/// The kind and all arguments that make the feature as it is now.
fn current_args(
    doc: &PartDocument,
    eval: &mut PartEvaluationService,
    id: FeatureId,
) -> Result<(String, Value), DomainError> {
    let (slice, shown) = linked_values(doc, id)?;
    PartFeatureSlice::require_complete(&slice, doc, eval, id, &shown)?;
    let mut before = part_before(doc, id)?;
    let part = eval.evaluate(&mut before)?;
    let spec = spec_for(slice.kind());
    let input = PanelInput::new(&before, &part, spec, &shown);
    let mut body = input.request(spec.panel_request)?.body;
    let kind = body["kind"].as_str().unwrap_or_default().to_owned();
    Ok((kind, body["args"].take()))
}

/// A number without a unit has the unit that `features.get` shows.
fn scalar_text(
    edit: &ScalarEdit,
    scalars: &[ScalarArg],
    kind: &str,
) -> Result<(&'static str, String), DomainError> {
    let arg = usize::try_from(edit.index)
        .ok()
        .and_then(|index| scalars.get(index));
    let arg = arg.ok_or_else(|| {
        let subject = format!("edit {kind} scalar {}", edit.index);
        wire_err(subject, format!("an index less than {}", scalars.len()))
    })?;
    let value = edit.value.trim();
    match value.parse::<f64>() {
        Ok(_) if arg.unit != "ul" => Ok((arg.key, format!("{value} {}", arg.unit))),
        _ => Ok((arg.key, value.to_owned())),
    }
}

/// Null removes an argument; each other value replaces it.
pub(crate) fn replace_args(args: &mut Value, changes: Option<&Value>) -> Result<(), DomainError> {
    let Some(changes) = changes.filter(|changes| !changes.is_null()) else {
        return Ok(());
    };
    let (Some(args), Some(changes)) = (args.as_object_mut(), changes.as_object()) else {
        return Err(wire_err(
            format!("edit args {changes}"),
            "an object with arguments",
        ));
    };
    for (key, value) in changes {
        match value.is_null() {
            true => drop(args.remove(key)),
            false => drop(args.insert(key.clone(), value.clone())),
        }
    }
    Ok(())
}
