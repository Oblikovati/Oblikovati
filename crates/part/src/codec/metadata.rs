// SPDX-License-Identifier: GPL-2.0-only
//! Lossless `DocumentBase` metadata codecs (`properties`, `attributes`, `attachments`,
//! `interests`, `namedViews`, `resources`, `previewPicture`, `identity`) over `RawDocumentPackage`.

#[path = "metadata_attachments.rs"]
mod attachments;

use crate::PartCodec;
use attachments::{restore_attachments, restore_resources, write_attachments, write_resources};
use base64::{Engine, engine::general_purpose::STANDARD};
use oblikovati_api::{
    json::Bytes,
    types::{DocumentInterestRecord, INTEREST_NONE, INTERESTED, ProjectionTypeEnum, VariantValue},
};
use oblikovati_foundation::{
    DocumentBase, DocumentGuid, DocumentInterests, DocumentProperties, NamedViewCamera, NamedViews,
};
use oblikovati_storage::{PackageCodecError, RawDocumentPackage, decode_base64};
use serde::{Deserialize, Serialize};
use serde_yaml_ng::{Mapping, Value};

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
#[serde(default, rename_all = "camelCase")]
struct StoredIdentity {
    internal_name: String,
}

pub(super) struct RestoredBaseMetadata {
    pub(super) named_views: NamedViews,
    pub(super) preview_picture: Option<Vec<u8>>,
    pub(super) preview_picture_raw: Option<Value>,
    pub(super) attributes_raw: Option<Value>,
}

pub(super) fn restore_into_base(
    pkg: &RawDocumentPackage,
    base: &mut DocumentBase,
) -> Result<RestoredBaseMetadata, PackageCodecError> {
    populate_base_metadata(pkg, base)?;
    if let Some(g) = restore_guid(pkg)? {
        base.set_guid(g);
    }
    base.mark_clean();
    let (preview_picture, preview_picture_raw) = restore_preview_picture(pkg)?;
    Ok(RestoredBaseMetadata {
        named_views: restore_named_views(pkg)?,
        preview_picture,
        preview_picture_raw,
        attributes_raw: pkg.root().get("attributes").cloned(),
    })
}

fn populate_base_metadata(
    pkg: &RawDocumentPackage,
    base: &mut DocumentBase,
) -> Result<(), PackageCodecError> {
    let meta = base.metadata_mut();
    meta.display_name = pkg.manifest().display_name.clone();
    meta.sub_type = pkg.manifest().sub_type.clone();
    meta.properties = restore_properties(pkg)?;
    meta.interests = restore_interests(pkg)?;
    meta.attachments = restore_attachments(pkg)?;
    meta.resources = restore_resources(pkg)?;
    Ok(())
}

pub(super) fn capture_from_base(
    pkg: &RawDocumentPackage,
    (base, properties): (&DocumentBase, &DocumentProperties),
    named_views: &NamedViews,
    preview_picture: Option<&[u8]>,
    preview_picture_raw: Option<&Value>,
    attributes_raw: Option<&Value>,
) -> Result<RawDocumentPackage, PackageCodecError> {
    let mut root = pkg.root().clone();
    write_base_sections(&mut root, base, properties)?;
    write_named_views(&mut root, named_views)?;
    write_preview_picture(&mut root, preview_picture, preview_picture_raw);
    write_attributes(&mut root, attributes_raw);
    let mut manifest = pkg.manifest().clone();
    manifest.display_name = base.metadata().display_name.clone();
    manifest.sub_type = base.metadata().sub_type.clone();
    RawDocumentPackage::from_parts(manifest, root)
}

