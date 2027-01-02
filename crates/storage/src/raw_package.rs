// SPDX-License-Identifier: GPL-2.0-only
//! Schema-agnostic `.opd` / `.obk` container (`RawDocumentPackage`), manifest, and binary streams.
//! Zero knowledge of Sketch, Part, Assembly, Drawing, or Asset recipe schemas.

use crate::{
    binary_text::decode_base64,
    corliss_framing::is_ole_compound_file,
    yaml_graph::parse_package_root,
    yaml_write_guard::{reject_ambiguous_merge_keys, reject_ambiguous_merge_value},
};
use base64::{Engine, engine::general_purpose::STANDARD};
use oblikovati_api::types::DocumentType;
use oblikovati_foundation::{Document, DocumentKind, DomainError};
use serde::Deserialize;
use serde_yaml_ng::{Mapping, Value};
use std::{collections::BTreeMap, error::Error, fmt};

/// File-level metadata. Document kind remains a numeric wire value until host validation.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct PackageManifest {
    pub schema_version: u32,
    pub document_type: u32,
    #[serde(default)]
    pub sub_type: String,
    #[serde(default)]
    pub display_name: String,
}

impl PackageManifest {
    /// Decode `document_type` into a validated foundation [`DocumentKind`].
    pub fn document_kind(&self) -> Result<DocumentKind, DomainError> {
        DocumentKind::from_wire(DocumentType(self.document_type))
    }

    /// Read the canonical document kind; example: `manifest.type_name() == "part"`.
    pub fn type_name(&self) -> &'static str {
        match self.document_kind() {
            Ok(DocumentKind::Part) => "part",
            Ok(DocumentKind::Assembly) => "assembly",
            Ok(DocumentKind::Drawing) => "drawing",
            Ok(DocumentKind::Presentation) => "presentation",
            Err(_) => "unknown",
        }
    }
}

/// A refused package with an input-specific diagnostic.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct PackageCodecError(pub String);

impl PackageCodecError {
    /// Construct a new package codec error with a diagnostic message.
    pub fn new(message: impl Into<String>) -> Self {
        Self(message.into())
    }
}

impl fmt::Display for PackageCodecError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(&self.0)
    }
}

impl Error for PackageCodecError {}

/// Storage serialization contract implemented by document aggregates (`Part`, `Assembly`, `Drawing`)
/// over schema-agnostic [`RawDocumentPackage`] containers.
pub trait DocumentPackageCodec: Document {
    fn encode_package(&self) -> Result<RawDocumentPackage, PackageCodecError>;
    fn decode_package(package: &RawDocumentPackage) -> Result<Self, PackageCodecError>;
}

/// Schema-agnostic YAML/binary container holding a manifest, named YAML sections,
/// and base64-encoded binary streams under `data`.
#[derive(Clone, Debug, PartialEq)]
pub struct RawDocumentPackage {
    manifest: PackageManifest,
    root: Mapping,
    streams: BTreeMap<String, Vec<u8>>,
}

impl RawDocumentPackage {
    /// Create a fresh empty schema-3 package for a given [`DocumentKind`] and display name.
    pub fn empty(kind: DocumentKind, display_name: impl Into<String>) -> Self {
        let display_name = display_name.into();
        let manifest = PackageManifest {
            schema_version: 3,
            document_type: kind.to_wire().0,
            sub_type: String::new(),
            display_name: display_name.clone(),
        };
        let mut root = Mapping::new();
        root.insert("schemaVersion".into(), 3.into());
        root.insert("documentType".into(), manifest.document_type.into());
        if !display_name.is_empty() {
            root.insert("displayName".into(), display_name.into());
        }
        Self {
            manifest,
            root,
            streams: BTreeMap::new(),
        }
    }

    /// Create a manifest-free container used by standalone stream files.
    pub fn empty_container() -> Self {
        Self {
            manifest: PackageManifest {
                schema_version: 0,
                document_type: 0,
                sub_type: String::new(),
                display_name: String::new(),
            },
            root: Mapping::new(),
            streams: BTreeMap::new(),
        }
    }

