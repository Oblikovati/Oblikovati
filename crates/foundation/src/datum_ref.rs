// SPDX-License-Identifier: GPL-2.0-only
//! Document-qualified persistent authored datum reference (`datum/v2/<document-guid>/<feature-id>`).

use crate::{DatumFeatureId, DocumentGuid};
use std::fmt;

/// Canonical wire prefix for document-qualified authored datum references.
pub const DATUM_REF_V2_PREFIX: &str = "datum/v2/";

/// A document-qualified persistent reference to an authored work datum feature.
#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub struct DatumReference {
    document: DocumentGuid,
    feature: DatumFeatureId,
}

impl DatumReference {
    /// Construct a document-qualified datum reference; rejects zero feature IDs.
    ///
    /// Example: `DatumReference::new(guid, DatumFeatureId(1))?`.
    pub fn new(document: DocumentGuid, feature: DatumFeatureId) -> Result<Self, String> {
        if feature.0 == 0 {
            return Err(
                "datum reference feature ID 0: expected a positive canonical u64 feature ID".into(),
            );
        }
        Ok(Self { document, feature })
    }

    /// Parse a canonical `datum/v2/<document-guid>/<feature-id>` reference string.
    ///
    /// Example: `DatumReference::parse("datum/v2/11111111-2222-3333-4444-555555555555/1")?`.
    pub fn parse(raw: &str) -> Result<Self, String> {
        let rest = raw
            .strip_prefix(DATUM_REF_V2_PREFIX)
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
        let id = id_text.parse::<u64>().map_err(|_| malformed(raw))?;
        if id == 0 || id_text != id.to_string() {
            return Err(malformed(raw));
        }
        Ok(Self {
            document,
            feature: DatumFeatureId(id),
        })
    }

    /// Parse a datum reference and verify it belongs to `expected_document`.
    ///
    /// Unqualified `datum/v1/<id>` references are rejected because their owning document
    /// cannot be proved across mutation boundaries (#3983).
    ///
    /// Example: `DatumReference::parse_for_document(raw, active_guid)?`.
    pub fn parse_for_document(
        raw: &str,
        expected_document: DocumentGuid,
    ) -> Result<DatumFeatureId, String> {
        if raw.starts_with("datum/v1/") {
            return Err(format!(
                "datum reference {raw:?}: unqualified datum/v1 reference rejected; expected {DATUM_REF_V2_PREFIX}{expected_document}/<positive canonical u64 feature ID>"
            ));
        }
        let parsed = Self::parse(raw)?;
        if parsed.document != expected_document {
            return Err(format!(
                "datum reference {raw:?}: belongs to document {}, expected active document {expected_document}",
                parsed.document
            ));
        }
        Ok(parsed.feature)
    }

    /// Parse a GUI-internal browser plane pick reference (`datum/v2/<guid>/<id>` or legacy `datum/v1/<id>`).
    ///
    /// Example: `DatumReference::parse_browser_feature_id("datum/v2/11111111-2222-3333-4444-555555555555/7")`.
    pub fn parse_browser_feature_id(raw: &str) -> Option<DatumFeatureId> {
        let trimmed = raw.trim();
        if let Ok(parsed) = Self::parse(trimmed) {
            return Some(parsed.feature);
        }
        let raw_id = trimmed.strip_prefix("datum/v1/")?;
        let id = raw_id.parse::<u64>().ok()?;
        (id != 0 && raw_id == id.to_string()).then_some(DatumFeatureId(id))
    }

    /// Return the owning document GUID; example: `reference.document()`.
    pub const fn document(self) -> DocumentGuid {
        self.document
    }

    /// Return the document-local datum feature ID; example: `reference.feature()`.
    pub const fn feature(self) -> DatumFeatureId {
        self.feature
    }
}

impl fmt::Display for DatumReference {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            formatter,
            "{DATUM_REF_V2_PREFIX}{}/{}",
            self.document, self.feature.0
        )
    }
}

fn malformed(raw: &str) -> String {
    format!(
        "datum reference {raw:?}: expected {DATUM_REF_V2_PREFIX}<canonical document GUID>/<positive canonical u64 feature ID> in the active document"
    )
}
