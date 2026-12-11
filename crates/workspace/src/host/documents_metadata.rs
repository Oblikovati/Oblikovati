// SPDX-License-Identifier: GPL-2.0-only
//! Document properties, interests, attachments, and attributes wire handlers for [`crate::WorkspaceHost`].

use super::{decode_wire_arguments, documents::resolve_doc_id, encode_wire_reply, ok_reply};
use crate::{session::OpenDocument, workspace_state::WorkspaceState};
use oblikovati_api::{
    Error,
    types::{Variant, VariantValue},
    wire::*,
};
use oblikovati_foundation::{
    AttachmentContents, AttributeTarget, DocumentAttributes, DocumentId, DomainError,
    ExternalAttachmentFiles, FileAttachment, GuidSource, ObjectAttribute, ReferenceEnvelope,
    ReferenceScheme, ResolvedAttachmentSource,
};
use std::{
    io,
    path::Path,
    time::{SystemTime, UNIX_EPOCH},
};

pub(super) const METHODS: &[&str] = &[
    METHOD_DOCUMENTS_GET_PROPERTY,
    METHOD_DOCUMENTS_LIST_PROPERTIES,
    METHOD_DOCUMENTS_SET_PROPERTY,
    METHOD_DOCUMENTS_ADD_INTEREST,
    METHOD_DOCUMENTS_HAS_INTEREST,
    METHOD_DOCUMENTS_LIST_INTERESTS,
    METHOD_DOCUMENTS_REMOVE_INTEREST,
    METHOD_DOCUMENTS_ADD_ATTACHMENT,
    METHOD_DOCUMENTS_LIST_ATTACHMENTS,
    METHOD_DOCUMENTS_REMOVE_ATTACHMENT,
    METHOD_ATTRIBUTES_SET,
    METHOD_ATTRIBUTES_GET,
    METHOD_ATTRIBUTES_DELETE,
    METHOD_ATTRIBUTES_LIST,
    METHOD_ATTRIBUTES_LIST_SETS,
    METHOD_ATTRIBUTES_FIND,
];

pub(super) fn try_dispatch(
    ws: &mut WorkspaceState,
    guids: &mut dyn GuidSource,
    method: &str,
    request: &[u8],
) -> Option<Result<Vec<u8>, Error>> {
    Some(match method {
        METHOD_DOCUMENTS_GET_PROPERTY => get_property(ws, request),
        METHOD_DOCUMENTS_LIST_PROPERTIES => list_properties(ws, request),
        METHOD_DOCUMENTS_SET_PROPERTY => set_property(ws, request),
        METHOD_DOCUMENTS_ADD_INTEREST => add_interest(ws, request),
        METHOD_DOCUMENTS_HAS_INTEREST => has_interest(ws, request),
        METHOD_DOCUMENTS_LIST_INTERESTS => list_interests(ws, request),
        METHOD_DOCUMENTS_REMOVE_INTEREST => remove_interest(ws, request),
        METHOD_DOCUMENTS_ADD_ATTACHMENT => add_attachment(ws, guids, request),
        METHOD_DOCUMENTS_LIST_ATTACHMENTS => list_attachments(ws, request),
        METHOD_DOCUMENTS_REMOVE_ATTACHMENT => remove_attachment(ws, request),
        METHOD_ATTRIBUTES_SET => set_attribute(ws, request),
        METHOD_ATTRIBUTES_GET => get_attribute(ws, request),
        METHOD_ATTRIBUTES_DELETE => delete_attribute(ws, request),
        METHOD_ATTRIBUTES_LIST => list_attributes(ws, request),
        METHOD_ATTRIBUTES_LIST_SETS => list_attribute_sets(ws, request),
        METHOD_ATTRIBUTES_FIND => find_attributes(ws, request),
        _ => return None,
    })
}

fn open_doc(ws: &WorkspaceState, raw_id: u64) -> Result<(DocumentId, &OpenDocument), Error> {
    let id = resolve_doc_id(ws, raw_id)?;
    let doc = ws
        .document(id)
        .ok_or_else(|| Error(format!("document {}: not open", id.raw())))?;
    Ok((id, doc))
}

