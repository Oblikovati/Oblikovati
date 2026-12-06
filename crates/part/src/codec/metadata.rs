// SPDX-License-Identifier: GPL-2.0-only
//! Lossless `DocumentBase` metadata codecs (`properties`, `attributes`, `attachments`,
//! `interests`, `namedViews`, `resources`, `previewPicture`, `identity`) over `RawDocumentPackage`.

use base64::{Engine, engine::general_purpose::STANDARD};
use oblikovati_api::{
    json::Bytes,
    types::{DocumentInterestRecord, INTEREST_NONE, INTERESTED, ProjectionTypeEnum, VariantValue},
};
use oblikovati_foundation::{
    AttachmentContents, DocumentAttachments, DocumentBase, DocumentGuid, DocumentInterests,
    DocumentProperties, DocumentResource, NamedViewCamera, NamedViews, ResourceContents,
};
use oblikovati_storage::{PackageCodecError, RawDocumentPackage, decode_base64};
use serde::{Deserialize, Serialize};
use serde_yaml_ng::{Mapping, Value};
use std::collections::BTreeMap;

#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct PropertyRecipe {
    set: String,
    name: String,
    #[serde(rename = "type")]
    kind: String,
    value: String,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
struct StoredNamedView {
    name: String,
    eye: [f64; 3],
    target: [f64; 3],
    up: [f64; 3],
    fov: f64,
    projection: i32,
}

#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
struct StoredInterest {
    client_id: String,
    name: String,
    #[serde(default)]
    interest_type: String,
    #[serde(default)]
    data_version: i64,
    #[serde(default)]
    client_data: String,
}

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

#[derive(Default, Deserialize, Serialize)]
#[serde(default, rename_all = "camelCase")]
struct StoredIdentity {
    internal_name: String,
}

pub(super) struct RestoredBaseMetadata {
    pub(super) named_views: NamedViews,
    pub(super) preview_picture: Option<Vec<u8>>,
    pub(super) attributes_raw: Option<Value>,
}

pub(super) fn restore_into_base(
    pkg: &RawDocumentPackage,
    base: &mut DocumentBase,
) -> Result<RestoredBaseMetadata, PackageCodecError> {
    let manifest = pkg.manifest();
    let meta = base.metadata_mut();
    meta.display_name = manifest.display_name.clone();
    meta.sub_type = manifest.sub_type.clone();
    meta.properties = restore_properties(pkg)?;
    meta.interests = restore_interests(pkg)?;
    meta.attachments = restore_attachments(pkg)?;
    meta.resources = restore_resources(pkg)?;
    let guid = restore_guid(pkg)?;
    if let Some(g) = guid {
        base.set_guid(g);
    }
    base.mark_clean();
    Ok(RestoredBaseMetadata {
        named_views: restore_named_views(pkg)?,
        preview_picture: restore_preview_picture(pkg)?,
        attributes_raw: pkg.root().get("attributes").cloned(),
    })
}

pub(super) fn capture_from_base(
    pkg: &RawDocumentPackage,
    base: &DocumentBase,
    named_views: &NamedViews,
    preview_picture: Option<&[u8]>,
    attributes_raw: Option<&Value>,
) -> Result<RawDocumentPackage, PackageCodecError> {
    let mut root = pkg.root().clone();
    write_manifest_fields(&mut root, base);
    write_properties(&mut root, &base.metadata().properties)?;
    write_interests(&mut root, &base.metadata().interests)?;
    write_attachments(&mut root, &base.metadata().attachments)?;
    write_resources(&mut root, &base.metadata().resources)?;
    write_named_views(&mut root, named_views)?;
    write_preview_picture(&mut root, preview_picture);
    write_attributes(&mut root, attributes_raw);
    let mut manifest = pkg.manifest().clone();
    manifest.display_name = base.metadata().display_name.clone();
    manifest.sub_type = base.metadata().sub_type.clone();
    RawDocumentPackage::from_parts(manifest, root)
}

fn write_manifest_fields(root: &mut Mapping, base: &DocumentBase) {
    let meta = base.metadata();
    if !meta.display_name.is_empty() {
        root.insert("displayName".into(), meta.display_name.clone().into());
    }
    if !meta.sub_type.is_empty() {
        root.insert("subType".into(), meta.sub_type.clone().into());
    }
    if let Some(guid) = base.guid() {
        let mut id = root
            .get("identity")
            .and_then(Value::as_mapping)
            .cloned()
            .unwrap_or_default();
        id.insert("internalName".into(), guid.to_string().into());
        root.insert("identity".into(), Value::Mapping(id));
    }
}

fn restore_guid(pkg: &RawDocumentPackage) -> Result<Option<DocumentGuid>, PackageCodecError> {
    let Some(section) = pkg.root().get("identity") else {
        return Ok(None);
    };
    let stored: StoredIdentity = serde_yaml_ng::from_value(section.clone()).map_err(codec_err)?;
    if stored.internal_name.is_empty() {
        return Ok(None);
    }
    stored
        .internal_name
        .parse::<DocumentGuid>()
        .map(Some)
        .map_err(codec_err)
}