    /// Decode a schema-2 or schema-3 YAML `.opd`/`.obk` container without interpreting domain schemas.
    pub fn decode(encoded: &[u8]) -> Result<Self, PackageCodecError> {
        reject_binary_container(encoded)?;
        let root = parse_package_root(encoded)?;
        let manifest = decode_manifest(&root)?;
        if !matches!(manifest.schema_version, 2 | 3) {
            return Err(PackageCodecError(format!(
                "schemaVersion {}: expected 2 or 3",
                manifest.schema_version
            )));
        }
        Self::from_parts(manifest, root)
    }

    /// Decode a container permitting a zero-manifest stream-only YAML file.
    pub fn decode_container(encoded: &[u8]) -> Result<Self, PackageCodecError> {
        let root = parse_package_root(encoded)?;
        let mut projection = root.clone();
        projection.entry("schemaVersion".into()).or_insert(0.into());
        projection.entry("documentType".into()).or_insert(0.into());
        let manifest = decode_manifest(&projection)?;
        if is_zero_manifest(&manifest) {
            validate_stream_container_keys(&root)?;
            return Self::from_parts(manifest, root);
        }
        Self::decode(encoded)
    }

    /// Assemble a validated container from an explicit manifest and root YAML mapping.
    pub fn from_parts(manifest: PackageManifest, root: Mapping) -> Result<Self, PackageCodecError> {
        let streams = decode_streams(&root)?;
        Ok(Self {
            manifest,
            root,
            streams,
        })
    }

    /// Encode this container back to YAML after checking write-guard merge-key invariants.
    pub fn encode(&self) -> Result<Vec<u8>, PackageCodecError> {
        reject_ambiguous_merge_keys(&self.root)?;
        serde_yaml_ng::to_string(&Value::Mapping(self.root.clone()))
            .map(String::into_bytes)
            .map_err(|err| PackageCodecError(format!("YAML encode: {err}")))
    }

    /// Borrow the parsed package manifest.
    pub fn manifest(&self) -> &PackageManifest {
        &self.manifest
    }

    /// Mutably borrow the parsed package manifest.
    pub fn manifest_mut(&mut self) -> &mut PackageManifest {
        &mut self.manifest
    }

    /// Borrow the root YAML mapping of the package.
    pub fn root(&self) -> &Mapping {
        &self.root
    }

    /// Mutably borrow the root YAML mapping of the package.
    pub fn root_mut(&mut self) -> &mut Mapping {
        &mut self.root
    }

    /// Encode one named top-level YAML section back to YAML after checking merge-key invariants.
    pub fn section_yaml(&self, name: &str) -> Result<Option<Vec<u8>>, PackageCodecError> {
        self.section(name)
            .map(|section| {
                reject_ambiguous_merge_value(section)?;
                serde_yaml_ng::to_string(section)
                    .map(String::into_bytes)
                    .map_err(|err| {
                        PackageCodecError(format!("YAML encode section {name:?}: {err}"))
                    })
            })
            .transpose()
    }

    /// Read a named top-level YAML section (e.g., `"parameters"`, `"sketches"`, `"assets"`).
    pub fn section(&self, name: &str) -> Option<&Value> {
        self.root.get(Value::String(name.to_owned()))
    }

    /// Return a copy with one named YAML section inserted or replaced.
    pub fn with_section(&self, name: &str, value: Value) -> Self {
        let mut next = self.clone();
        next.root.insert(Value::String(name.to_owned()), value);
        next
    }

    /// Return a copy with one named YAML section removed.
    pub fn without_section(&self, name: &str) -> Self {
        let mut next = self.clone();
        next.root.remove(Value::String(name.to_owned()));
        next
    }

    /// Borrow all decoded binary streams keyed by stream name.
    pub fn streams(&self) -> &BTreeMap<String, Vec<u8>> {
        &self.streams
    }

    /// Return a copy with one named base64 binary stream inserted or replaced.
    pub fn with_stream(&self, name: &str, bytes: &[u8]) -> Self {
        let mut next = self.clone();
        let mut section = next.stream_section();
        section.insert(name.into(), STANDARD.encode(bytes).into());
        next.streams.insert(name.into(), bytes.to_vec());
        next.root.insert("data".into(), Value::Mapping(section));
        next
    }