fn edit_meta<R>(
    ws: &mut WorkspaceState,
    raw_id: u64,
    label: &str,
    f: impl FnOnce(&mut oblikovati_foundation::DocumentMetadata) -> Result<R, Error>,
) -> Result<R, Error> {
    let id = resolve_doc_id(ws, raw_id)?;
    let doc = ws
        .document_mut(id)
        .ok_or_else(|| Error(format!("document {}: not open", id.raw())))?;
    let kind = doc.kind();
    let mut err_out: Option<Error> = None;
    let res = doc.edit_metadata(label, |meta| match f(meta) {
        Ok(v) => Ok(v),
        Err(e) => {
            err_out = Some(e);
            Err(DomainError::EmptyKey { kind: "metadata" })
        }
    });
    if let Some(e) = err_out {
        return Err(e);
    }
    let (reply, generation) = res.map_err(|e| Error(e.to_string()))?;
    ws.after_document_mutated(id, kind, generation)
        .map_err(|e| Error(e.to_string()))?;
    Ok(reply)
}

fn list_properties(ws: &WorkspaceState, request: &[u8]) -> Result<Vec<u8>, Error> {
    let args: ListPropertiesArgs =
        decode_wire_arguments(METHOD_DOCUMENTS_LIST_PROPERTIES, request)?;
    let (_, doc) = open_doc(ws, args.document)?;
    let props = &doc.metadata().properties;
    let entries: Vec<PropertyInfo> = props
        .sets()
        .iter()
        .flat_map(|s| {
            s.properties()
                .iter()
                .filter_map(|p| props.info(&s.name, &p.name))
        })
        .collect();
    encode_wire_reply(&ListPropertiesResult {
        properties: (!entries.is_empty()).then_some(entries),
    })
}

fn get_property(ws: &WorkspaceState, request: &[u8]) -> Result<Vec<u8>, Error> {
    let args: GetPropertyArgs = decode_wire_arguments(METHOD_DOCUMENTS_GET_PROPERTY, request)?;
    let (_, doc) = open_doc(ws, args.document)?;
    let property = doc
        .metadata()
        .properties
        .info(&args.set, &args.name)
        .ok_or_else(|| {
            Error(format!(
                "property {:?}/{:?}: expected an existing property in the document",
                args.set, args.name
            ))
        })?;
    encode_wire_reply(&PropertyResult { property })
}

fn set_property(ws: &mut WorkspaceState, request: &[u8]) -> Result<Vec<u8>, Error> {
    let args: SetPropertyArgs = decode_wire_arguments(METHOD_DOCUMENTS_SET_PROPERTY, request)?;
    let reply = edit_meta(ws, args.document, "Set Property", |meta| {
        if let Some(existing) = meta.properties.get(&args.set, &args.name)
            && !existing.from_parameter.is_empty()
        {
            return Err(Error(format!(
                "property {:?}/{:?} is owned by parameter {:?}",
                args.set, args.name, existing.from_parameter
            )));
        }
        let val = normalize_variant(args.value.value);
        meta.properties
            .put(&args.set, &args.name, val)
            .map_err(|e| Error(e.to_string()))?;
        let property = meta
            .properties
            .info(&args.set, &args.name)
            .ok_or_else(|| Error("stored property missing".into()))?;
        Ok(PropertyResult { property })
    })?;
    encode_wire_reply(&reply)
}

fn list_interests(ws: &WorkspaceState, request: &[u8]) -> Result<Vec<u8>, Error> {
    let args: ListDocumentInterestsArgs =
        decode_wire_arguments(METHOD_DOCUMENTS_LIST_INTERESTS, request)?;
    let (_, doc) = open_doc(ws, args.document)?;
    encode_wire_reply(&ListDocumentInterestsResult {
        interests: Some(doc.metadata().interests.records().to_vec()),
    })
}