fn restore_properties(pkg: &RawDocumentPackage) -> Result<DocumentProperties, PackageCodecError> {
    let section = pkg
        .root()
        .get("model")
        .and_then(Value::as_mapping)
        .and_then(|m| m.get("properties"));
    let records: Vec<PropertyRecipe> = decode_opt_vec(section)?;
    let mut props = DocumentProperties::default();
    for rec in records {
        let val = decode_property_value(&rec)?;
        props.put(&rec.set, &rec.name, val).map_err(codec_err)?;
    }
    Ok(props)
}

fn write_properties(
    root: &mut Mapping,
    props: &DocumentProperties,
) -> Result<(), PackageCodecError> {
    let mut records = Vec::new();
    for set in props.sets() {
        for prop in set.properties() {
            let (kind, value) = encode_property_value(&prop.value)?;
            records.push(PropertyRecipe {
                set: set.name.clone(),
                name: prop.name.clone(),
                kind: kind.into(),
                value,
            });
        }
    }
    if records.is_empty() {
        return Ok(());
    }
    let mut model = root
        .get("model")
        .and_then(Value::as_mapping)
        .cloned()
        .unwrap_or_default();
    model.insert(
        "properties".into(),
        serde_yaml_ng::to_value(records).map_err(codec_err)?,
    );
    root.insert("model".into(), Value::Mapping(model));
    Ok(())
}

fn decode_property_value(rec: &PropertyRecipe) -> Result<VariantValue, PackageCodecError> {
    match rec.kind.as_str() {
        "boolean" => parse_bool(&rec.value).map(VariantValue::Boolean),
        "integer" => rec.value.parse().ok().map(VariantValue::Integer),
        "double" => rec
            .value
            .parse::<f64>()
            .ok()
            .filter(|v| v.is_finite())
            .map(VariantValue::Double),
        "string" => Some(VariantValue::String(rec.value.clone())),
        "bytes" => {
            let bytes = decode_base64(&rec.name, &rec.value)?;
            Some(VariantValue::Bytes(Bytes((!bytes.is_empty()).then_some(bytes))))
        }
        _ => None,
    }
    .ok_or_else(|| PackageCodecError::new(format!("invalid property {}/{}", rec.set, rec.name)))
}

fn encode_property_value(val: &VariantValue) -> Result<(&'static str, String), PackageCodecError> {
    match val {
        VariantValue::Boolean(b) => Ok(("boolean", b.to_string())),
        VariantValue::Integer(i) => Ok(("integer", i.to_string())),
        VariantValue::Double(d) if d.is_finite() => Ok(("double", d.to_string())),
        VariantValue::String(s) => Ok(("string", s.clone())),
        VariantValue::Bytes(b) => Ok(("bytes", STANDARD.encode(b.0.as_deref().unwrap_or_default()))),
        other => Err(PackageCodecError::new(format!("unsupported property {other:?}"))),
    }
}

fn parse_bool(text: &str) -> Option<bool> {
    match text {
        "1" | "t" | "T" | "TRUE" | "true" | "True" => Some(true),
        "0" | "f" | "F" | "FALSE" | "false" | "False" => Some(false),
        _ => None,
    }
}

fn restore_named_views(pkg: &RawDocumentPackage) -> Result<NamedViews, PackageCodecError> {
    let stored: Vec<StoredNamedView> = decode_opt_vec(pkg.root().get("namedViews"))?;
    let mut views = NamedViews::default();
    for v in stored {
        let cam = NamedViewCamera {
            eye: v.eye,
            target: v.target,
            up: v.up,
            fov: v.fov,
            projection: ProjectionTypeEnum(v.projection),
        };
        views.capture(&v.name, cam).map_err(PackageCodecError)?;
    }
    Ok(views)
}

fn write_named_views(root: &mut Mapping, views: &NamedViews) -> Result<(), PackageCodecError> {
    let stored: Vec<StoredNamedView> = views
        .entries()
        .map(|(name, cam)| StoredNamedView {
            name: name.into(),
            eye: cam.eye,
            target: cam.target,
            up: cam.up,
            fov: cam.fov,
            projection: cam.projection.0,
        })
        .collect();
    if !stored.is_empty() {
        root.insert(
            "namedViews".into(),
            serde_yaml_ng::to_value(stored).map_err(codec_err)?,
        );
    }
    Ok(())
}

fn restore_interests(pkg: &RawDocumentPackage) -> Result<DocumentInterests, PackageCodecError> {
    let stored: Vec<StoredInterest> = decode_opt_vec(pkg.root().get("interests"))?;
    let mut interests = DocumentInterests::default();
    for s in stored {
        let strength = match s.interest_type.as_str() {
            "" | "interested" => INTERESTED,
            "notInterested" => INTEREST_NONE,
            other => return Err(PackageCodecError::new(format!("invalid interest {other:?}"))),
        };
        let record = DocumentInterestRecord {
            client_id: s.client_id,
            name: s.name,
            interest_type: strength,
            data_version: s.data_version,
            client_data: s.client_data,
        };
        interests.put(record).map_err(codec_err)?;
    }
    Ok(interests)
}

