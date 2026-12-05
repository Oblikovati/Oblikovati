// SPDX-License-Identifier: GPL-2.0-only
//! Structured diagnostics, defects, and domain errors carrying offending values.

use crate::{allocation::RecipeIdError, guid::DocumentGuidError, quantity::QuantityError};
use serde::{Deserialize, Serialize};
use std::{error::Error, fmt};

/// Severity of an application or evaluation diagnostic.
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd, Serialize, Deserialize)]
pub enum Severity {
    Info,
    Warning,
    Error,
}

/// Structured defect pointing at a specific domain entity and expectation.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct Defect {
    pub code: String,
    pub entity: String,
    pub offending: String,
    pub expected: String,
}

impl Defect {
    /// Construct a defect naming code, entity, offending value, and expected shape.
    pub fn new(
        code: impl Into<String>,
        entity: impl Into<String>,
        offending: impl Into<String>,
        expected: impl Into<String>,
    ) -> Self {
        Self {
            code: code.into(),
            entity: entity.into(),
            offending: offending.into(),
            expected: expected.into(),
        }
    }
}

/// Diagnostic message emitted during validation, evaluation, or persistence.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct Diagnostic {
    pub severity: Severity,
    pub code: String,
    pub message: String,
    pub defect: Option<Defect>,
}

impl Diagnostic {
    /// Construct a diagnostic with severity, code, and human-readable message.
    pub fn new(severity: Severity, code: impl Into<String>, message: impl Into<String>) -> Self {
        Self {
            severity,
            code: code.into(),
            message: message.into(),
            defect: None,
        }
    }

    /// Attach a structured [`Defect`] to this diagnostic.
    pub fn with_defect(mut self, defect: Defect) -> Self {
        self.defect = Some(defect);
        self
    }
}

/// Structured domain error shared across Oblikovati Bounded Contexts.
#[derive(Clone, Debug, PartialEq)]
pub enum DomainError {
    InvalidId {
        kind: &'static str,
        value: u64,
        expected: &'static str,
    },
    EmptyKey {
        kind: &'static str,
    },
    InvalidHexKey {
        kind: &'static str,
        input: String,
        expected: &'static str,
    },
    InvalidDocumentKind {
        wire_value: u32,
    },
    InvalidGuid(DocumentGuidError),
    RecipeAllocation(RecipeIdError),
    Quantity(QuantityError),
    History {
        operation: &'static str,
        detail: String,
    },
    Validation {
        subject: String,
        expected: String,
    },
    Codec {
        section: String,
        detail: String,
    },
}

impl fmt::Display for DomainError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidId {
                kind,
                value,
                expected,
            } => {
                write!(f, "{kind} {value}: expected {expected}")
            }
            Self::EmptyKey { kind } => write!(f, "{kind}: expected non-empty key bytes"),
            Self::InvalidHexKey {
                kind,
                input,
                expected,
            } => {
                write!(f, "{kind} {input:?}: expected {expected}")
            }
            Self::InvalidDocumentKind { wire_value } => {
                write!(f, "documentType {wire_value}: expected 1..=4")
            }
            other => fmt_nested_error(other, f),
        }
    }
}

fn fmt_nested_error(err: &DomainError, f: &mut fmt::Formatter<'_>) -> fmt::Result {
    match err {
        DomainError::InvalidGuid(e) => fmt::Display::fmt(e, f),
        DomainError::RecipeAllocation(e) => fmt::Display::fmt(e, f),
        DomainError::Quantity(e) => fmt::Display::fmt(e, f),
        DomainError::History { operation, detail } => write!(f, "history {operation}: {detail}"),
        DomainError::Validation { subject, expected } => {
            write!(f, "{subject}: expected {expected}")
        }
        DomainError::Codec { section, detail } => write!(f, "codec {section}: {detail}"),
        _ => Ok(()),
    }
}

impl Error for DomainError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::InvalidGuid(err) => Some(err),
            Self::RecipeAllocation(err) => Some(err),
            Self::Quantity(err) => Some(err),
            _ => None,
        }
    }
}

impl From<DocumentGuidError> for DomainError {
    fn from(value: DocumentGuidError) -> Self {
        Self::InvalidGuid(value)
    }
}

impl From<RecipeIdError> for DomainError {
    fn from(value: RecipeIdError) -> Self {
        Self::RecipeAllocation(value)
    }
}

impl From<QuantityError> for DomainError {
    fn from(value: QuantityError) -> Self {
        Self::Quantity(value)
    }
}
