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
        let rest = raw
            .strip_prefix(OCCURRENCE_REF_V1_PREFIX)
            .ok_or_else(|| malformed(raw))?;
        let Some((guid_text, id_text)) = rest.split_once('/') else {
            return Err(malformed(raw));
        };
        if id_text.contains('/') {
            return Err(malformed(raw));
        }
        let document = guid_text
            .parse::<DocumentGuid>()
            .map_err(|_| malformed(raw))?;
        if guid_text != document.to_string() {
            return Err(malformed(raw));
        }
        let occurrence_id = id_text.parse::<u64>().map_err(|_| malformed(raw))?;
        if occurrence_id == 0 || id_text != occurrence_id.to_string() {
            return Err(malformed(raw));
        }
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

    /// Return the root owning assembly document GUID; example: `path.root_document()`.
    pub fn root_document(&self) -> DocumentGuid {
        self.0[0].document
    }

    /// Return the leaf occurrence reference; example: `path.leaf()`.
    pub fn leaf(&self) -> OccurrenceReference {
        self.0[self.0.len() - 1]
    }
}

fn malformed(raw: &str) -> String {
    format!(
        "occurrence reference {raw:?}: expected {OCCURRENCE_REF_V1_PREFIX}<canonical document GUID>/<positive canonical u64 occurrence ID>"
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    fn guid(text: &str) -> DocumentGuid {
        text.parse().unwrap()
    }

    #[test]
    fn round_trips_occurrence_reference_and_nested_path() {
        let root = guid("11111111-2222-3333-4444-555555555555");
        let sub = guid("aaaaaaaa-bbbb-cccc-dddd-eeeeeeeeeeee");
        let first = OccurrenceReference::new(root, 2).unwrap();
        let second = OccurrenceReference::new(sub, 5).unwrap();
        assert_eq!(
            first.to_string(),
            "occurrence/v1/11111111-2222-3333-4444-555555555555/2"
        );
        assert_eq!(
            OccurrenceReference::parse_for_document(&first.to_string(), root).unwrap(),
            2
        );
        let path = OccurrencePath::new(vec![first, second]).unwrap();
        let encoded = path.to_strings();
        assert_eq!(OccurrencePath::parse(&encoded).unwrap(), path);
        assert_eq!(path.root_document(), root);
        assert_eq!(path.leaf(), second);
    }

    #[test]
    fn rejects_empty_malformed_unqualified_and_wrong_document_references() {
        let root = guid("11111111-2222-3333-4444-555555555555");
        let other = guid("aaaaaaaa-bbbb-cccc-dddd-eeeeeeeeeeee");
        let foreign = OccurrenceReference::new(other, 1).unwrap().to_string();
        assert!(OccurrenceReference::parse_for_document(&foreign, root).is_err());
        assert!(OccurrenceReference::new(root, 0).is_err());
        assert!(OccurrencePath::new(vec![]).is_err());
        for bad in [
            "",
            "Part1:1",
            "occurrence/v1/",
            "occurrence/v1/not-a-guid/1",
            "occurrence/v1/11111111222233334444555555555555/1",
            "occurrence/v1/11111111-2222-3333-4444-555555555555/0",
            "occurrence/v1/11111111-2222-3333-4444-555555555555/01",
            "occurrence/v1/11111111-2222-3333-4444-555555555555/+1",
            "occurrence/v1/11111111-2222-3333-4444-555555555555/1/extra",
            "occurrence/v1/AAAAAAAA-BBBB-CCCC-DDDD-EEEEEEEEEEEE/1",
        ] {
            assert!(
                OccurrenceReference::parse_for_document(bad, root).is_err(),
                "{bad}"
            );
        }
    }
}