fn has_interest(ws: &WorkspaceState, request: &[u8]) -> Result<Vec<u8>, Error> {
    let args: HasDocumentInterestArgs =
        decode_wire_arguments(METHOD_DOCUMENTS_HAS_INTEREST, request)?;
    let (_, doc) = open_doc(ws, args.document)?;
    encode_wire_reply(&HasDocumentInterestResult {
        has_interest: doc.metadata().interests.has_interest(&args.client),
    })
}

fn add_interest(ws: &mut WorkspaceState, request: &[u8]) -> Result<Vec<u8>, Error> {
    let args: AddDocumentInterestArgs =
        decode_wire_arguments(METHOD_DOCUMENTS_ADD_INTEREST, request)?;
    edit_meta(ws, args.document, "Register Interest", |meta| {
        meta.interests
            .put(args.interest)
            .map_err(|e| Error(e.to_string()))
    })?;
    ok_reply()
}

fn remove_interest(ws: &mut WorkspaceState, request: &[u8]) -> Result<Vec<u8>, Error> {
    let args: RemoveDocumentInterestArgs =
        decode_wire_arguments(METHOD_DOCUMENTS_REMOVE_INTEREST, request)?;
    edit_meta(ws, args.document, "Remove Interest", |meta| {
        if !meta.interests.remove(&args.client_id, &args.name) {
            return Err(Error(format!(
                "document {} interest ({:?}, {:?}): expected an existing pair",
                args.document, args.client_id, args.name
            )));
        }
        Ok(())
    })?;
    ok_reply()
}

struct FsAttachmentProbe;

impl ExternalAttachmentFiles for FsAttachmentProbe {
    fn inspect_source(&mut self, path: &str) -> io::Result<Option<ResolvedAttachmentSource>> {
        let p = Path::new(path);
        if !p.is_file() {
            return Ok(None);
        }
        let modified = p.metadata()?.modified().unwrap_or(UNIX_EPOCH);
        let resolved = p.canonicalize().unwrap_or_else(|_| p.to_path_buf());
        Ok(Some(ResolvedAttachmentSource {
            resolved_file_name: resolved.to_string_lossy().into_owned(),
            modified,
        }))
    }

    fn read(&mut self, path: &str) -> io::Result<Vec<u8>> {
        std::fs::read(path)
    }
}

fn attachment_info(
    att: &FileAttachment,
    probe: &mut FsAttachmentProbe,
) -> Result<AttachmentInfo, Error> {
    let state = att.probe(Some(probe)).map_err(|e| Error(e.to_string()))?;
    let (resource, stamp) = match att.contents() {
        AttachmentContents::Generic => (String::new(), None),
        AttachmentContents::Linked { last_known } => (String::new(), *last_known),
        AttachmentContents::Embedded { resource_id, .. } => (resource_id.to_string(), None),
    };
    Ok(AttachmentInfo {
        name: att.name().into(),
        kind: att.kind(),
        full_file_name: att.full_file_name().into(),
        resolved_file_name: state.resolved_file_name.unwrap_or_default(),
        resource,
        status: state.status,
        last_known_file_time: format_unix_time(stamp),
        browser_visible: att.browser_visible(),
    })
}

fn format_unix_time(time: Option<SystemTime>) -> String {
    let Some(ts) = time else {
        return String::new();
    };
    match ts.duration_since(UNIX_EPOCH) {
        Ok(d) => format!("{}s", d.as_secs()),
        Err(_) => String::new(),
    }
}

fn add_attachment(
    ws: &mut WorkspaceState,
    guids: &mut dyn GuidSource,
    request: &[u8],
) -> Result<Vec<u8>, Error> {
    let args: AddAttachmentArgs = decode_wire_arguments(METHOD_DOCUMENTS_ADD_ATTACHMENT, request)?;
    let info = edit_meta(ws, args.document, "Add Attachment", |meta| {
        let mut probe = FsAttachmentProbe;
        meta.attachments
            .attach(
                &args.name,
                args.kind,
                &args.full_file_name,
                Some(&mut probe),
                guids,
            )
            .map_err(|e| Error(e.to_string()))?;
        let att = meta
            .attachments
            .get(&args.name)
            .ok_or_else(|| Error("captured attachment missing".into()))?;
        attachment_info(att, &mut probe)
    })?;
    encode_wire_reply(&info)
}

