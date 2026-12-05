// SPDX-License-Identifier: GPL-2.0-only
//! Structured domain errors and per-feature/entity health diagnostics.

use serde::{Deserialize, Serialize};
use std::{error::Error, fmt};

/// Structured domain failure carrying the offending value and expected shape.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub enum DomainError {
    InvalidId {
        kind: &'static str,
        value: String,
        expected: &'static str,
    },
    InvalidKey {
        kind: &'static str,
        value: String,
        expected: &'static str,
    },
    InvalidQuantity {
        operation: &'static str,
        detail: String,
    },
    InvalidUnit {
        unit: String,
        expected: &'static str,
    },
    NotFound {
        kind: &'static str,
        key: String,
    },
    Duplicate {
        kind: &'static str,
        key: String,
    },
    InvariantViolation {
        subject: &'static str,
        detail: String,
    },
    Codec {
        section: String,
        detail: String,
    },
    Io {
        path: String,
        detail: String,
    },
}

impl DomainError {
    pub fn invalid_id(
        kind: &'static str,
        value: impl Into<String>,
        expected: &'static str,
    ) -> Self {
        Self::InvalidId {
            kind,
            value: value.into(),
            expected,
        }
    }

    pub fn invalid_key(
        kind: &'static str,
        value: impl Into<String>,
        expected: &'static str,
    ) -> Self {
        Self::InvalidKey {
            kind,
            value: value.into(),
            expected,
        }
    }

    pub fn invariant(subject: &'static str, detail: impl Into<String>) -> Self {
        Self::InvariantViolation {
            subject,
            detail: detail.into(),
        }
    }

    pub fn codec(section: impl Into<String>, detail: impl Into<String>) -> Self {
        Self::Codec {
            section: section.into(),
            detail: detail.into(),
        }
    }
}

impl fmt::Display for DomainError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidId {
                kind,
                value,
                expected,
            } => write!(f, "{kind} {value:?}: expected {expected}"),
            Self::InvalidKey {
                kind,
                value,
                expected,
            } => write!(f, "{kind} {value:?}: expected {expected}"),
            Self::InvalidQuantity { operation, detail } => {
                write!(f, "quantity {operation}: {detail}")
            }
            Self::InvalidUnit { unit, expected } => {
                write!(f, "unit {unit:?}: expected {expected}")
            }
            Self::NotFound { kind, key } => {
                write!(f, "{kind} {key:?}: expected an existing item")
            }
            Self::Duplicate { kind, key } => {
                write!(f, "{kind} {key:?}: expected a unique identifier")
            }
            Self::InvariantViolation { subject, detail } => {
                write!(f, "invariant {subject}: {detail}")
            }
            Self::Codec { section, detail } => {
                write!(f, "codec section {section:?}: {detail}")
            }
            Self::Io { path, detail } => write!(f, "io {path:?}: {detail}"),
        }
    }
}

impl Error for DomainError {}

/// Severity level for structured modeling and validation diagnostics.
#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd, Serialize, Deserialize)]
pub enum DiagnosticSeverity {
    Info,
    Warning,
    Error,
}

/// Non-fatal or fatal diagnostic attached to a document operation or evaluation.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct Diagnostic {
    pub severity: DiagnosticSeverity,
    pub code: String,
    pub subject: String,
    pub message: String,
}

impl Diagnostic {
    pub fn new(
        severity: DiagnosticSeverity,
        code: impl Into<String>,
        subject: impl Into<String>,
        message: impl Into<String>,
    ) -> Self {
        Self {
            severity,
            code: code.into(),
            subject: subject.into(),
            message: message.into(),
        }
    }

    pub fn is_error(&self) -> bool {
        self.severity == DiagnosticSeverity::Error
    }
}

/// Named health defect recorded against a feature, sketch, or body entity.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct Defect {
    pub entity: String,
    pub code: String,
    pub message: String,
    pub quarantined_dependents: Vec<String>,
}

impl Defect {
    pub fn new(
        entity: impl Into<String>,
        code: impl Into<String>,
        message: impl Into<String>,
    ) -> Self {
        Self {
            entity: entity.into(),
            code: code.into(),
            message: message.into(),
            quarantined_dependents: Vec::new(),
        }
    }

    pub fn with_quarantined(mut self, dependents: Vec<String>) -> Self {
        self.quarantined_dependents = dependents;
        self
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn domain_error_display_names_offending_value_and_expected_shape() {
        let cases = [
            (
                DomainError::invalid_id("DocumentId", "0", "a positive integer"),
                "DocumentId \"0\": expected a positive integer",
            ),
            (
                DomainError::invalid_key("FaceKey", "", "a non-empty key"),
                "FaceKey \"\": expected a non-empty key",
            ),
            (
                DomainError::InvalidQuantity {
                    operation: "+",
                    detail: "Length vs Angle".into(),
                },
                "quantity +: Length vs Angle",
            ),
            (
                DomainError::InvalidUnit {
                    unit: "furlong".into(),
                    expected: "a registered unit",
                },
                "unit \"furlong\": expected a registered unit",
            ),
            (
                DomainError::NotFound {
                    kind: "Feature",
                    key: "42".into(),
                },
                "Feature \"42\": expected an existing item",
            ),
            (
                DomainError::Duplicate {
                    kind: "CommandId",
                    key: "Create.Extrude".into(),
                },
                "CommandId \"Create.Extrude\": expected a unique identifier",
            ),
            (
                DomainError::invariant("history", "empty stack"),
                "invariant history: empty stack",
            ),
            (
                DomainError::codec("parameters", "missing field"),
                "codec section \"parameters\": missing field",
            ),
            (
                DomainError::Io {
                    path: "part.opd".into(),
                    detail: "permission denied".into(),
                },
                "io \"part.opd\": permission denied",
            ),
        ];
        for (error, expected) in cases {
            assert_eq!(error.to_string(), expected);
        }
    }

    #[test]
    fn diagnostics_and_defects_preserve_severity_and_quarantine() {
        let info = Diagnostic::new(DiagnosticSeverity::Info, "D001", "Part1", "ok");
        let err = Diagnostic::new(DiagnosticSeverity::Error, "D002", "Fillet1", "too large");
        assert!(!info.is_error());
        assert!(err.is_error());
        assert!(info.severity < err.severity);

        let defect = Defect::new("Fillet1", "BLEND_FAIL", "radius exceeds face")
            .with_quarantined(vec!["Shell1".into()]);
        assert_eq!(defect.quarantined_dependents, vec!["Shell1"]);
    }
}
