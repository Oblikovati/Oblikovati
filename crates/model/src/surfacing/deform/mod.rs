// SPDX-License-Identifier: GPL-2.0-only
//! Advanced surfacing deformation rigs (3D FFD lattice, global space deformers),
//! 3D paint/markup layers, and deterministic parametric surfacing script pipelines
//! (Milestone M49 P4, #4259).

pub mod lattice;
pub mod markup_script;
pub mod space_deform;

#[cfg(test)]
mod tests;

pub use lattice::LatticeFfdBox;
pub use markup_script::{MarkupLayer, MarkupStroke, SurfacingScriptPipeline, SurfacingScriptStep};
pub use space_deform::{
    SpaceDeformer, apply_space_deformer_to_curve, apply_space_deformer_to_point,
    apply_space_deformer_to_surface,
};

use super::primary_surfaces::PrimarySurfaceError;
use std::fmt;

/// Error returned by deformation rigs, markup layers, and surfacing script evaluation.
#[derive(Clone, Debug, PartialEq)]
pub enum DeformError {
    InvalidInput(String),
    IndexOutOfBounds {
        index: (usize, usize, usize),
        order: (usize, usize, usize),
    },
    MissingInput(String),
    DuplicateId(String),
    Serialization(String),
    SurfaceError(PrimarySurfaceError),
    BlendError(String),
}

impl fmt::Display for DeformError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidInput(msg) => write!(f, "invalid deformation input: {msg}"),
            Self::IndexOutOfBounds { index, order } => write!(
                f,
                "lattice index ({}, {}, {}) out of bounds for order ({}, {}, {})",
                index.0, index.1, index.2, order.0, order.1, order.2
            ),
            Self::MissingInput(name) => write!(f, "script step input surface '{name}' not found"),
            Self::DuplicateId(id) => write!(f, "duplicate markup stroke id '{id}'"),
            Self::Serialization(msg) => write!(f, "JSON serialization error: {msg}"),
            Self::SurfaceError(err) => write!(f, "surface construction error: {err}"),
            Self::BlendError(msg) => write!(f, "blend surface error: {msg}"),
        }
    }
}

impl std::error::Error for DeformError {}

impl From<PrimarySurfaceError> for DeformError {
    fn from(err: PrimarySurfaceError) -> Self {
        Self::SurfaceError(err)
    }
}
