// SPDX-License-Identifier: GPL-2.0-only
//! Thin canonical wire router for the Part Bounded Context delegating all feature and datum
//! logic to the owning vertical `crates/part/src/features/<name>/` slices.

use crate::{
    document::PartDocument,
    eval::{EvaluatedPart, PartEvaluationService},
    feature::{FeatureId, part::PartFeatureDefinition},
    features::{
        PartFeatureKind,
        add_registry::add_feature_definition,
        delete_body,
        linked_args::SizeLinks,
        own_sizes::OwnSizes,
        sized_datum::edit_expression,
        source_files, spec_for,
        surfacing_slices::linked_sizes,
        wire_ext::{decode_json, encode_json},
        wire_helpers::{require_non_empty_edit, wire_err},
        work_axis, work_plane, work_point,
    },
};
use oblikovati_api::wire::{
    AddFeatureArgs, BodyIndexArgs, CreateWorkAxisArgs, CreateWorkPointArgs, EditFeatureArgs,
    FeatureDetail, FeatureDetailResult, FeatureInfo, FeatureRefArgs, METHOD_BODY_DELETE,
    METHOD_FEATURES_ADD, METHOD_FEATURES_EDIT, METHOD_FEATURES_GET, METHOD_WORK_AXES_CREATE,
    METHOD_WORK_AXES_LIST, METHOD_WORK_PLANES_CREATE, METHOD_WORK_PLANES_FLIP_NORMAL,
    METHOD_WORK_PLANES_LIST, METHOD_WORK_PLANES_REDEFINE, METHOD_WORK_POINTS_CREATE,
    METHOD_WORK_POINTS_LIST,
};
use oblikovati_foundation::DomainError;
use serde::{Serialize, de::DeserializeOwned};
use serde_json::Value;

/// Dispatch one canonical Part wire method against a live [`PartDocument`] and [`PartEvaluationService`].
pub(crate) fn dispatch_wire(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    method: &str,
    request_json: &str,
) -> Result<String, DomainError> {
    match method {
        METHOD_FEATURES_ADD => add_feature(doc, eval, request_json, SizeLinks::Make),
        METHOD_FEATURES_GET => handle_get(doc, eval, request_json),
        METHOD_FEATURES_EDIT => handle_edit(doc, eval, request_json),
        METHOD_BODY_DELETE => handle_body_delete(doc, eval, request_json),
        _ => dispatch_non_core_wire(doc, eval, method, request_json),
    }
}

fn dispatch_non_core_wire(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    method: &str,
    json: &str,
) -> Result<String, DomainError> {
    if let Some(reply) =
        crate::features::wire_lifecycle::try_dispatch_lifecycle(doc, eval, method, json)
    {
        return reply;
    }
    dispatch_datum_wire(doc, eval, method, json)
}

fn dispatch_datum_wire(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    method: &str,
    json: &str,
) -> Result<String, DomainError> {
    match method {
        METHOD_WORK_PLANES_CREATE
        | METHOD_WORK_PLANES_REDEFINE
        | METHOD_WORK_PLANES_FLIP_NORMAL
        | METHOD_WORK_PLANES_LIST => dispatch_plane_wire(doc, eval, method, json),
        METHOD_WORK_AXES_CREATE | METHOD_WORK_AXES_LIST => {
            dispatch_axis_wire(doc, eval, method, json)
        }
        METHOD_WORK_POINTS_CREATE | METHOD_WORK_POINTS_LIST => {
            dispatch_point_wire(doc, eval, method, json)
        }
        _ => crate::features::wire_ext::dispatch_extended(doc, eval, method, json),
    }
}

fn dispatch_plane_wire(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    method: &str,
    json: &str,
) -> Result<String, DomainError> {
    use work_plane::wire as wp;
    match method {
        METHOD_WORK_PLANES_CREATE => call_typed_wire(doc, eval, method, json, wp::create),
        METHOD_WORK_PLANES_REDEFINE => call_typed_wire(doc, eval, method, json, wp::redefine),
        METHOD_WORK_PLANES_FLIP_NORMAL => call_typed_wire(doc, eval, method, json, wp::flip_normal),
        _ => list_work_planes(doc, eval),
    }
}

fn list_work_planes(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
) -> Result<String, DomainError> {
    let evaluated = eval.evaluate(doc)?;
    encode_json(&work_plane::wire::list(doc, &evaluated)?)
}

