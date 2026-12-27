// SPDX-License-Identifier: GPL-2.0-only
//! Document and entity attributes in a document file (#4441).

use crate::{
    PackageCodecError, RawDocumentPackage, decode_base64,
    document_properties::{decode_variant_value, encode_property_value},
};
use base64::{Engine, engine::general_purpose::STANDARD};
use oblikovati_foundation::{AttributeTarget, DocumentAttributes};
use serde::{Deserialize, Serialize};
use serde_yaml_ng::{Mapping, Value};

#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct AnchorRecipe {
    target: String,
    #[serde(default)]
    sets: Vec<SetRecipe>,
}

#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct SetRecipe {
    name: String,
    #[serde(default)]
    attributes: Vec<EntryRecipe>,
}

#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct EntryRecipe {
    name: String,
    #[serde(rename = "type")]
    kind: String,
    value: String,
}

impl RawDocumentPackage {
    /// Read document and entity attributes from the root section `attributes`.
    /// Example: `let attributes = package.read_document_attributes()?;`.
    pub fn read_document_attributes(&self) -> Result<DocumentAttributes, PackageCodecError> {
        read_document_attributes(self)
    }

    /// Write document and entity attributes to the root section `attributes`.
    /// Example: `package.write_document_attributes(&attributes)?;`.
    pub fn write_document_attributes(
        &mut self,
        attributes: &DocumentAttributes,
    ) -> Result<(), PackageCodecError> {
        write_document_attributes(self.root_mut(), attributes)
    }
}

pub(crate) fn read_document_attributes(
    pkg: &RawDocumentPackage,
) -> Result<DocumentAttributes, PackageCodecError> {
    let anchors: Vec<AnchorRecipe> = match pkg.root().get("attributes") {
        None | Some(Value::Null) => Vec::new(),
        Some(section) => serde_yaml_ng::from_value(section.clone()).map_err(codec_err)?,
    };
    let mut attributes = DocumentAttributes::default();
    for anchor in anchors {
        restore_anchor(&mut attributes, anchor)?;
    }
    Ok(attributes)
}

pub(crate) fn write_document_attributes(
    root: &mut Mapping,
    attributes: &DocumentAttributes,
) -> Result<(), PackageCodecError> {
    let anchors = collect_anchors(attributes)?;
    if anchors.is_empty() {
        root.remove("attributes");
        return Ok(());
    }
    root.insert(
        "attributes".into(),
        serde_yaml_ng::to_value(anchors).map_err(codec_err)?,
    );
    Ok(())
}

fn restore_anchor(
    attributes: &mut DocumentAttributes,
    anchor: AnchorRecipe,
) -> Result<(), PackageCodecError> {
    let bytes = decode_base64("attributes.target", &anchor.target)?;
    let target = AttributeTarget::from_encoded(&bytes).map_err(codec_err)?;
    for set in anchor.sets {
        attributes
            .ensure_set(&target, &set.name)
            .map_err(codec_err)?;
        for entry in set.attributes {
            let label = format!("attribute {}/{}", set.name, entry.name);
            let value = decode_variant_value(&label, &entry.kind, &entry.value)?;
            attributes
                .put(&target, &set.name, &entry.name, value)
                .map_err(codec_err)?;
        }
    }
    Ok(())
}

fn collect_anchors(
    attributes: &DocumentAttributes,
) -> Result<Vec<AnchorRecipe>, PackageCodecError> {
    let mut out = Vec::new();
    for anchor in attributes.anchors() {
        let mut sets = Vec::new();
        for set in anchor.sets() {
            sets.push(encode_set(&set.name, set.attributes())?);
        }
        if !sets.is_empty() {
            out.push(AnchorRecipe {
                target: STANDARD.encode(anchor.target.encoded()),
                sets,
            });
        }
    }
    Ok(out)
}

fn encode_set(
    name: &str,
    attributes: &[oblikovati_foundation::ObjectAttribute],
) -> Result<SetRecipe, PackageCodecError> {
    let mut entries = Vec::new();
    for attr in attributes {
        let (kind, value) = encode_property_value(&attr.value)?;
        entries.push(EntryRecipe {
            name: attr.name.clone(),
            kind: kind.into(),
            value,
        });
    }
    Ok(SetRecipe {
        name: name.to_owned(),
        attributes: entries,
    })
}

fn codec_err(err: impl std::fmt::Display) -> PackageCodecError {
    PackageCodecError::new(err.to_string())
}

#[cfg(test)]
#[path = "document_attributes_tests.rs"]
mod tests;