fn list_attachments(ws: &WorkspaceState, request: &[u8]) -> Result<Vec<u8>, Error> {
    let args: ListAttachmentsArgs =
        decode_wire_arguments(METHOD_DOCUMENTS_LIST_ATTACHMENTS, request)?;
    let (_, doc) = open_doc(ws, args.document)?;
    let mut probe = FsAttachmentProbe;
    let mut out = Vec::new();
    for att in doc.metadata().attachments.entries() {
        out.push(attachment_info(att, &mut probe)?);
    }
    encode_wire_reply(&ListAttachmentsResult {
        attachments: Some(out),
    })
}

fn remove_attachment(ws: &mut WorkspaceState, request: &[u8]) -> Result<Vec<u8>, Error> {
    let args: RemoveAttachmentArgs =
        decode_wire_arguments(METHOD_DOCUMENTS_REMOVE_ATTACHMENT, request)?;
    edit_meta(ws, args.document, "Remove Attachment", |meta| {
        if !meta.attachments.remove(&args.name) {
            return Err(Error(format!(
                "document {} attachment {:?}: expected an existing attachment",
                args.document, args.name
            )));
        }
        Ok(())
    })?;
    ok_reply()
}

fn target_key(target: &str) -> Result<AttributeTarget, Error> {
    let env = ReferenceEnvelope {
        scheme: ReferenceScheme::Current,
        context: 0,
        kind: if target.is_empty() { 20 } else { 21 },
        payload: target.as_bytes(),
    };
    let bytes = env.encode_current().map_err(|e| Error(e.to_string()))?;
    AttributeTarget::from_encoded(&bytes).map_err(|e| Error(e.to_string()))
}

fn target_name(target: &AttributeTarget) -> Result<String, Error> {
    let env = ReferenceEnvelope::decode(target.encoded()).map_err(|e| Error(e.to_string()))?;
    if env.kind != 21 {
        return Ok(String::new());
    }
    String::from_utf8(env.payload.to_vec())
        .map_err(|e| Error(format!("attribute target UTF-8 error: {e}")))
}

fn attr_info(set: &str, target: &str, attr: &ObjectAttribute) -> AttributeInfo {
    AttributeInfo {
        set: set.into(),
        target: target.into(),
        name: attr.name.clone(),
        value: Variant {
            value: attr.value.clone(),
            unit: String::new(),
        },
    }
}

fn read_attr(
    attrs: &DocumentAttributes,
    set: &str,
    name: &str,
    target: &str,
) -> Result<AttributeResult, Error> {
    let key = target_key(target)?;
    let found = attrs.get(&key, set, name);
    Ok(AttributeResult {
        found: found.is_some(),
        attribute: found
            .map(|a| attr_info(set, target, a))
            .unwrap_or(AttributeInfo {
                set: set.into(),
                name: name.into(),
                target: target.into(),
                value: Variant {
                    value: VariantValue::String(String::new()),
                    unit: String::new(),
                },
            }),
    })
}

fn set_attribute(ws: &mut WorkspaceState, request: &[u8]) -> Result<Vec<u8>, Error> {
    let args: SetAttributeArgs = decode_wire_arguments(METHOD_ATTRIBUTES_SET, request)?;
    let reply = edit_meta(ws, args.document, "Set Attribute", |meta| {
        let key = target_key(&args.target)?;
        let val = normalize_variant(args.value.value);
        meta.attributes
            .put(&key, &args.set, &args.name, val)
            .map_err(|e| Error(e.to_string()))?;
        read_attr(&meta.attributes, &args.set, &args.name, &args.target)
    })?;
    encode_wire_reply(&reply)
}