fn call_typed_wire<Req: DeserializeOwned, Res: Serialize>(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    method: &str,
    json: &str,
    handler: fn(&mut PartDocument, &mut PartEvaluationService, &Req) -> Result<Res, DomainError>,
) -> Result<String, DomainError> {
    let req: Req = decode_json(method, json)?;
    encode_json(&handler(doc, eval, &req)?)
}

fn dispatch_axis_wire(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    method: &str,
    json: &str,
) -> Result<String, DomainError> {
    if method == METHOD_WORK_AXES_CREATE {
        let req: CreateWorkAxisArgs = decode_json(method, json)?;
        return encode_json(&work_axis::wire::create(doc, eval, &req)?);
    }
    let evaluated = eval.evaluate(doc)?;
    encode_json(&work_axis::wire::list(doc, &evaluated))
}

fn dispatch_point_wire(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    method: &str,
    json: &str,
) -> Result<String, DomainError> {
    if method == METHOD_WORK_POINTS_CREATE {
        let req: CreateWorkPointArgs = decode_json(method, json)?;
        return encode_json(&work_point::wire::create(doc, eval, &req)?);
    }
    let evaluated = eval.evaluate(doc)?;
    encode_json(&work_point::wire::list(doc, &evaluated))
}

fn resolve_added_name(doc: &PartDocument, given: &Value, fallback: &str) -> String {
    match given.get("name").and_then(Value::as_str) {
        Some(name) if !name.trim().is_empty() => name.to_owned(),
        _ => next_feature_name(doc, fallback),
    }
}

/// Answer `features.add`; `links` tells if the sizes of the request become parameters.
pub(super) fn add_feature(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    request_json: &str,
    links: SizeLinks,
) -> Result<String, DomainError> {
    let args: AddFeatureArgs = decode_json(METHOD_FEATURES_ADD, request_json)?;
    let given = args.args.0.as_ref().unwrap_or(&Value::Null);
    let (name, def) = add_feature_definition(doc, eval, &args.kind, given, links)?;
    let name = resolve_added_name(doc, given, &name);
    let (is_wrapped, kind) = (is_wrapped_cylinder_prism(doc, &def), def.kind().to_owned());
    let id = doc.append_feature(&name, def)?;
    let evaluated = eval.evaluate(doc)?;
    let health = evaluated.feature_health_summary(id);
    if is_wrapped && !health.is_empty() {
        return Err(refuse_wrapped(doc, id, health));
    }
    let reply = added_feature_reply(id, name, kind, health, evaluated.body_count());
    encode_json(&reply)
}

fn refuse_wrapped(doc: &mut PartDocument, id: FeatureId, health: String) -> DomainError {
    let _ = doc.delete_feature(id);
    wire_err("wrapped cylinder extrude", health)
}

fn added_feature_reply(
    id: FeatureId,
    name: String,
    kind: String,
    health: String,
    bodies: usize,
) -> AddedFeatureReply {
    AddedFeatureReply {
        feature: name.clone(),
        bodies,
        healthy: health.is_empty(),
        reason: health.clone(),
        info: active_feature_info(id, name, kind, health),
    }
}

/// Number a feature without a given name: later features refer to their sources by name.
pub(super) fn next_feature_name(doc: &PartDocument, prefix: &str) -> String {
    let features = doc.features().features();
    let is_free = |name: &String| features.iter().all(|feature| feature.name() != name);
    let mut numbered = (1..).map(|number| format!("{prefix}{number}"));
    numbered.find(is_free).unwrap_or_else(|| prefix.to_owned())
}

/// The reply of `features.add`; add-ins read `healthy` to know that the kernel made the feature.
#[derive(Serialize)]
struct AddedFeatureReply {
    #[serde(flatten)]
    info: FeatureInfo,
    feature: String,
    bodies: usize,
    healthy: bool,
    #[serde(skip_serializing_if = "String::is_empty")]
    reason: String,
}

fn active_feature_info(id: FeatureId, name: String, kind: String, health: String) -> FeatureInfo {
    FeatureInfo {
        id: id.0,
        name,
        kind,
        suppressed: false,
        health,
    }
}

fn is_wrapped_cylinder_prism(doc: &PartDocument, def: &PartFeatureDefinition) -> bool {
    let PartFeatureDefinition::SketchPrism(prism) = def else {
        return false;
    };
    doc.sketches()
        .get(prism.sketch())
        .is_ok_and(|placed| placed.is_wrapped_cylinder())
}

