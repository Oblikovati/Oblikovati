// SPDX-License-Identifier: GPL-2.0-only
//! Advanced surfacing deformation rigs (3D FFD lattice and global space deformers)
//! (Milestone M49 P4, #4259).

pub mod lattice;
pub mod space_deform;

#[cfg(test)]
mod tests;

pub use lattice::LatticeFfdBox;
pub use space_deform::{SpaceDeformer, apply_space_deformer_to_surface};

use super::primary_surfaces::PrimarySurfaceError;
use std::fmt;

/// Error returned by deformation rigs.
#[derive(Clone, Debug, PartialEq)]
pub enum DeformError {
    InvalidInput(String),
    IndexOutOfBounds {
        index: (usize, usize, usize),
        order: (usize, usize, usize),
    },
    SurfaceError(PrimarySurfaceError),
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
            Self::SurfaceError(err) => write!(f, "surface construction error: {err}"),
        }
    }
}

impl std::error::Error for DeformError {}

impl From<PrimarySurfaceError> for DeformError {
    fn from(err: PrimarySurfaceError) -> Self {
        Self::SurfaceError(err)
    }
}