fn get_attribute(ws: &WorkspaceState, request: &[u8]) -> Result<Vec<u8>, Error> {
    let args: GetAttributeArgs = decode_wire_arguments(METHOD_ATTRIBUTES_GET, request)?;
    let (_, doc) = open_doc(ws, args.document)?;
    let reply = read_attr(
        &doc.metadata().attributes,
        &args.set,
        &args.name,
        &args.target,
    )?;
    encode_wire_reply(&reply)
}

fn delete_attribute(ws: &mut WorkspaceState, request: &[u8]) -> Result<Vec<u8>, Error> {
    let args: DeleteAttributeArgs = decode_wire_arguments(METHOD_ATTRIBUTES_DELETE, request)?;
    let removed = edit_meta(ws, args.document, "Delete Attribute", |meta| {
        let key = target_key(&args.target)?;
        if !args.name.is_empty() {
            return Ok(i64::from(
                meta.attributes.remove(&key, &args.set, &args.name),
            ));
        }
        let count = meta
            .attributes
            .set(&key, &args.set)
            .map_or(0, |s| s.attributes().len());
        meta.attributes.remove_set(&key, &args.set);
        Ok(count as i64)
    })?;
    encode_wire_reply(&DeleteAttributeResult { removed })
}

fn list_attributes(ws: &WorkspaceState, request: &[u8]) -> Result<Vec<u8>, Error> {
    let args: ListAttributesArgs = decode_wire_arguments(METHOD_ATTRIBUTES_LIST, request)?;
    let (_, doc) = open_doc(ws, args.document)?;
    let selected = target_key(&args.target)?;
    let mut entries = Vec::new();
    for anchor in doc.metadata().attributes.anchors() {
        if !args.all_targets && anchor.target != selected {
            continue;
        }
        let target = if args.all_targets {
            target_name(&anchor.target)?
        } else {
            args.target.clone()
        };
        for set in anchor.sets() {
            if !args.set.is_empty() && set.name != args.set {
                continue;
            }
            entries.extend(
                set.attributes()
                    .iter()
                    .map(|a| attr_info(&set.name, &target, a)),
            );
        }
    }
    encode_wire_reply(&ListAttributesResult {
        attributes: (!entries.is_empty()).then_some(entries),
    })
}

fn list_attribute_sets(ws: &WorkspaceState, request: &[u8]) -> Result<Vec<u8>, Error> {
    let args: ListAttributeSetsArgs = decode_wire_arguments(METHOD_ATTRIBUTES_LIST_SETS, request)?;
    let (_, doc) = open_doc(ws, args.document)?;
    let doc_key = target_key("")?;
    let mut names: Vec<String> = doc
        .metadata()
        .attributes
        .anchors()
        .iter()
        .filter(|a| a.target == doc_key)
        .flat_map(|a| a.sets().iter().map(|s| s.name.clone()))
        .collect();
    names.sort();
    encode_wire_reply(&ListAttributeSetsResult { sets: Some(names) })
}

fn find_attributes(ws: &WorkspaceState, request: &[u8]) -> Result<Vec<u8>, Error> {
    let args: FindByAttributeArgs = decode_wire_arguments(METHOD_ATTRIBUTES_FIND, request)?;
    if args.set.is_empty() {
        return Err(Error(
            "attribute set \"\": expected a nonempty set name".into(),
        ));
    }
    let mut matches = Vec::new();
    for (&id, doc) in ws.documents() {
        for hit in doc.metadata().attributes.find(&args.set, &args.name) {
            matches.push(AttributeMatch {
                document: id.raw(),
                attribute: attr_info(&hit.set.name, &target_name(hit.target)?, hit.attribute),
            });
        }
    }
    encode_wire_reply(&FindByAttributeResult {
        matches: (!matches.is_empty()).then_some(matches),
    })
}

fn normalize_variant(val: VariantValue) -> VariantValue {
    match val {
        VariantValue::Uninitialized => VariantValue::String(String::new()),
        other => other,
    }
}
