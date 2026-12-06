// SPDX-License-Identifier: GPL-2.0-only
//! Canonical wire dispatcher for the Part Bounded Context serving `METHOD_FEATURES_*`,
//! `METHOD_WORK_PLANES_*`, `METHOD_WORK_AXES_*`, `METHOD_WORK_POINTS_*`, and `METHOD_BODY_DELETE`.

use crate::{
    document::PartDocument,
    eval::PartEvaluationService,
    feature::FeatureId,
    features::{wire_add, wire_datums, wire_edit},
};
use oblikovati_api::wire::{
    AddFeatureArgs, BodyIndexArgs, CreateWorkAxisArgs, CreateWorkPlaneArgs, CreateWorkPointArgs,
    EditFeatureArgs, FeatureDetail, FeatureDetailResult, FeatureInfo, FeatureRefArgs,
    METHOD_BODY_DELETE, METHOD_FEATURES_ADD, METHOD_FEATURES_EDIT, METHOD_FEATURES_GET,
    METHOD_WORK_AXES_CREATE, METHOD_WORK_AXES_LIST, METHOD_WORK_PLANES_CREATE,
    METHOD_WORK_PLANES_LIST, METHOD_WORK_PLANES_REDEFINE, METHOD_WORK_POINTS_CREATE,
    METHOD_WORK_POINTS_LIST, RedefineWorkPlaneArgs,
};
use oblikovati_foundation::DomainError;
use serde::{Serialize, de::DeserializeOwned};

/// Dispatch one canonical Part wire method against a live [`PartDocument`] and [`PartEvaluationService`].
pub(crate) fn dispatch_wire(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    method: &str,
    request_json: &str,
) -> Result<String, DomainError> {
    match method {
        METHOD_FEATURES_ADD => handle_add(doc, eval, request_json),
        METHOD_FEATURES_GET => handle_get(doc, eval, request_json),
        METHOD_FEATURES_EDIT => handle_edit(doc, eval, request_json),
        METHOD_BODY_DELETE => handle_body_delete(doc, eval, request_json),
        METHOD_WORK_PLANES_CREATE => handle_create_plane(doc, eval, request_json),
        METHOD_WORK_PLANES_REDEFINE => handle_redefine_plane(doc, eval, request_json),
        METHOD_WORK_PLANES_LIST => handle_list_planes(doc, eval),
        METHOD_WORK_AXES_CREATE => handle_create_axis(doc, eval, request_json),
        METHOD_WORK_AXES_LIST => encode_json(&wire_datums::list_work_axes(doc)),
        METHOD_WORK_POINTS_CREATE => handle_create_point(doc, eval, request_json),
        METHOD_WORK_POINTS_LIST => encode_json(&wire_datums::list_work_points(doc)),
        other => Err(wire_add::wire_err(
            "part wire method",
            format!("supported canonical Part wire method, got {other:?}"),
        )),
    }
}

fn handle_add(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    request_json: &str,
) -> Result<String, DomainError> {
    let args: AddFeatureArgs = decode_json(METHOD_FEATURES_ADD, request_json)?;
    let (name, def) = wire_add::build_add_definition(doc, eval, &args)?;
    let kind = def.kind().to_owned();
    let id = doc.append_feature(&name, def)?;
    let _ = eval.evaluate(doc)?;
    encode_json(&FeatureInfo {
        id: id.0,
        name,
        kind,
        suppressed: false,
        health: String::new(),
    })
}

fn handle_body_delete(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    request_json: &str,
) -> Result<String, DomainError> {
    let args: BodyIndexArgs = decode_json(METHOD_BODY_DELETE, request_json)?;
    let def = wire_add::build_delete_body(doc, eval, args.body_index)?;
    let name = format!("DeleteBody{}", doc.features().features().len() + 1);
    let kind = def.kind().to_owned();
    let id = doc.append_feature(&name, def)?;
    let _ = eval.evaluate(doc)?;
    encode_json(&FeatureInfo {
        id: id.0,
        name,
        kind,
        suppressed: false,
        health: String::new(),
    })
}

fn handle_get(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    request_json: &str,
) -> Result<String, DomainError> {
    let args: FeatureRefArgs = decode_json(METHOD_FEATURES_GET, request_json)?;
    let _ = eval.evaluate(doc)?;
    encode_json(&feature_detail_result(doc, FeatureId(args.id))?)
}

