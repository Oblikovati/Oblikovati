// SPDX-License-Identifier: GPL-2.0-only
//! Format-agnostic `.opd` raw document package envelope (`RawDocumentPackage`).
//! Zero knowledge of Sketch, Part, Assembly, Drawing, or Asset recipe schemas.

use crate::yaml_guard::reject_ambiguous_merge_keys;
use base64::{Engine, engine::general_purpose::STANDARD};
use oblikovati_foundation::{DocumentKind, RawPackageSections};
use serde::{Deserialize, Serialize};
use serde_yaml_ng::{Mapping, Value};
use std::{collections::BTreeMap, error::Error, fmt};

const RESERVED_KEYS: &[&str] = &[
    "schemaVersion",
    "documentType",
    "subType",
    "displayName",
    "data",
];

/// Structured storage/codec error carrying section or path context.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct StorageError {
    pub context: String,
    pub detail: String,
}

impl StorageError {
    pub fn codec(context: impl Into<String>, detail: impl Into<String>) -> Self {
        Self {
            context: context.into(),
            detail: detail.into(),
        }
    }
}

impl fmt::Display for StorageError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "storage {}: {}", self.context, self.detail)
    }
}

impl Error for StorageError {}

/// Raw `.opd` manifest header stored at the root of every package envelope.
#[derive(Clone, Debug, Default, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PackageManifest {
    pub schema_version: u32,
    pub document_type: u32,
    #[serde(default)]
    pub sub_type: String,
    #[serde(default)]
    pub display_name: String,
}

/// Format-agnostic `.opd` envelope holding a manifest, opaque named YAML sections,
/// and base64-framed named binary streams.
#[derive(Clone, Debug, PartialEq)]
pub struct RawDocumentPackage {
    manifest: PackageManifest,
    sections: BTreeMap<String, Value>,
    streams: BTreeMap<String, Vec<u8>>,
}

impl RawDocumentPackage {
    pub fn empty_container() -> Self {
        Self {
            manifest: PackageManifest::default(),
            sections: BTreeMap::new(),
            streams: BTreeMap::new(),
        }
    }

    pub fn new(manifest: PackageManifest) -> Self {
        Self {
            manifest,
            sections: BTreeMap::new(),
            streams: BTreeMap::new(),
        }
    }

    pub fn manifest(&self) -> &PackageManifest {
        &self.manifest
    }

    pub fn section(&self, name: &str) -> Option<&Value> {
        self.sections.get(name)
    }

    pub fn section_names(&self) -> Vec<&str> {
        self.sections.keys().map(String::as_str).collect()
    }

    pub fn with_section(
        &self,
        name: impl Into<String>,
        value: Value,
    ) -> Result<Self, StorageError> {
        let key = name.into();
        if RESERVED_KEYS.contains(&key.as_str()) {
            return Err(StorageError::codec(
                &key,
                "reserved envelope key cannot be overwritten as an opaque section",
            ));
        }
        let mut next = self.clone();
        next.sections.insert(key, value);
        Ok(next)
    }

    pub fn streams(&self) -> &BTreeMap<String, Vec<u8>> {
        &self.streams
    }

    pub fn with_stream(&self, name: impl Into<String>, bytes: &[u8]) -> Self {
        let mut next = self.clone();
        next.streams.insert(name.into(), bytes.to_vec());
        next
    }

    pub fn without_stream(&self, name: &str) -> Self {
        let mut next = self.clone();
        next.streams.remove(name);
        next
    }

    /// Drop regenerable `cache/` streams and report reclaimed uncompressed bytes.
    pub fn without_caches(&self) -> (Self, usize) {
        let mut next = self.clone();
        let mut reclaimed = 0usize;
        next.streams.retain(|name, bytes| {
            if name.starts_with("cache/") {
                reclaimed = reclaimed.saturating_add(bytes.len());
                false
            } else {
                true
            }
        });
        (next, reclaimed)
    }

    /// Convert domain-encoded `RawPackageSections` into a wire-ready `RawDocumentPackage`.
    pub fn from_foundation_sections(raw: &RawPackageSections) -> Result<Self, StorageError> {
        let mut pkg = Self::new(PackageManifest {
            schema_version: raw.schema_version,
            document_type: raw.document_kind.wire_code(),
            sub_type: String::new(),
            display_name: raw.display_name.clone(),
        });
        for (name, yaml_text) in &raw.sections {
            let value: Value = serde_yaml_ng::from_str(yaml_text)
                .map_err(|e| StorageError::codec(name, format!("invalid YAML section: {e}")))?;
            pkg = pkg.with_section(name.clone(), value)?;
        }
        for (name, bytes) in &raw.streams {
            pkg = pkg.with_stream(name.clone(), bytes);
        }
        Ok(pkg)
    }

    /// Convert a decoded `RawDocumentPackage` back into `foundation::RawPackageSections`.
    pub fn to_foundation_sections(&self) -> Result<RawPackageSections, StorageError> {
        let kind = DocumentKind::from_wire_code(self.manifest.document_type)
            .map_err(|e| StorageError::codec("documentType", e.to_string()))?;
        let mut out = RawPackageSections::new(
            self.manifest.schema_version,
            kind,
            self.manifest.display_name.clone(),
        );
        for (name, value) in &self.sections {
            let encoded = serde_yaml_ng::to_string(value)
                .map_err(|e| StorageError::codec(name, format!("YAML encode failed: {e}")))?;
            out.sections.insert(name.clone(), encoded);
        }
        out.streams = self.streams.clone();
        Ok(out)
    }

