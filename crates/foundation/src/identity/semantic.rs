// SPDX-License-Identifier: GPL-2.0-only
use super::{DocumentGuid, ReferenceEnvelope, ReferenceScheme, envelope::start_name};
mod decode;
pub(crate) mod family;
/// Versioned semantic name: stable recipe sources, never a geometric anchor.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SemanticReferenceName {
    document: DocumentGuid,
    feature: u64,
    kind: u32,
    operation: String,
    role: String,
    sources: Vec<u64>,
}
impl SemanticReferenceName {
    /// Define one stable construction role; example: `SemanticReferenceName::new(doc, 1, 1, "sketch-prism", "side", &[1, 101])?`.
    pub fn new(
        document: DocumentGuid,
        feature: u64,
        kind: u32,
        operation: &str,
        role: &str,
        sources: &[u64],
    ) -> Result<Self, String> {
        require_semantic_tag(operation)?;
        require_semantic_tag(role)?;
        require_semantic_sources(feature, kind, sources)?;
        Ok(Self {
            document,
            feature,
            kind,
            operation: operation.into(),
            role: role.into(),
            sources: sources.into(),
        })
    }
    /// Serialize scheme 2 with fixed little-endian counts and IDs; example: `name.encode()?`.
    pub fn encode(&self) -> Result<Vec<u8>, String> {
        // The document, the two tags and the count of sources, each of the three after its 2 bytes.
        let size = 16 + 6 + self.operation.len() + self.role.len() + 8 * self.sources.len();
        let header = (self.feature, self.kind);
        let mut name = start_name(ReferenceScheme::Semantic, header, size)
            .map_err(|cause| cause.to_string())?;
        name.extend_from_slice(self.document.as_bytes());
        append_tag(&mut name, &self.operation);
        append_tag(&mut name, &self.role);
        name.extend_from_slice(&(self.sources.len() as u16).to_le_bytes());
        for source in &self.sources {
            name.extend_from_slice(&source.to_le_bytes());
        }
        Ok(name)
    }
    /// The names that differ from this one only in their last source. Example:
    /// `SemanticReferenceName::new(doc, 1, 1, "import", "face", &[1])?.numbered()?.name(7)?`.
    pub fn numbered(&self) -> Result<NumberedReferenceNames, String> {
        if self.sources.is_empty() {
            return Err("semantic sources []: expected a last source to number".into());
        }
        self.encode().map(NumberedReferenceNames)
    }
    /// Validate a persisted semantic name, refusing legacy meaning; example: `SemanticReferenceName::decode(&bytes)?`.
    pub fn decode(encoded: &[u8]) -> Result<Self, String> {
        decode::name(semantic_envelope(encoded)?)
    }
    /// Validate a persisted name and read only its document, without a copy of its parts.
    pub(crate) fn decode_document(encoded: &[u8]) -> Result<DocumentGuid, String> {
        decode::document(semantic_envelope(encoded)?)
    }
    /// Read the persistent document namespace; example: `name.document() == active_guid`.
    pub fn document(&self) -> DocumentGuid {
        self.document
    }
}
/// Names that differ only in their last source. Each triangle of a mesh has such a name, and the
/// check and the text of the common part are made one time (#4405).
pub struct NumberedReferenceNames(Vec<u8>);
impl NumberedReferenceNames {
    /// The same bytes as `SemanticReferenceName::new` with `last` as its last source, encoded.
    /// Example: `names.name(7)?`.
    pub fn name(&self, last: u64) -> Result<Vec<u8>, String> {
        if last == 0 {
            return Err("semantic last source 0: expected a nonzero source ID".into());
        }
        let mut name = self.0.clone();
        let start = name.len() - 8;
        name[start..].copy_from_slice(&last.to_le_bytes());
        Ok(name)
    }
}
fn semantic_envelope(encoded: &[u8]) -> Result<ReferenceEnvelope<'_>, String> {
    let envelope = ReferenceEnvelope::decode(encoded).map_err(|cause| cause.to_string())?;
    if envelope.scheme != ReferenceScheme::Semantic {
        return Err(format!(
            "reference scheme {:?}: expected semantic scheme 2",
            envelope.scheme
        ));
    }
    Ok(envelope)
}
fn require_semantic_tag(tag: &str) -> Result<(), String> {
    if tag.is_empty()
        || tag.len() > 64
        || !tag
            .bytes()
            .all(|byte| byte.is_ascii_lowercase() || byte.is_ascii_digit() || byte == b'-')
    {
        return Err(format!(
            "semantic tag {tag:?}: expected 1..64 lowercase ASCII letters, digits or hyphens"
        ));
    }
    Ok(())
}
fn require_semantic_sources(feature: u64, kind: u32, sources: &[u64]) -> Result<(), String> {
    if feature == 0
        || !matches!(kind, 1..=4 | 10 | 11 | 20 | 21)
        || sources.len() > 64
        || sources.contains(&0)
    {
        return Err(format!(
            "semantic feature {feature}, kind {kind}, sources {sources:?}: expected a nonzero feature, supported model kind and at most 64 nonzero source IDs"
        ));
    }
    Ok(())
}
fn append_tag(payload: &mut Vec<u8>, tag: &str) {
    payload.extend_from_slice(&(tag.len() as u16).to_le_bytes());
    payload.extend_from_slice(tag.as_bytes());
}
