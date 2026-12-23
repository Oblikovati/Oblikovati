// SPDX-License-Identifier: GPL-2.0-only
//! `documents.import`: add the bodies of an exchange file to the part as an Imported Model feature.

use crate::features::{
    source_files::import::{self, MILLIMETRES_TO_CENTIMETRES},
    wire_ext::{decode_json, encode_json},
    wire_helpers::wire_err,
};
use crate::{
    document::PartDocument,
    eval::PartEvaluationService,
    feature::{
        FeatureId,
        imported_model::{ImportedFileKind, ImportedModelDefinition},
        part::PartFeatureDefinition,
    },
};
use oblikovati_api::wire::{
    BodyListResult, ImportRequest, ImportResponse, METHOD_BODY_LIST, METHOD_DOCUMENTS_IMPORT,
};
use oblikovati_foundation::DomainError;
use std::path::Path;

/// Add the file as one feature, and remove that feature again when the file gives no valid body.
pub(in crate::features) fn handle_import(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    json: &str,
) -> Result<String, DomainError> {
    let args: ImportRequest = decode_json(METHOD_DOCUMENTS_IMPORT, json)?;
    let before = body_count(doc, eval)?;
    let definition = imported_definition(&args)?;
    let name = format!("Import{}", doc.features().features().len() + 1);
    let id = doc.append_feature(
        &name,
        PartFeatureDefinition::ImportedModel(Box::new(definition)),
    )?;
    let reply = import_reply(doc, eval, id, before);
    if reply.is_err() {
        doc.delete_feature(id)?;
    }
    encode_json(&reply?)
}

fn imported_definition(args: &ImportRequest) -> Result<ImportedModelDefinition, DomainError> {
    let path = args.path.trim();
    let file_kind = imported_file_kind(&args.format)?;
    let source_name = Path::new(path).file_name().unwrap_or_default();
    let source_name = source_name.to_string_lossy().into_owned();
    import::definition(path, source_name, file_kind, MILLIMETRES_TO_CENTIMETRES)
}

fn imported_file_kind(format: &str) -> Result<ImportedFileKind, DomainError> {
    match format.trim().to_ascii_lowercase().as_str() {
        "stl" => Ok(ImportedFileKind::Stl),
        "step" | "stp" => Ok(ImportedFileKind::Step),
        _ => Err(import_err(format!(
            "format {format:?}: expected \"step\" or \"stl\""
        ))),
    }
}

fn import_reply(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    id: FeatureId,
    before: usize,
) -> Result<ImportResponse, DomainError> {
    let health = eval.evaluate(doc)?.feature_health_summary(id);
    if !health.is_empty() {
        return Err(import_err(health));
    }
    let bodies = listed_bodies(doc, eval)?;
    let added = bodies.get(before..).unwrap_or_default();
    let Some(first) = added.first() else {
        return Err(import_err(
            "the file contains no body: expected one or more",
        ));
    };
    Ok(ImportResponse {
        body_count: added.len() as i64,
        solid: *first,
        warnings: None,
    })
}

fn body_count(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
) -> Result<usize, DomainError> {
    listed_bodies(doc, eval).map(|bodies| bodies.len())
}

/// The solid flag of each body, in the order that `body.list` reports.
fn listed_bodies(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
) -> Result<Vec<bool>, DomainError> {
    let raw = crate::features::wire_ext::dispatch_extended(doc, eval, METHOD_BODY_LIST, "{}")?;
    let list: BodyListResult = decode_json(METHOD_BODY_LIST, &raw)?;
    let bodies = list.bodies.unwrap_or_default();
    Ok(bodies.iter().map(|body| body.solid).collect())
}

fn import_err(detail: impl std::fmt::Display) -> DomainError {
    wire_err(METHOD_DOCUMENTS_IMPORT, detail)
}
