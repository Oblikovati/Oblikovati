// SPDX-License-Identifier: GPL-2.0-only
//! Typed domain errors owned by the `oblikovati-sketch` bounded context.

use oblikovati_foundation::DomainError;
use oblikovati_parameters::ParameterError;
use oblikovati_solve::nonlinear::SolveError;
use oblikovati_storage::PackageCodecError;
use std::{error::Error, fmt};

/// Errors produced while validating, solving, persisting, or evaluating sketches.
#[derive(Clone, Debug, PartialEq)]
pub enum SketchError {
    Definition(String),
    Solver(SolveError),
    Parameter(ParameterError<u64>),
    Kernel(String),
    Codec(PackageCodecError),
    InvalidReference(String),
}

impl SketchError {
    /// Convert a sketch failure into a cross-context [`DomainError`].
    pub fn into_domain_error(self) -> DomainError {
        DomainError::Validation {
            subject: "oblikovati-sketch".into(),
            expected: self.to_string(),
        }
    }
}

impl fmt::Display for SketchError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Definition(message) => message.fmt(f),
            Self::Solver(cause) => write!(f, "sketch solver failure: {cause}"),
            Self::Parameter(cause) => write!(f, "sketch parameter failure: {cause}"),
            Self::Kernel(message) => write!(f, "sketch kernel failure: {message}"),
            Self::Codec(cause) => write!(f, "sketch codec failure: {cause}"),
            Self::InvalidReference(message) => write!(f, "sketch reference failure: {message}"),
        }
    }
}

impl Error for SketchError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::Solver(cause) => Some(cause),
            Self::Parameter(cause) => Some(cause),
            Self::Codec(cause) => Some(cause),
            Self::Definition(_) | Self::Kernel(_) | Self::InvalidReference(_) => None,
        }
    }
}

impl From<SolveError> for SketchError {
    fn from(cause: SolveError) -> Self {
        Self::Solver(cause)
    }
}

impl From<ParameterError<u64>> for SketchError {
    fn from(cause: ParameterError<u64>) -> Self {
        Self::Parameter(cause)
    }
}

impl From<PackageCodecError> for SketchError {
    fn from(cause: PackageCodecError) -> Self {
        Self::Codec(cause)
    }
}
