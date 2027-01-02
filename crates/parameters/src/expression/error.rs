// SPDX-License-Identifier: GPL-2.0-only

use oblikovati_foundation::{Quantity, QuantityError};
use std::fmt;

/// Positioned syntax or evaluation failure, ready for parameter health reporting.
#[derive(Clone, Debug, PartialEq)]
pub enum ExpressionError {
    InputContext {
        found: String,
        expected: &'static str,
    },
    Syntax {
        position: usize,
        found: String,
        expected: &'static str,
    },
    Reference {
        name: String,
        expected: &'static str,
    },
    Function {
        name: String,
        found: String,
        expected: &'static str,
    },
    Arithmetic(QuantityError),
    NonFinite {
        source: String,
        value: Quantity,
    },
}

impl fmt::Display for ExpressionError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InputContext { found, expected } => {
                write!(f, "scalar expression context {found}: expected {expected}")
            }
            Self::Reference { name, expected } => {
                write!(f, "reference {name:?}: expected {expected}")
            }
            Self::Arithmetic(error) => error.fmt(f),
            _ => self.fmt_detail(f),
        }
    }
}

impl ExpressionError {
    fn fmt_detail(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Syntax {
                position,
                found,
                expected,
            } => write!(
                f,
                "expression at byte {position}: found {found:?}; expected {expected}"
            ),
            Self::Function {
                name,
                found,
                expected,
            } => write!(f, "function {name:?}: found {found}; expected {expected}"),
            Self::NonFinite { source, value } => fmt_non_finite(f, source, *value),
            _ => unreachable!("handled in Display::fmt"),
        }
    }
}

fn fmt_non_finite(f: &mut fmt::Formatter<'_>, source: &str, value: Quantity) -> fmt::Result {
    write!(
        f,
        "expression {source:?} produced {value:?}: expected a finite numeric result"
    )
}

impl std::error::Error for ExpressionError {}

impl From<QuantityError> for ExpressionError {
    fn from(error: QuantityError) -> Self {
        Self::Arithmetic(error)
    }
}