fn write_interests(root: &mut Mapping, interests: &DocumentInterests) -> Result<(), PackageCodecError> {
    if interests.records().is_empty() {
        return Ok(());
    }
    let records: Vec<StoredInterest> = interests
        .records()
        .iter()
        .map(|r| StoredInterest {
            client_id: r.client_id.clone(),
            name: r.name.clone(),
            interest_type: if r.interest_type == INTERESTED { "interested" } else { "notInterested" }.into(),
            data_version: r.data_version,
            client_data: r.client_data.clone(),
        })
        .collect();
    root.insert(
        "interests".into(),
        serde_yaml_ng::to_value(records).map_err(codec_err)?,
    );
    Ok(())
}

fn restore_attachments(pkg: &RawDocumentPackage) -> Result<DocumentAttachments, PackageCodecError> {
    let records: Vec<StoredAttachment> = decode_opt_vec(pkg.root().get("attachments"))?;
    let mut attachments = DocumentAttachments::default();
    for r in records {
        let contents = decode_attachment_contents(&r)?;
        attachments
            .restore(&r.name, &r.full_file_name, contents, r.browser_visible)
            .map_err(codec_err)?;
    }
    Ok(attachments)
}

fn decode_attachment_contents(r: &StoredAttachment) -> Result<AttachmentContents, PackageCodecError> {
    match r.kind.as_str() {
        "generic" => Ok(AttachmentContents::Generic),
        "embedded" => Ok(AttachmentContents::Embedded {
            resource_id: r.resource_id.parse().map_err(codec_err)?,
            bytes: decode_base64(&r.name, &r.payload)?,
        }),
        "linked" => Ok(AttachmentContents::Linked { last_known: None }),
        other => Err(PackageCodecError::new(format!("invalid attachment kind {other:?}"))),
    }
}

fn write_attachments(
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
        serde_yaml_ng::to_value(records).map_err(codec_err)?,
    );
    Ok(())
}

fn encode_attachment(a: &oblikovati_foundation::FileAttachment) -> StoredAttachment {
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

fn restore_resources(
    pkg: &RawDocumentPackage,
) -> Result<BTreeMap<String, DocumentResource>, PackageCodecError> {
    let Some(section) = pkg.root().get("resources").filter(|v| !v.is_null()) else {
        return Ok(BTreeMap::new());
    };
    let raw: BTreeMap<String, StoredResource> =
        serde_yaml_ng::from_value(section.clone()).map_err(codec_err)?;
    raw.into_iter()
        .map(|(k, v)| decode_resource(&k, v).map(|r| (k, r)))
        .collect()
}

fn decode_resource(name: &str, rec: StoredResource) -> Result<DocumentResource, PackageCodecError> {
    let contents = match rec.encoding.as_str() {
        "utf8" => ResourceContents::Utf8(rec.value),
        "base64" => ResourceContents::Binary(decode_base64(name, &rec.value)?),
        "embedded" => ResourceContents::Embedded,
        other => return Err(PackageCodecError::new(format!("invalid resource encoding {other:?}"))),
    };
    Ok(DocumentResource {
        kind: rec.kind,
        origin: rec.origin,
        contents,
    })
}

fn write_resources(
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
        serde_yaml_ng::to_value(stored).map_err(codec_err)?,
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

fn restore_preview_picture(pkg: &RawDocumentPackage) -> Result<Option<Vec<u8>>, PackageCodecError> {
    let Some(val) = pkg.root().get("previewPicture").filter(|v| !v.is_null()) else {
        return Ok(None);
    };
    if let Some(text) = val.as_str() {
        return decode_base64("previewPicture", text).map(Some);
    }
    serde_yaml_ng::from_value::<Vec<u8>>(val.clone())
        .map(Some)
        .map_err(codec_err)
}

fn write_preview_picture(root: &mut Mapping, preview: Option<&[u8]>) {
    if let Some(bytes) = preview {
        root.insert("previewPicture".into(), STANDARD.encode(bytes).into());
    }
}

fn write_attributes(root: &mut Mapping, attributes_raw: Option<&Value>) {
    if let Some(raw) = attributes_raw {
        root.insert("attributes".into(), raw.clone());
    }
}

fn decode_opt_vec<T: for<'de> Deserialize<'de>>(
    section: Option<&Value>,
) -> Result<Vec<T>, PackageCodecError> {
    match section {
        None | Some(Value::Null) => Ok(Vec::new()),
        Some(v) => serde_yaml_ng::from_value(v.clone()).map_err(codec_err),
    }
}

fn codec_err(err: impl std::fmt::Display) -> PackageCodecError {
    PackageCodecError::new(err.to_string())
}
