// SPDX-License-Identifier: GPL-2.0-only
//! Subdivision (SubD / Catmull-Clark) control cages, direct topology editing,
//! and exact SubD-to-NURBS bicubic B-spline conversion (Milestone M49 P4, #4257).

pub mod cage;
pub mod catmull_clark;
pub mod ops;
pub mod ops_ext;
pub mod options;
mod patch_points;
pub mod primitives_ext;
mod to_nurbs;

#[cfg(test)]
mod ops_ext_tests;
#[cfg(test)]
mod patch_points_tests;
#[cfg(test)]
mod tests;

pub use cage::SubdCage;
pub use catmull_clark::catmull_clark_subdivide;
pub use ops::{
    subd_bridge_edge_loops, subd_bridge_faces, subd_delete_face, subd_extrude_face,
    subd_set_edge_crease,
};
pub use ops_ext::{
    SubdModelCheckReport, subd_bevel_edge, subd_check_model, subd_extract_faces, subd_fill_hole,
    subd_revolve, subd_sphere_cage, subd_thicken, subd_torus_cage,
};
pub use options::{
    SubdBridgeOptionWindowState, SubdBridgePickType, SubdExtrudeOptionWindowState,
    SubdExtrudePickType,
};
pub use to_nurbs::{SubdNurbsConversion, patches_to_brep_body, subd_to_nurbs_patches};

use super::primary_surfaces::PrimarySurfaceError;
use std::fmt;

/// Error returned by SubD cage construction, OBJ I/O, subdivision, topology ops, and NURBS export.
#[derive(Clone, Debug, PartialEq)]
pub enum SubdError {
    InvalidCage(String),
    InvalidObj { line: usize, message: String },
    InvalidFaceIndex { face_idx: usize, face_count: usize },
    InvalidEdge { v0: usize, v1: usize },
    InvalidSharpness { sharpness: f64 },
    IncompatibleBridge(String),
    NotAQuad { face: usize, corners: usize },
    NoPatches,
    SurfaceError(PrimarySurfaceError),
}

impl fmt::Display for SubdError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidCage(msg) => write!(f, "invalid SubD cage: {msg}"),
            Self::InvalidObj { line, message } => {
                write!(f, "invalid Wavefront OBJ at line {line}: {message}")
            }
            Self::InvalidFaceIndex {
                face_idx,
                face_count,
            } => write!(
                f,
                "SubD face index {face_idx} out of range (expected < {face_count})"
            ),
            Self::InvalidEdge { v0, v1 } => {
                write!(f, "SubD edge ({v0}, {v1}) does not exist in cage")
            }
            Self::InvalidSharpness { sharpness } => write!(
                f,
                "SubD crease sharpness {sharpness} out of valid range [0.0, 1.0]"
            ),
            Self::IncompatibleBridge(msg) => write!(f, "incompatible SubD bridge: {msg}"),
            Self::NotAQuad { face, corners } => write!(
                f,
                "SubD face {face} with {corners} corners: expected 4 corners, or one subdivision level before the conversion"
            ),
            Self::NoPatches => write!(f, "0 NURBS patches: expected at least one"),
            Self::SurfaceError(err) => write!(f, "SubD-to-NURBS surface error: {err}"),
        }
    }
}

impl std::error::Error for SubdError {}

impl From<PrimarySurfaceError> for SubdError {
    fn from(err: PrimarySurfaceError) -> Self {
        Self::SurfaceError(err)
    }
}

/// Canonical undirected edge key with `min(a, b) <= max(a, b)`.
///
/// Example: `assert_eq!(canonical_edge(5, 2), (2, 5));`
pub fn canonical_edge(a: usize, b: usize) -> (usize, usize) {
    if a <= b { (a, b) } else { (b, a) }
}
