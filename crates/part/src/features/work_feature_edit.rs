// SPDX-License-Identifier: GPL-2.0-only
//! `workFeatures.edit`: the name, the text in the view, and the inputs of a work feature that is
//! in the part already (#4430).

use super::{
    feature_args::refuse_unused,
    own_sizes::OwnSizes,
    sized_datum::{replace_size, size_text, with_axis_size},
    wire_ext::{decode_json, encode_json},
    wire_helpers::{vec3_from, wire_err},
    wire_lifecycle::{parse_origin_item, resolve_user_datum_ref},
    work_axis::located::LocatedAxis,
    work_point::attached,
};
use crate::{
    document::PartDocument, eval::PartEvaluationService, feature::FeatureId,
    feature::work_geometry::DatumLength,
};
use oblikovati_api::wire::{EditWorkFeatureArgs, EditWorkFeatureResult, METHOD_WORK_FEATURES_EDIT};
use oblikovati_foundation::{Dimension, DomainError};
use serde_json::json;

/// The edit goes to a copy of the part, thus an edit that fails changes nothing.
pub(super) fn handle(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    request: &str,
) -> Result<String, DomainError> {
    let args: EditWorkFeatureArgs = decode_json(METHOD_WORK_FEATURES_EDIT, request)?;
    let id = user_datum(doc, &args.ref_)?;
    let (mut changed, sizes) = (doc.clone(), OwnSizes::of(doc, id));
    edit_inputs(&mut changed, eval, id, &args)?;
    edit_label(&mut changed, id, &args)?;
    changed.remove_unread_parameters(&sizes.identities())?;
    *doc = changed;
    result(doc, eval, id, args.ref_)
}

fn user_datum(doc: &PartDocument, ref_: &str) -> Result<FeatureId, DomainError> {
    if parse_origin_item(ref_).is_none() {
        return resolve_user_datum_ref(doc, ref_);
    }
    let subject = format!("{METHOD_WORK_FEATURES_EDIT} {ref_:?}");
    let expected = "a work feature of the user, not one of the origin";
    Err(wire_err(subject, expected))
}

fn result(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    id: FeatureId,
    ref_: String,
) -> Result<String, DomainError> {
    let reason = eval.evaluate(doc)?.feature_defect_text(id);
    let feature = doc.features().get(id);
    let feature = feature.map_err(|cause| wire_err(METHOD_WORK_FEATURES_EDIT, cause))?;
    encode_json(&EditWorkFeatureResult {
        ref_,
        name: feature.name().to_owned(),
        healthy: reason.is_empty(),
        reason,
    })
}

fn edit_label(
    doc: &mut PartDocument,
    id: FeatureId,
    args: &EditWorkFeatureArgs,
) -> Result<(), DomainError> {
    if let Some(name) = args.name.as_deref() {
        doc.rename_feature(id, name)?;
    }
    match args.show_name.as_deref() {
        Some(is_shown) => doc.set_datum_name_shown(id, *is_shown),
        None => Ok(()),
    }
}

/// Each kind of work feature refuses the inputs of the other kinds.
fn edit_inputs(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    id: FeatureId,
    args: &EditWorkFeatureArgs,
) -> Result<(), DomainError> {
    let feature = doc.features().get(id);
    let feature = feature.map_err(|cause| wire_err(METHOD_WORK_FEATURES_EDIT, cause))?;
    let kind = feature.definition().kind();
    refuse_other_inputs(kind, args)?;
    if kind == "work-axis" {
        return edit_axis(doc, id, args);
    }
    let evaluated = eval.evaluate(doc)?;
    match attached::edited((doc, &evaluated), id, args)? {
        Some(point) => doc.replace_feature(id, point),
        None => Ok(()),
    }
}

fn refuse_other_inputs(kind: &str, args: &EditWorkFeatureArgs) -> Result<(), DomainError> {
    let (no_point, no_axis) = (kind != "work-point", kind != "work-axis");
    let unused = [
        ("at", args.at.is_some() && no_point),
        ("attachment", args.attachment.is_some() && no_point),
        ("param", args.param.is_some() && no_point),
        ("uv", args.uv.is_some() && no_point),
        ("origin", args.origin.is_some() && no_axis),
        ("direction", args.direction.is_some() && no_axis),
        ("length", !args.length.trim().is_empty() && no_axis),
    ];
    refuse_unused(METHOD_WORK_FEATURES_EDIT, &unused)
}

fn edit_axis(
    doc: &mut PartDocument,
    id: FeatureId,
    args: &EditWorkFeatureArgs,
) -> Result<(), DomainError> {
    let length = args.length.trim();
    if args.origin.is_none() && args.direction.is_none() && length.is_empty() {
        return Ok(());
    }
    let mut axis = located(doc, id)?;
    if let Some(origin) = args.origin.as_deref() {
        axis.origin = vec3_from(Some(origin), [0.0; 3])?.map(DatumLength::Constant);
    }
    axis.direction = vec3_from(args.direction.as_deref(), axis.direction)?;
    match length.is_empty() {
        true => doc.replace_feature(id, axis.definition()?),
        false => set_length(doc, id, axis, length),
    }
}

/// The length 0 removes the end. Another length keeps the parameter that the axis has for it.
fn set_length(
    doc: &mut PartDocument,
    id: FeatureId,
    mut axis: LocatedAxis,
    length: &str,
) -> Result<(), DomainError> {
    let text = size_text(doc, length, Dimension::Length);
    let value = doc.parameters().evaluate_expression(&text);
    let value = value.map_err(|cause| wire_err(format!("length {length:?}"), cause))?;
    let parameter = axis.length.take().and_then(DatumLength::parameter);
    if value.value == 0.0 {
        return doc.replace_feature(id, axis.definition()?);
    }
    replace_size(doc, id, (parameter, &text), |doc, text| {
        with_axis_size(doc, axis, (LocatedAxis::LENGTH, &json!(text)))
    })
}

fn located(doc: &PartDocument, id: FeatureId) -> Result<LocatedAxis, DomainError> {
    let feature = doc.features().get(id).ok();
    let axis = feature.and_then(|feature| LocatedAxis::of(feature.definition()));
    axis.ok_or_else(|| {
        let subject = format!("{METHOD_WORK_FEATURES_EDIT} axis/{}", id.0);
        wire_err(
            subject,
            "an axis of the kind \"line\" for origin, direction and length",
        )
    })
}

#[cfg(test)]
#[path = "work_feature_edit_tests.rs"]
mod tests;
