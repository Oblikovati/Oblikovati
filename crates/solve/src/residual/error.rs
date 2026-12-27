// SPDX-License-Identifier: GPL-2.0-only
use crate::ad::DerivativeError;
use std::{error::Error, fmt};

/// A source can refuse a geometric domain or propagate checked derivative arithmetic.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ResidualError {
    Domain(String),
    Derivative(DerivativeError),
}
impl From<DerivativeError> for ResidualError {
    fn from(error: DerivativeError) -> Self {
        Self::Derivative(error)
    }
}
impl fmt::Display for ResidualError {
    fn fmt(&self, output: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Domain(reason) => reason.fmt(output),
            Self::Derivative(error) => error.fmt(output),
        }
    }
}
impl Error for ResidualError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::Domain(_) => None,
            Self::Derivative(error) => Some(error),
        }
    }
}

/// Failed block/row coordinates and expected shape; no partial evaluation is returned.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum EvaluationError {
    Input(DerivativeError),
    Variable {
        block: usize,
        local: usize,
        global: usize,
        count: usize,
    },
    Source {
        block: usize,
        cause: ResidualError,
    },
    Rows {
        block: usize,
        expected: usize,
        actual: usize,
    },
    Columns {
        block: usize,
        row: usize,
        expected: usize,
        actual: usize,
    },
}
impl fmt::Display for EvaluationError {
    fn fmt(&self, output: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Input(error) => write!(output, "solver input: {error}"),
            Self::Source { block, cause } => write!(output, "residual block {block}: {cause}"),
            Self::Columns {
                block,
                row,
                expected,
                actual,
            } => fmt_columns(output, *block, *row, *expected, *actual),
            _ => fmt_shape_error(self, output),
        }
    }
}

fn fmt_shape_error(error: &EvaluationError, output: &mut fmt::Formatter<'_>) -> fmt::Result {
    match error {
        EvaluationError::Variable {
            block,
            local,
            global,
            count,
        } => fmt_variable(output, *block, *local, *global, *count),
        EvaluationError::Rows {
            block,
            expected,
            actual,
        } => fmt_rows(output, *block, *expected, *actual),
        _ => Ok(()),
    }
}

fn fmt_variable(
    output: &mut fmt::Formatter<'_>,
    block: usize,
    local: usize,
    global: usize,
    count: usize,
) -> fmt::Result {
    write!(
        output,
        "residual block {block} local variable {local} maps to {global}: expected global index below {count}"
    )
}

fn fmt_rows(
    output: &mut fmt::Formatter<'_>,
    block: usize,
    expected: usize,
    actual: usize,
) -> fmt::Result {
    write!(
        output,
        "residual block {block} returned {actual} equations: expected {expected}"
    )
}

fn fmt_columns(
    output: &mut fmt::Formatter<'_>,
    block: usize,
    row: usize,
    expected: usize,
    actual: usize,
) -> fmt::Result {
    write!(
        output,
        "residual block {block} row {row} returned {actual} partials: expected {expected} global columns or a constant"
    )
}
impl Error for EvaluationError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::Input(error) => Some(error),
            Self::Source { cause, .. } => Some(cause),
            _ => None,
        }
    }
}
