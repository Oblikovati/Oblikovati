// SPDX-License-Identifier: GPL-2.0-only
//! Lossless `attachments` and `resources` metadata codecs over `RawDocumentPackage`.

use base64::{Engine, engine::general_purpose::STANDARD};
use oblikovati_foundation::{
    AttachmentContents, DocumentAttachments, DocumentResource, FileAttachment, ResourceContents,
};
use oblikovati_storage::{PackageCodecError, RawDocumentPackage, decode_base64};
use serde::{Deserialize, Serialize};
use serde_yaml_ng::Mapping;
use std::collections::BTreeMap;

#[derive(Default, Deserialize, Serialize)]
#[serde(default, deny_unknown_fields, rename_all = "camelCase")]
struct StoredAttachment {
    name: String,
    kind: String,
    full_file_name: String,
    resource_id: String,
    payload: String,
    last_known_file_time: String,
    browser_visible: bool,
}

#[derive(Default, Deserialize, Serialize)]
#[serde(default)]
struct StoredResource {
    #[serde(rename = "type")]
    kind: String,
    encoding: String,
    origin: String,
    value: String,
}

pub(super) fn restore_attachments(
    pkg: &RawDocumentPackage,
) -> Result<DocumentAttachments, PackageCodecError> {
    let records: Vec<StoredAttachment> = super::decode_opt_vec(pkg.root().get("attachments"))?;
    let mut attachments = DocumentAttachments::default();
    for r in records {
        let contents = decode_attachment_contents(&r)?;
        attachments
            .restore(&r.name, &r.full_file_name, contents, r.browser_visible)
            .map_err(super::codec_err)?;
    }
    Ok(attachments)
}

fn decode_attachment_contents(
    r: &StoredAttachment,
) -> Result<AttachmentContents, PackageCodecError> {
    match r.kind.as_str() {
        "generic" => Ok(AttachmentContents::Generic),
        "embedded" => Ok(AttachmentContents::Embedded {
            resource_id: r.resource_id.parse().map_err(super::codec_err)?,
            bytes: decode_base64(&r.name, &r.payload)?,
        }),
        "linked" => Ok(AttachmentContents::Linked { last_known: None }),
        other => Err(PackageCodecError::new(format!(
            "invalid attachment kind {other:?}"
        ))),
    }
}

pub(super) fn write_attachments(
    root: &mut Mapping,
    attachments: &DocumentAttachments,
) -> Result<(), PackageCodecError> {
    if attachments.entries().is_empty() {
        return Ok(());
    }
    let records: Vec<StoredAttachment> = attachments
        .entries()
        .iter()
        .map(encode_attachment)
        .collect();
    root.insert(
        "attachments".into(),
        serde_yaml_ng::to_value(records).map_err(super::codec_err)?,
    );
    Ok(())
}

fn encode_attachment(a: &FileAttachment) -> StoredAttachment {
    let mut rec = StoredAttachment {
        name: a.name().into(),
        full_file_name: a.full_file_name().into(),
        browser_visible: a.browser_visible(),
        ..Default::default()
    };
    match a.contents() {
        AttachmentContents::Generic => rec.kind = "generic".into(),
        AttachmentContents::Linked { .. } => rec.kind = "linked".into(),
        AttachmentContents::Embedded { resource_id, bytes } => {
            rec.kind = "embedded".into();
            rec.resource_id = resource_id.to_string();
            rec.payload = STANDARD.encode(bytes);
        }
    }
    rec
}

pub(super) fn restore_resources(
    pkg: &RawDocumentPackage,
) -> Result<BTreeMap<String, DocumentResource>, PackageCodecError> {
    let Some(section) = pkg.root().get("resources").filter(|v| !v.is_null()) else {
        return Ok(BTreeMap::new());
    };
    let raw: BTreeMap<String, StoredResource> =
        serde_yaml_ng::from_value(section.clone()).map_err(super::codec_err)?;
    raw.into_iter()
        .map(|(k, v)| decode_resource(&k, v).map(|r| (k, r)))
        .collect()
}

fn decode_resource(name: &str, rec: StoredResource) -> Result<DocumentResource, PackageCodecError> {
    let contents = match rec.encoding.as_str() {
        "utf8" => ResourceContents::Utf8(rec.value),
        "base64" => ResourceContents::Binary(decode_base64(name, &rec.value)?),
        "embedded" => ResourceContents::Embedded,
        other => {
            return Err(PackageCodecError::new(format!(
                "invalid resource encoding {other:?}"
            )));
        }
    };
    Ok(DocumentResource {
        kind: rec.kind,
        origin: rec.origin,
        contents,
    })
}

pub(super) fn write_resources(
    root: &mut Mapping,
    resources: &BTreeMap<String, DocumentResource>,
) -> Result<(), PackageCodecError> {
    if resources.is_empty() {
        return Ok(());
    }
    let stored: BTreeMap<String, StoredResource> = resources
        .iter()
        .map(|(k, v)| (k.clone(), encode_resource(v)))
        .collect();
    root.insert(
        "resources".into(),
        serde_yaml_ng::to_value(stored).map_err(super::codec_err)?,
    );
    Ok(())
}

fn encode_resource(res: &DocumentResource) -> StoredResource {
    let (encoding, value) = match &res.contents {
        ResourceContents::Utf8(text) => ("utf8", text.clone()),
        ResourceContents::Binary(bytes) => ("base64", STANDARD.encode(bytes)),
        ResourceContents::Embedded => ("embedded", String::new()),
    };
    StoredResource {
        kind: res.kind.clone(),
        encoding: encoding.into(),
        origin: res.origin.clone(),
        value,
    }
}