fn write_base_sections(
    root: &mut Mapping,
    base: &DocumentBase,
    properties: &DocumentProperties,
) -> Result<(), PackageCodecError> {
    write_manifest_fields(root, base);
    write_properties(root, properties)?;
    write_interests(root, &base.metadata().interests)?;
    write_attachments(root, &base.metadata().attachments)?;
    write_resources(root, &base.metadata().resources)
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

/// The GUID in the names of faces and edges. A saved copy has its own file identity, but its recipe
/// has the names of its source, thus it keeps the GUID of the source for them.
fn restore_guid(pkg: &RawDocumentPackage) -> Result<Option<DocumentGuid>, PackageCodecError> {
    if let Some(names) = pkg.root().get(PartCodec::NAMING_GUID) {
        let text = names.as_str().unwrap_or_default();
        return text.parse().map(Some).map_err(codec_err);
    }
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
    let records = collect_property_records(props)?;
    let mut model = root
        .get("model")
        .and_then(Value::as_mapping)
        .cloned()
        .unwrap_or_default();
    if records.is_empty() {
        // The package still has the section of the file, and a removed property must not come back.
        if model.remove("properties").is_some() {
            root.insert("model".into(), Value::Mapping(model));
        }
        return Ok(());
    }
    model.insert(
        "properties".into(),
        serde_yaml_ng::to_value(records).map_err(codec_err)?,
    );
    root.insert("model".into(), Value::Mapping(model));
    Ok(())
}

fn collect_property_records(
    props: &DocumentProperties,
) -> Result<Vec<PropertyRecipe>, PackageCodecError> {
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
    Ok(records)
}

fn decode_property_value(rec: &PropertyRecipe) -> Result<VariantValue, PackageCodecError> {
    let parsed = match rec.kind.as_str() {
        "boolean" => parse_bool(&rec.value).map(VariantValue::Boolean),
        "integer" => rec.value.parse().ok().map(VariantValue::Integer),
        "double" => rec
            .value
            .parse::<f64>()
            .ok()
            .filter(|v| v.is_finite())
            .map(VariantValue::Double),
        "string" => Some(VariantValue::String(rec.value.clone())),
        "bytes" => Some(decode_bytes_property(&rec.name, &rec.value)?),
        _ => None,
    };
    parsed
        .ok_or_else(|| PackageCodecError::new(format!("invalid property {}/{}", rec.set, rec.name)))
}

fn decode_bytes_property(name: &str, value: &str) -> Result<VariantValue, PackageCodecError> {
    let bytes = decode_base64(name, value)?;
    Ok(VariantValue::Bytes(Bytes(
        (!bytes.is_empty()).then_some(bytes),
    )))
}

fn encode_property_value(val: &VariantValue) -> Result<(&'static str, String), PackageCodecError> {
    match val {
        VariantValue::Boolean(b) => Ok(("boolean", b.to_string())),
        VariantValue::Integer(i) => Ok(("integer", i.to_string())),
        VariantValue::Double(d) if d.is_finite() => Ok(("double", d.to_string())),
        VariantValue::String(s) => Ok(("string", s.clone())),
        VariantValue::Bytes(b) => {
            Ok(("bytes", STANDARD.encode(b.0.as_deref().unwrap_or_default())))
        }
        other => Err(PackageCodecError::new(format!(
            "unsupported property {other:?}"
        ))),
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
        interests.put(decode_interest(s)?).map_err(codec_err)?;
    }
    Ok(interests)
}

fn decode_interest(s: StoredInterest) -> Result<DocumentInterestRecord, PackageCodecError> {
    let strength = match s.interest_type.as_str() {
        "" | "interested" => INTERESTED,
        "notInterested" => INTEREST_NONE,
        other => {
            return Err(PackageCodecError::new(format!(
                "invalid interest {other:?}"
            )));
        }
    };
    Ok(DocumentInterestRecord {
        client_id: s.client_id,
        name: s.name,
        interest_type: strength,
        data_version: s.data_version,
        client_data: s.client_data,
    })
}

fn write_interests(
    root: &mut Mapping,
    interests: &DocumentInterests,
) -> Result<(), PackageCodecError> {
    if interests.records().is_empty() {
        return Ok(());
    }
    let records: Vec<StoredInterest> = interests.records().iter().map(encode_interest).collect();
    root.insert(
        "interests".into(),
        serde_yaml_ng::to_value(records).map_err(codec_err)?,
    );
    Ok(())
}

fn encode_interest(r: &DocumentInterestRecord) -> StoredInterest {
    let interest_type = if r.interest_type == INTERESTED {
        "interested"
    } else {
        "notInterested"
    };
    StoredInterest {
        client_id: r.client_id.clone(),
        name: r.name.clone(),
        interest_type: interest_type.into(),
        data_version: r.data_version,
        client_data: r.client_data.clone(),
    }
}

fn restore_preview_picture(
    pkg: &RawDocumentPackage,
) -> Result<(Option<Vec<u8>>, Option<Value>), PackageCodecError> {
    let Some(val) = pkg.root().get("previewPicture").filter(|v| !v.is_null()) else {
        return Ok((None, None));
    };
    // The storage crate writes a small picture as `rgb` and a large one as `png`.
    let pixels = val.get("rgb").or_else(|| val.get("png"));
    if let Some(pixels) = pixels.and_then(Value::as_str) {
        let bytes = decode_base64("previewPicture", pixels)?;
        return Ok((Some(bytes), Some(val.clone())));
    }
    if let Some(text) = val.as_str() {
        return Ok((Some(decode_base64("previewPicture", text)?), None));
    }
    let bytes: Vec<u8> = serde_yaml_ng::from_value(val.clone()).map_err(codec_err)?;
    Ok((Some(bytes), None))
}

fn write_preview_picture(root: &mut Mapping, preview: Option<&[u8]>, raw: Option<&Value>) {
    if let Some(val) = raw {
        root.insert("previewPicture".into(), val.clone());
    } else if let Some(bytes) = preview {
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
