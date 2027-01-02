// SPDX-License-Identifier: GPL-2.0-only
//! Document-qualified persistent assembly occurrence identity and exact paths (#3986).
use super::DocumentGuid;
use std::fmt;

/// Canonical wire prefix for document-qualified assembly occurrence references.
pub const OCCURRENCE_REF_V1_PREFIX: &str = "occurrence/v1/";

/// A document-qualified persistent identity for one assembly occurrence.
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct OccurrenceReference {
    document: DocumentGuid,
    occurrence_id: u64,
}

impl OccurrenceReference {
    /// Construct a document-qualified occurrence reference; rejects zero IDs.
    ///
    /// Example: `OccurrenceReference::new(guid, 1)?`.
    pub fn new(document: DocumentGuid, occurrence_id: u64) -> Result<Self, String> {
        if occurrence_id == 0 {
            return Err(
                "occurrence reference ID 0: expected a positive canonical u64 occurrence ID".into(),
            );
        }
        Ok(Self {
            document,
            occurrence_id,
        })
    }

    /// Parse a canonical `occurrence/v1/<document-guid>/<occurrence-id>` string.
    ///
    /// Example: `OccurrenceReference::parse("occurrence/v1/11111111-2222-3333-4444-555555555555/1")?`.
    pub fn parse(raw: &str) -> Result<Self, String> {
        let (guid_text, id_text) = split_occurrence_ref(raw).ok_or_else(|| malformed(raw))?;
        let document = parse_canonical_guid(guid_text).ok_or_else(|| malformed(raw))?;
        let occurrence_id = parse_canonical_id(id_text).ok_or_else(|| malformed(raw))?;
        Ok(Self {
            document,
            occurrence_id,
        })
    }

    /// Parse an occurrence reference and verify it belongs to `expected_document`.
    ///
    /// Rejects malformed, unqualified, and cross-document references.
    /// Example: `OccurrenceReference::parse_for_document(raw, assembly_guid)?`.
    pub fn parse_for_document(raw: &str, expected_document: DocumentGuid) -> Result<u64, String> {
        let parsed = Self::parse(raw)?;
        if parsed.document != expected_document {
            return Err(format!(
                "occurrence reference {raw:?}: belongs to document {}, expected assembly document {expected_document}",
                parsed.document
            ));
        }
        Ok(parsed.occurrence_id)
    }

    /// Return the owning assembly document GUID; example: `reference.document()`.
    pub const fn document(self) -> DocumentGuid {
        self.document
    }

    /// Return the document-local persistent occurrence ID; example: `reference.occurrence_id()`.
    pub const fn occurrence_id(self) -> u64 {
        self.occurrence_id
    }
}

impl fmt::Display for OccurrenceReference {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            formatter,
            "{OCCURRENCE_REF_V1_PREFIX}{}/{}",
            self.document, self.occurrence_id
        )
    }
}

/// An exact ordered path of document-qualified occurrence identities from root to leaf.
#[derive(Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct OccurrencePath(Vec<OccurrenceReference>);

impl OccurrencePath {
    /// Construct a nonempty occurrence path; example: `OccurrencePath::new(vec![root_occ])?`.
    pub fn new(segments: Vec<OccurrenceReference>) -> Result<Self, String> {
        if segments.is_empty() {
            return Err(
                "occurrence path []: expected at least one document-qualified occurrence reference"
                    .into(),
            );
        }
        Ok(Self(segments))
    }

    /// Parse a slice of canonical occurrence reference strings.
    ///
    /// Example: `OccurrencePath::parse(&path_strings)?`.
    pub fn parse(raw: &[String]) -> Result<Self, String> {
        let segments = raw
            .iter()
            .map(|segment| OccurrenceReference::parse(segment))
            .collect::<Result<Vec<_>, _>>()?;
        Self::new(segments)
    }

    /// Encode each path segment as its canonical string; example: `path.to_strings()`.
    pub fn to_strings(&self) -> Vec<String> {
        self.0.iter().map(ToString::to_string).collect()
    }

    /// Borrow the ordered occurrence segments; example: `path.segments()`.
    pub fn segments(&self) -> &[OccurrenceReference] {
        &self.0
    }

    /// Return the leaf occurrence reference; example: `path.leaf()`.
    pub fn leaf(&self) -> OccurrenceReference {
        self.0[self.0.len() - 1]
    }
}

fn split_occurrence_ref(raw: &str) -> Option<(&str, &str)> {
    let rest = raw.strip_prefix(OCCURRENCE_REF_V1_PREFIX)?;
    let (guid_text, id_text) = rest.split_once('/')?;
    (!id_text.contains('/')).then_some((guid_text, id_text))
}

fn parse_canonical_guid(guid_text: &str) -> Option<DocumentGuid> {
    let document = guid_text.parse::<DocumentGuid>().ok()?;
    (guid_text == document.to_string()).then_some(document)
}

fn parse_canonical_id(id_text: &str) -> Option<u64> {
    let occurrence_id = id_text.parse::<u64>().ok()?;
    (occurrence_id != 0 && id_text == occurrence_id.to_string()).then_some(occurrence_id)
}

fn malformed(raw: &str) -> String {
    format!(
        "occurrence reference {raw:?}: expected {OCCURRENCE_REF_V1_PREFIX}<canonical document GUID>/<positive canonical u64 occurrence ID>"
    )
}

#[cfg(test)]
#[path = "occurrence_ref_tests.rs"]
mod tests;