fn handle_body_delete(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    request_json: &str,
) -> Result<String, DomainError> {
    let args: BodyIndexArgs = decode_json(METHOD_BODY_DELETE, request_json)?;
    let def = delete_body::wire_delete(doc, eval, args.body_index)?;
    let name = format!("DeleteBody{}", doc.features().features().len() + 1);
    let kind = def.kind().to_owned();
    let id = doc.append_feature(&name, def)?;
    let evaluated = eval.evaluate(doc)?;
    encode_json(&FeatureInfo {
        id: id.0,
        name,
        kind,
        suppressed: false,
        health: evaluated.feature_health_summary(id),
    })
}

fn handle_get(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    request_json: &str,
) -> Result<String, DomainError> {
    let args: FeatureRefArgs = decode_json(METHOD_FEATURES_GET, request_json)?;
    let evaluated = eval.evaluate(doc)?;
    encode_json(&feature_detail_result(doc, &evaluated, FeatureId(args.id))?)
}

/// The edit goes to a copy of the part, thus an edit that fails changes no parameter.
fn handle_edit(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    request_json: &str,
) -> Result<String, DomainError> {
    let req: EditFeatureArgs = decode_json(METHOD_FEATURES_EDIT, request_json)?;
    require_non_empty_edit(&req)?;
    let id = FeatureId(req.id);
    let mut edited = doc.clone();
    let sizes = OwnSizes::of(doc, id);
    edit_feature(&mut edited, eval, &sizes, req)?;
    edited.remove_unread_parameters(&sizes.identities())?;
    *doc = edited;
    let evaluated = eval.evaluate(doc)?;
    encode_json(&feature_detail_result(doc, &evaluated, id)?)
}

fn edit_feature(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    sizes: &OwnSizes,
    mut req: EditFeatureArgs,
) -> Result<(), DomainError> {
    edit_linked_scalars(doc, sizes, &mut req)?;
    if require_non_empty_edit(&req).is_err() {
        return Ok(());
    }
    let current = current_definition(doc, FeatureId(req.id))?;
    let slots = feature_scalars(doc, &current);
    let edit_slots = scalar_edit_slots(&current, &slots);
    super::wire_helpers::normalize_edit_scalars(doc, &edit_slots, &mut req)?;
    let updated = match source_files::edit(doc, eval, &current, &req) {
        Some(updated) => updated?,
        None => edit_with_slice(doc, eval, &current, &req)?,
    };
    doc.replace_feature(FeatureId(req.id), linked_sizes::keep_followed(doc, updated))
}

/// A number that a parameter of the feature drives is the expression of that parameter.
fn edit_linked_scalars(
    doc: &mut PartDocument,
    sizes: &OwnSizes,
    req: &mut EditFeatureArgs,
) -> Result<(), DomainError> {
    let current = current_definition(doc, FeatureId(req.id))?;
    let mut others = Vec::new();
    for edit in req.scalars.take().into_iter().flatten() {
        match scalar_driver(doc, sizes, &current, edit.index) {
            Some(name) => sizes.set_scalar(doc, name, &edit.value)?,
            None if edit_expression(doc, FeatureId(req.id), (edit.index, &edit.value))? => {}
            None => others.push(edit),
        }
    }
    req.scalars = (!others.is_empty()).then_some(others);
    Ok(())
}

fn scalar_driver<'a>(
    doc: &PartDocument,
    sizes: &'a OwnSizes,
    def: &PartFeatureDefinition,
    index: i64,
) -> Option<&'a str> {
    let spec = spec_for(PartFeatureKind::from_definition(def)?);
    sizes.driver_of(doc, &|sheet| {
        let current = linked_sizes::current(def, sheet);
        let mut scalars = (spec.scalars)(&current, sheet).into_iter();
        let scalar = scalars.find(|scalar| scalar.index == index)?;
        Some(scalar.value)
    })
}

const TRIM_MODE_TOKENS: &[&str] = &[
    "keepInside",
    "inside",
    "keepOutside",
    "outside",
    "divide",
    "both",
];
const REMOVE_SIDE_TOKENS: &[&str] = &[
    "positive",
    "negative",
    "keepInside",
    "inside",
    "keepOutside",
    "outside",
];