    /// Decode a raw `.opd` YAML envelope while preserving unknown domain sections verbatim.
    pub fn decode(encoded: &[u8]) -> Result<Self, StorageError> {
        let value: Value = serde_yaml_ng::from_slice(encoded)
            .map_err(|e| StorageError::codec("envelope", format!("invalid YAML: {e}")))?;
        let root = value
            .as_mapping()
            .ok_or_else(|| StorageError::codec("envelope", "expected a top-level YAML mapping"))?;
        reject_ambiguous_merge_keys(root)?;
        let manifest = parse_manifest(root)?;
        let streams = parse_streams(root)?;
        let mut sections = BTreeMap::new();
        for (k, v) in root {
            let Some(key) = k.as_str() else {
                return Err(StorageError::codec(
                    "envelope",
                    "expected string keys at package root",
                ));
            };
            if !RESERVED_KEYS.contains(&key) {
                sections.insert(key.to_owned(), v.clone());
            }
        }
        Ok(Self {
            manifest,
            sections,
            streams,
        })
    }

    /// Encode the envelope deterministically to YAML bytes.
    pub fn encode(&self) -> Result<Vec<u8>, StorageError> {
        let mut root = Mapping::new();
        root.insert("schemaVersion".into(), self.manifest.schema_version.into());
        root.insert("documentType".into(), self.manifest.document_type.into());
        if !self.manifest.sub_type.is_empty() {
            root.insert("subType".into(), self.manifest.sub_type.clone().into());
        }
        if !self.manifest.display_name.is_empty() {
            root.insert(
                "displayName".into(),
                self.manifest.display_name.clone().into(),
            );
        }
        for (name, value) in &self.sections {
            root.insert(name.clone().into(), value.clone());
        }
        if !self.streams.is_empty() {
            let mut data = Mapping::new();
            for (name, bytes) in &self.streams {
                data.insert(name.clone().into(), STANDARD.encode(bytes).into());
            }
            root.insert("data".into(), Value::Mapping(data));
        }
        reject_ambiguous_merge_keys(&root)?;
        serde_yaml_ng::to_string(&Value::Mapping(root))
            .map(String::into_bytes)
            .map_err(|e| StorageError::codec("envelope", format!("YAML encode failed: {e}")))
    }
}

fn parse_manifest(root: &Mapping) -> Result<PackageManifest, StorageError> {
    let mut header = Mapping::new();
    header.insert(
        "schemaVersion".into(),
        root.get("schemaVersion").cloned().unwrap_or(0.into()),
    );
    header.insert(
        "documentType".into(),
        root.get("documentType").cloned().unwrap_or(0.into()),
    );
    if let Some(sub) = root.get("subType") {
        header.insert("subType".into(), sub.clone());
    }
    if let Some(name) = root.get("displayName") {
        header.insert("displayName".into(), name.clone());
    }
    serde_yaml_ng::from_value(Value::Mapping(header))
        .map_err(|e| StorageError::codec("manifest", format!("invalid manifest fields: {e}")))
}

fn parse_streams(root: &Mapping) -> Result<BTreeMap<String, Vec<u8>>, StorageError> {
    let Some(raw_data) = root.get("data") else {
        return Ok(BTreeMap::new());
    };
    let map = raw_data
        .as_mapping()
        .ok_or_else(|| StorageError::codec("data", "expected a mapping of named streams"))?;
    let mut out = BTreeMap::new();
    for (k, v) in map {
        let name = k
            .as_str()
            .ok_or_else(|| StorageError::codec("data", "expected string stream name"))?;
        let encoded = v
            .as_str()
            .ok_or_else(|| StorageError::codec(name, "expected base64 string payload"))?;
        let bytes = STANDARD
            .decode(encoded.trim())
            .map_err(|e| StorageError::codec(name, format!("invalid base64 stream: {e}")))?;
        out.insert(name.to_owned(), bytes);
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn raw_envelope_round_trips_opaque_sections_and_compacts_caches() {
        let raw = RawDocumentPackage::new(PackageManifest {
            schema_version: 3,
            document_type: DocumentKind::Part.wire_code(),
            sub_type: "sheet-metal".into(),
            display_name: "Bracket".into(),
        })
        .with_section(
            "parameters",
            serde_yaml_ng::from_str("width: 40 mm\n").unwrap(),
        )
        .unwrap()
        .with_stream("addin/state", &[1, 2, 3])
        .with_stream("cache/mesh", &[9, 9, 9, 9]);

        let bytes = raw.encode().unwrap();
        let decoded = RawDocumentPackage::decode(&bytes).unwrap();
        assert_eq!(decoded.manifest(), raw.manifest());
        assert_eq!(decoded.section_names(), vec!["parameters"]);
        assert_eq!(
            decoded.streams().get("addin/state").map(Vec::as_slice),
            Some(&[1, 2, 3][..])
        );

        let (compacted, reclaimed) = decoded.without_caches();
        assert_eq!(reclaimed, 4);
        assert!(!compacted.streams().contains_key("cache/mesh"));
        let without = compacted.without_stream("addin/state");
        assert!(without.streams().is_empty());

        let sections = decoded.to_foundation_sections().unwrap();
        let rebuilt = RawDocumentPackage::from_foundation_sections(&sections).unwrap();
        assert_eq!(rebuilt.section_names(), vec!["parameters"]);
    }

    #[test]
    fn reserved_keys_and_malformed_envelopes_fail_explicitly() {
        let base = RawDocumentPackage::empty_container();
        assert!(base.with_section("data", Value::Null).is_err());
        assert!(RawDocumentPackage::decode(b"- not-a-mapping\n").is_err());
        assert!(RawDocumentPackage::decode(b"data:\n  bad: '%%%'\n").is_err());
        assert!(RawDocumentPackage::decode(b"part:\n  <<: {x: 1}\n").is_err());
    }
}