fn handle_edit(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    request_json: &str,
) -> Result<String, DomainError> {
    let req: EditFeatureArgs = decode_json(METHOD_FEATURES_EDIT, request_json)?;
    let id = FeatureId(req.id);
    let current = doc
        .features()
        .get(id)
        .map_err(|e| wire_add::wire_err(METHOD_FEATURES_EDIT, e))?
        .definition()
        .clone();
    let updated = apply_edit_definition(&current, &req)?;
    doc.replace_feature(id, updated)?;
    let _ = eval.evaluate(doc)?;
    encode_json(&feature_detail_result(doc, id)?)
}

fn apply_edit_definition(
    current: &crate::feature::part::PartFeatureDefinition,
    req: &EditFeatureArgs,
) -> Result<crate::feature::part::PartFeatureDefinition, DomainError> {
    if wire_datums::is_datum(current) {
        return wire_datums::edit_datum(current, req);
    }
    wire_edit::apply_feature_edit(current, req)
}

fn handle_create_plane(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    request_json: &str,
) -> Result<String, DomainError> {
    let req: CreateWorkPlaneArgs = decode_json(METHOD_WORK_PLANES_CREATE, request_json)?;
    encode_json(&wire_datums::create_work_plane(doc, eval, &req)?)
}

fn handle_redefine_plane(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    request_json: &str,
) -> Result<String, DomainError> {
    let req: RedefineWorkPlaneArgs = decode_json(METHOD_WORK_PLANES_REDEFINE, request_json)?;
    encode_json(&wire_datums::redefine_work_plane(doc, eval, &req)?)
}

fn handle_list_planes(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
) -> Result<String, DomainError> {
    let evaluated = eval.evaluate(doc)?;
    encode_json(&wire_datums::list_work_planes(doc, &evaluated)?)
}

fn handle_create_axis(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    request_json: &str,
) -> Result<String, DomainError> {
    let req: CreateWorkAxisArgs = decode_json(METHOD_WORK_AXES_CREATE, request_json)?;
    encode_json(&wire_datums::create_work_axis(doc, eval, &req)?)
}

fn handle_create_point(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    request_json: &str,
) -> Result<String, DomainError> {
    let req: CreateWorkPointArgs = decode_json(METHOD_WORK_POINTS_CREATE, request_json)?;
    encode_json(&wire_datums::create_work_point(doc, eval, &req)?)
}

fn feature_detail_result(
    doc: &PartDocument,
    id: FeatureId,
) -> Result<FeatureDetailResult, DomainError> {
    let pos = feature_index(doc, id)?;
    let feat = doc
        .features()
        .get(id)
        .map_err(|e| wire_add::wire_err(METHOD_FEATURES_GET, e))?;
    let scalars = collect_scalars(doc, feat.definition());
    let feature_info = FeatureInfo {
        id: feat.id().0,
        name: feat.name().into(),
        kind: feat.definition().kind().into(),
        suppressed: doc.feature_suppressed(id)?,
        health: String::new(),
    };
    let feature = FeatureDetail {
        feature_info,
        index: pos as i64,
        scalars: (!scalars.is_empty()).then_some(scalars),
        ..FeatureDetail::default()
    };
    Ok(FeatureDetailResult { feature })
}

fn feature_index(doc: &PartDocument, id: FeatureId) -> Result<usize, DomainError> {
    doc.features()
        .features()
        .iter()
        .position(|f| f.id() == id)
        .ok_or_else(|| wire_add::wire_err(METHOD_FEATURES_GET, "existing feature id"))
}

fn collect_scalars(
    doc: &PartDocument,
    def: &crate::feature::part::PartFeatureDefinition,
) -> Vec<oblikovati_api::wire::FeatureScalar> {
    let scalars = wire_edit::feature_scalars(doc, def);
    if scalars.is_empty() {
        return wire_datums::datum_scalars(doc, def);
    }
    scalars
}

fn decode_json<T: DeserializeOwned>(subject: &str, raw: &str) -> Result<T, DomainError> {
    serde_json::from_str(raw).map_err(|e| wire_add::wire_err(subject, e))
}

fn encode_json<T: Serialize>(value: &T) -> Result<String, DomainError> {
    serde_json::to_string(value).map_err(|e| wire_add::wire_err("wire encode", e))
}