fn scalar_edit_slots<'a>(
    def: &PartFeatureDefinition,
    slots: &'a [oblikovati_api::wire::FeatureScalar],
) -> Vec<super::wire_helpers::ScalarEditSlot<'a>> {
    slots
        .iter()
        .map(|scalar| super::wire_helpers::ScalarEditSlot {
            scalar,
            allowed_tokens: allowed_enum_tokens(def, scalar.index),
        })
        .collect()
}

fn allowed_enum_tokens(def: &PartFeatureDefinition, index: i64) -> &'static [&'static str] {
    use crate::feature::surfacing_feature::SurfacingOperation;
    if index != 0 {
        return &[];
    }
    match def {
        PartFeatureDefinition::SurfaceTrim(_) => REMOVE_SIDE_TOKENS,
        PartFeatureDefinition::Surfacing(s)
            if matches!(s.operation(), SurfacingOperation::TrimSurface { .. }) =>
        {
            TRIM_MODE_TOKENS
        }
        _ => &[],
    }
}

fn edit_with_slice(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    current: &PartFeatureDefinition,
    request: &EditFeatureArgs,
) -> Result<PartFeatureDefinition, DomainError> {
    let kind = PartFeatureKind::from_definition(current)
        .ok_or_else(|| wire_err(METHOD_FEATURES_EDIT, "supported PartFeatureKind"))?;
    (spec_for(kind).apply_edit)(doc, eval, current, request)
}

/// The definition with the present values of its parameters.
fn current_definition(
    doc: &PartDocument,
    id: FeatureId,
) -> Result<PartFeatureDefinition, DomainError> {
    doc.features()
        .get(id)
        .map(|f| linked_sizes::current(f.definition(), doc.parameters()))
        .map_err(|e| wire_err(METHOD_FEATURES_EDIT, e))
}

pub(super) fn feature_detail_result(
    doc: &PartDocument,
    evaluated: &EvaluatedPart,
    id: FeatureId,
) -> Result<FeatureDetailResult, DomainError> {
    let pos = feature_index(doc, id)?;
    let feat = doc
        .features()
        .get(id)
        .map_err(|e| wire_err(METHOD_FEATURES_GET, e))?;
    let scalars = linked_scalars(doc, id, feat.definition());
    let feature_info = build_feature_info(doc, evaluated, id, feat.name(), feat.definition())?;
    let feature = FeatureDetail {
        feature_info,
        index: pos as i64,
        scalars: (!scalars.is_empty()).then_some(scalars),
        ..FeatureDetail::default()
    };
    Ok(FeatureDetailResult { feature })
}

/// The numbers of a feature, with the parameter and the expression that drive each of them.
fn linked_scalars(
    doc: &PartDocument,
    id: FeatureId,
    def: &PartFeatureDefinition,
) -> Vec<oblikovati_api::wire::FeatureScalar> {
    let (sizes, mut scalars) = (OwnSizes::of(doc, id), feature_scalars(doc, def));
    for scalar in &mut scalars {
        let Some(name) = scalar_driver(doc, &sizes, def, scalar.index) else {
            continue;
        };
        if let Some((parameter, source)) = sizes.expression(name) {
            scalar.parameter_id = parameter;
            scalar.expression = source.to_owned();
        }
    }
    scalars
}

fn feature_scalars(
    doc: &PartDocument,
    def: &PartFeatureDefinition,
) -> Vec<oblikovati_api::wire::FeatureScalar> {
    PartFeatureKind::from_definition(def)
        .map(|k| {
            let current = linked_sizes::current(def, doc.parameters());
            (spec_for(k).scalars)(&current, doc.parameters())
        })
        .unwrap_or_default()
}

pub(super) fn build_feature_info(
    doc: &PartDocument,
    evaluated: &EvaluatedPart,
    id: FeatureId,
    name: &str,
    def: &PartFeatureDefinition,
) -> Result<FeatureInfo, DomainError> {
    Ok(FeatureInfo {
        id: id.0,
        name: name.into(),
        kind: def.kind().into(),
        suppressed: doc.feature_suppressed(id)?,
        health: evaluated.feature_health_summary(id),
    })
}

fn feature_index(doc: &PartDocument, id: FeatureId) -> Result<usize, DomainError> {
    doc.features()
        .features()
        .iter()
        .position(|f| f.id() == id)
        .ok_or_else(|| wire_err(METHOD_FEATURES_GET, "existing feature id"))
}
