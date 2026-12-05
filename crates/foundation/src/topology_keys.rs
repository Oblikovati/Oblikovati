// SPDX-License-Identifier: GPL-2.0-only
//! Typed topology keys (`BodyKey`, `FaceKey`, `EdgeKey`, `VertexKey`, `ReferenceKey`)
//! and semantic provenance lineage records (ADR-0005, ADR-0021).

use crate::diagnostics::DomainError;
use serde::{Deserialize, Serialize};
use std::fmt;

macro_rules! define_topology_key {
    ($name:ident, $label:literal, $doc:literal) => {
        #[doc = $doc]
        #[derive(Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd, Serialize, Deserialize)]
        #[serde(transparent)]
        pub struct $name(String);

        impl $name {
            /// Validate and construct a non-empty topology key from wire text.
            pub fn parse(raw: impl AsRef<str>) -> Result<Self, DomainError> {
                let trimmed = raw.as_ref().trim();
                if trimmed.is_empty() || trimmed.chars().any(char::is_control) {
                    return Err(DomainError::invalid_key(
                        $label,
                        raw.as_ref(),
                        "a non-empty printable topology reference key",
                    ));
                }
                Ok(Self(trimmed.to_owned()))
            }

            /// Decode a key from raw UTF-8 wire bytes once at a system boundary.
            pub fn from_bytes(bytes: &[u8]) -> Result<Self, DomainError> {
                let text = std::str::from_utf8(bytes).map_err(|_| {
                    DomainError::invalid_key(
                        $label,
                        format!("{} non-UTF8 bytes", bytes.len()),
                        "valid UTF-8 topology key bytes",
                    )
                })?;
                Self::parse(text)
            }

            pub fn as_str(&self) -> &str {
                &self.0
            }

            pub fn as_bytes(&self) -> &[u8] {
                self.0.as_bytes()
            }
        }

        impl fmt::Display for $name {
            fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                f.write_str(&self.0)
            }
        }
    };
}

define_topology_key!(
    BodyKey,
    "BodyKey",
    "Persistent semantic reference key identifying a solid or surface body."
);
define_topology_key!(
    FaceKey,
    "FaceKey",
    "Persistent semantic reference key identifying a B-Rep face."
);
define_topology_key!(
    EdgeKey,
    "EdgeKey",
    "Persistent semantic reference key identifying a B-Rep edge."
);
define_topology_key!(
    VertexKey,
    "VertexKey",
    "Persistent semantic reference key identifying a B-Rep vertex."
);

/// Polymorphic semantic topology reference key decoded once at API boundaries.
#[derive(Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd, Serialize, Deserialize)]
pub enum ReferenceKey {
    Body(BodyKey),
    Face(FaceKey),
    Edge(EdgeKey),
    Vertex(VertexKey),
    Opaque(String),
}

impl ReferenceKey {
    /// Parse a wire reference key into its strongly typed topological kind when prefixed,
    /// preserving scheme-2 opaque keys without losing bytes.
    pub fn parse(raw: impl AsRef<str>) -> Result<Self, DomainError> {
        let trimmed = raw.as_ref().trim();
        if trimmed.is_empty() || trimmed.chars().any(char::is_control) {
            return Err(DomainError::invalid_key(
                "ReferenceKey",
                raw.as_ref(),
                "a non-empty printable reference key",
            ));
        }
        if let Some(rest) = trimmed.strip_prefix("body:") {
            return Ok(Self::Body(BodyKey::parse(rest)?));
        }
        if let Some(rest) = trimmed.strip_prefix("face:") {
            return Ok(Self::Face(FaceKey::parse(rest)?));
        }
        if let Some(rest) = trimmed.strip_prefix("edge:") {
            return Ok(Self::Edge(EdgeKey::parse(rest)?));
        }
        if let Some(rest) = trimmed.strip_prefix("vertex:") {
            return Ok(Self::Vertex(VertexKey::parse(rest)?));
        }
        Ok(Self::Opaque(trimmed.to_owned()))
    }

    pub fn as_str(&self) -> &str {
        match self {
            Self::Body(k) => k.as_str(),
            Self::Face(k) => k.as_str(),
            Self::Edge(k) => k.as_str(),
            Self::Vertex(k) => k.as_str(),
            Self::Opaque(s) => s.as_str(),
        }
    }
}

impl fmt::Display for ReferenceKey {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Body(k) => write!(f, "body:{k}"),
            Self::Face(k) => write!(f, "face:{k}"),
            Self::Edge(k) => write!(f, "edge:{k}"),
            Self::Vertex(k) => write!(f, "vertex:{k}"),
            Self::Opaque(s) => f.write_str(s),
        }
    }
}

/// Lineage relation connecting an evaluated output entity to its producing feature and parents.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub enum ProvenanceKind {
    Created,
    Modified,
    Split,
    Merged,
    Derived,
    Deleted,
}

/// Semantic provenance record tracked across feature evaluation and healing (ADR-0021).
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct ProvenanceRecord {
    pub entity: ReferenceKey,
    pub producer_feature: u64,
    pub kind: ProvenanceKind,
    pub parents: Vec<ReferenceKey>,
}

impl ProvenanceRecord {
    pub fn new(
        entity: ReferenceKey,
        producer_feature: u64,
        kind: ProvenanceKind,
        parents: Vec<ReferenceKey>,
    ) -> Self {
        Self {
            entity,
            producer_feature,
            kind,
            parents,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn topology_keys_validate_and_preserve_distinct_types() {
        let body = BodyKey::parse("b1").unwrap();
        let face = FaceKey::from_bytes(b"f1/cap").unwrap();
        let edge = EdgeKey::parse("e1").unwrap();
        let vertex = VertexKey::parse("v1").unwrap();
        assert_eq!(body.as_bytes(), b"b1");
        assert_eq!(face.as_str(), "f1/cap");
        assert_eq!(edge.to_string(), "e1");
        assert_eq!(vertex.as_str(), "v1");

        assert!(BodyKey::parse("   ").is_err());
        assert!(FaceKey::parse("bad\nkey").is_err());
        assert!(EdgeKey::from_bytes(&[0xff, 0xfe]).is_err());
    }

    #[test]
    fn reference_key_round_trips_typed_and_opaque_forms() {
        let cases = [
            ("body:b0", "b0"),
            ("face:f0", "f0"),
            ("edge:e0", "e0"),
            ("vertex:v0", "v0"),
            ("scheme2/extrude/1/cap", "scheme2/extrude/1/cap"),
        ];
        for (wire, inner) in cases {
            let parsed = ReferenceKey::parse(wire).unwrap();
            assert_eq!(parsed.as_str(), inner);
            assert_eq!(parsed.to_string(), wire);
        }
        assert!(ReferenceKey::parse("").is_err());
        assert!(ReferenceKey::parse("face:").is_err());

        let parent = ReferenceKey::parse("face:f0").unwrap();
        let child = ReferenceKey::parse("face:f1").unwrap();
        let rec = ProvenanceRecord::new(child.clone(), 3, ProvenanceKind::Split, vec![parent]);
        assert_eq!(rec.entity, child);
        assert_eq!(rec.producer_feature, 3);
    }
}
