// SPDX-License-Identifier: GPL-2.0-only
//! The bodies of a part as `body.list` reports them, with or without the keys of their entities.
use super::{
    PartFeatureSlice,
    body_name::default_name,
    wire_ext::{body_key_and_topo, build_body_info_entry, decode_json, encode_json},
    wire_helpers::wire_err,
};
use crate::{
    document::PartDocument,
    eval::{EvaluatedPart, PartEvaluationService},
    feature::FeatureId,
    kernel::{
        NamedSolid, TopologySummary,
        body_queries::{hex_key, hex_keys},
    },
};
use oblikovati_api::wire::{BodyInfo, BodyListArgs, BodyListResult, METHOD_BODY_LIST};
use oblikovati_foundation::DomainError;

impl PartFeatureSlice {
    /// Each body with its name, state, and counts, but without `face_keys` and `edge_keys`. A dense
    /// mesh has some hundred thousand keys, and the host reads this list after each call (#4410).
    ///
    /// ```
    /// use oblikovati_foundation::DocumentId;
    /// use oblikovati_part::{PartDocument, PartEvaluationService, PartFeatureSlice};
    /// let mut doc = PartDocument::new(DocumentId::new(1).unwrap(), "Bracket");
    /// let evaluated = PartEvaluationService::new().evaluate(&mut doc).unwrap();
    /// assert!(PartFeatureSlice::body_rows(&doc, &evaluated).unwrap().is_empty());
    /// ```
    pub fn body_rows(
        doc: &PartDocument,
        evaluated: &EvaluatedPart,
    ) -> Result<Vec<BodyInfo>, DomainError> {
        let slots = evaluated.evaluation().ordered_body_slots();
        slots
            .enumerate()
            .map(|(index, ((feature, _), body))| body_row(doc, index, feature, body, evaluated))
            .collect()
    }
}

pub(super) fn handle_body_list(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    json: &str,
) -> Result<String, DomainError> {
    let has_keys = asks_for_keys(json)?;
    let evaluated = eval.evaluate(doc)?;
    let mut rows = PartFeatureSlice::body_rows(doc, &evaluated)?;
    if !has_keys {
        return encode_json(&BodyListResult { bodies: Some(rows) });
    }
    let slots = evaluated.evaluation().ordered_body_slots();
    for (row, (_, body)) in rows.iter_mut().zip(slots) {
        add_entity_keys(row, body, &evaluated)
            .map_err(|cause| wire_err(METHOD_BODY_LIST, cause))?;
    }
    encode_json(&BodyListResult { bodies: Some(rows) })
}

/// The request can be empty, because the first form of the method had no arguments.
fn asks_for_keys(json: &str) -> Result<bool, DomainError> {
    let json = if json.trim().is_empty() { "null" } else { json };
    let args: Option<BodyListArgs> = decode_json(METHOD_BODY_LIST, json)?;
    match args.unwrap_or_default().keys.as_str() {
        "" | "all" => Ok(true),
        "none" => Ok(false),
        other => Err(wire_err(format!("keys {other:?}"), "\"all\" or \"none\"")),
    }
}

fn body_row(
    doc: &PartDocument,
    index: usize,
    producer: FeatureId,
    body: &NamedSolid,
    evaluated: &EvaluatedPart,
) -> Result<BodyInfo, DomainError> {
    let (raw_key, topo) = body_key_and_topo(body, evaluated, METHOD_BODY_LIST)?;
    let key = hex_key(raw_key);
    let default_name = default_name(evaluated, &key, index as i64, topo.solid);
    let mut features = doc.features().features().iter();
    let feature = features.find(|feature| feature.id() == producer);
    Ok(BodyInfo {
        kind: body_kind(body, &topo).into(),
        feature_id: producer.0,
        feature_name: feature.map_or_else(String::new, |f| f.name().to_owned()),
        ..build_body_info_entry(doc, index as i64, default_name, key, &topo)
    })
}

fn add_entity_keys(
    row: &mut BodyInfo,
    body: &NamedSolid,
    evaluated: &EvaluatedPart,
) -> Result<(), String> {
    let (scope, guid) = (evaluated.scope(), evaluated.document_guid());
    row.face_keys = some_keys(&body.face_keys_in_body_order(scope, guid)?);
    row.edge_keys = some_keys(&body.edge_keys_in_body_order(scope, guid)?);
    Ok(())
}

/// The `kind` word of the contract; a composite body has faces that are not in a solid.
fn body_kind(body: &NamedSolid, topo: &TopologySummary) -> &'static str {
    match topo {
        topo if topo.solid => "solid",
        topo if topo.faces == 0 => "wire",
        _ if body.is_surface() => "surface",
        _ => "composite",
    }
}

fn some_keys(keys: &[Vec<u8>]) -> Option<Vec<String>> {
    (!keys.is_empty()).then(|| hex_keys(keys))
}