    /// Return a copy with one named binary stream removed.
    pub fn without_stream(&self, name: &str) -> Self {
        let mut next = self.clone();
        next.remove_stream(name);
        next
    }

    /// Drop only regenerable `cache/` streams and report reclaimed uncompressed bytes.
    pub fn without_caches(&self) -> Result<(Self, usize), PackageCodecError> {
        let mut next = self.clone();
        let mut reclaimed = 0usize;
        for (name, bytes) in self.streams.iter().filter(|(k, _)| k.starts_with("cache/")) {
            reclaimed = reclaimed.checked_add(bytes.len()).ok_or_else(|| {
                PackageCodecError(format!("cache byte count overflow at {reclaimed}"))
            })?;
            next.remove_stream(name);
        }
        Ok((next, reclaimed))
    }

    fn remove_stream(&mut self, name: &str) {
        if self.streams.remove(name).is_none() {
            return;
        }
        if let Some(section) = self.root.get_mut("data").and_then(Value::as_mapping_mut) {
            section.remove(name);
            if section.is_empty() {
                self.root.remove("data");
            }
        }
    }

    fn stream_section(&self) -> Mapping {
        self.root
            .get("data")
            .and_then(Value::as_mapping)
            .cloned()
            .unwrap_or_default()
    }
}

fn reject_binary_container(encoded: &[u8]) -> Result<(), PackageCodecError> {
    if encoded.starts_with(b"PK\x03\x04") {
        return Err(PackageCodecError(
            "legacy ZIP input: expected schema-2 or schema-3 YAML".into(),
        ));
    }
    if is_ole_compound_file(encoded) {
        return Err(PackageCodecError(
            "OLE2 compound file input: decode through Corliss framing, not YAML".into(),
        ));
    }
    Ok(())
}

fn decode_manifest(mapping: &Mapping) -> Result<PackageManifest, PackageCodecError> {
    serde_yaml_ng::from_value(Value::Mapping(mapping.clone())).map_err(|err| {
        PackageCodecError(format!(
            "package manifest: expected schemaVersion and documentType: {err}"
        ))
    })
}

fn validate_stream_container_keys(root: &Mapping) -> Result<(), PackageCodecError> {
    const ALLOWED: &[&str] = &[
        "schemaVersion",
        "documentType",
        "subType",
        "displayName",
        "data",
    ];
    for key in root.keys() {
        let valid = key.as_str().is_some_and(|name| ALLOWED.contains(&name));
        if !valid {
            return Err(PackageCodecError(format!(
                "stream container key {key:?}: expected manifest fields or data"
            )));
        }
    }
    Ok(())
}

fn is_zero_manifest(m: &PackageManifest) -> bool {
    m.schema_version == 0
        && m.document_type == 0
        && m.display_name.is_empty()
        && m.sub_type.is_empty()
}

fn decode_streams(root: &Mapping) -> Result<BTreeMap<String, Vec<u8>>, PackageCodecError> {
    let mapping = match root.get("data") {
        None | Some(Value::Null) => return Ok(BTreeMap::new()),
        Some(data) => data.as_mapping().ok_or_else(|| {
            PackageCodecError(
                "data section: expected a mapping of stream names to base64 strings".into(),
            )
        })?,
    };
    let mut streams = BTreeMap::new();
    for (k, v) in mapping {
        let (name, bytes) = decode_stream_entry(k, v)?;
        streams.insert(name, bytes);
    }
    Ok(streams)
}

fn decode_stream_entry(k: &Value, v: &Value) -> Result<(String, Vec<u8>), PackageCodecError> {
    let name = k
        .as_str()
        .ok_or_else(|| PackageCodecError(format!("stream key {k:?}: expected string")))?;
    let encoded = v
        .as_str()
        .ok_or_else(|| PackageCodecError(format!("stream {name:?}: expected base64 string")))?;
    let bytes = decode_base64(&format!("data stream {name:?}"), encoded)?;
    Ok((name.to_owned(), bytes))
}
