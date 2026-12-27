// SPDX-License-Identifier: GPL-2.0-only
//! `documents.*Property`: the own properties of a document and the ones that show a parameter.

use super::{
    decode_wire_arguments,
    documents_metadata::{edit_meta, normalize_variant, open_doc},
    encode_wire_reply,
};
use crate::{session::OpenDocument, workspace_state::WorkspaceState};
use oblikovati_api::{Error, wire::*};
use oblikovati_foundation::DocumentProperties;

fn shown_properties(doc: &OpenDocument) -> Result<DocumentProperties, Error> {
    let own = &doc.metadata().properties;
    let shown = doc.parameters().map(|all| all.with_exposed_properties(own));
    let shown = shown.unwrap_or_else(|| Ok(own.clone()));
    shown.map_err(|cause| Error(cause.to_string()))
}

pub(super) fn list_properties(ws: &WorkspaceState, request: &[u8]) -> Result<Vec<u8>, Error> {
    let args: ListPropertiesArgs =
        decode_wire_arguments(METHOD_DOCUMENTS_LIST_PROPERTIES, request)?;
    let (_, doc) = open_doc(ws, args.document)?;
    let shown = shown_properties(doc)?;
    let all = shown.sets().iter().flat_map(|set| {
        let names = set.properties().iter().map(|property| &property.name);
        names.filter_map(|name| shown.info(&set.name, name))
    });
    let all: Vec<PropertyInfo> = all.collect();
    encode_wire_reply(&ListPropertiesResult {
        properties: (!all.is_empty()).then_some(all),
    })
}

pub(super) fn get_property(ws: &WorkspaceState, request: &[u8]) -> Result<Vec<u8>, Error> {
    let args: GetPropertyArgs = decode_wire_arguments(METHOD_DOCUMENTS_GET_PROPERTY, request)?;
    let (_, doc) = open_doc(ws, args.document)?;
    let property = shown_properties(doc)?.info(&args.set, &args.name);
    let property = property.ok_or_else(|| {
        Error(format!(
            "property {:?}/{:?}: expected an existing property in the document",
            args.set, args.name
        ))
    })?;
    encode_wire_reply(&PropertyResult { property })
}

pub(super) fn set_property(ws: &mut WorkspaceState, request: &[u8]) -> Result<Vec<u8>, Error> {
    let args: SetPropertyArgs = decode_wire_arguments(METHOD_DOCUMENTS_SET_PROPERTY, request)?;
    refuse_parameter_value(ws, &args)?;
    let reply = edit_meta(ws, args.document, "Set Property", |meta| {
        let value = normalize_variant(args.value.value);
        let properties = &mut meta.properties;
        let stored = properties.put(&args.set, &args.name, value);
        stored.map_err(|cause| Error(cause.to_string()))?;
        let property = properties.info(&args.set, &args.name);
        let property = property.ok_or_else(|| Error("stored property missing".into()))?;
        Ok(PropertyResult { property })
    })?;
    encode_wire_reply(&reply)
}

fn refuse_parameter_value(ws: &WorkspaceState, args: &SetPropertyArgs) -> Result<(), Error> {
    let (_, doc) = open_doc(ws, args.document)?;
    let shown = shown_properties(doc)?;
    let source = shown.get(&args.set, &args.name);
    let source = source.map_or("", |property| &property.from_parameter);
    if source.is_empty() {
        return Ok(());
    }
    Err(Error(format!(
        "property {:?}/{:?} is owned by parameter {source:?}",
        args.set, args.name
    )))
}
