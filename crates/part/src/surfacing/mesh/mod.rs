// SPDX-License-Identifier: GPL-2.0-only
//! Hybrid triangle mesh processing, OBJ/XYZ I/O, scan repair, smoothing, decimation,
//! planar slicing, and Mesh-to-NURBS surface fitting (Milestone M49 P4, #4258).

pub mod cloud_to_mesh;
mod decimate_large;
pub mod fit_nurbs;
pub mod io;
pub mod ops_ext;
pub mod options;
pub mod repair;
mod repair_helpers;

#[cfg(test)]
mod ops_ext_tests;
#[cfg(test)]
mod tests;

pub use cloud_to_mesh::{
    CloudToMeshOptions, EstimatedCloudTolerances, estimate_cloud_tolerances,
    estimate_cloud_tolerances_from_spacing, triangulate_point_cloud,
};

pub use fit_nurbs::{MeshFitReport, fit_nurbs_patch_to_points};
pub use io::{PointCloud3D, TriangleMesh};
pub use ops_ext::{
    mesh_collar, mesh_cut_with_plane, mesh_extract_boundaries, mesh_offset,
    mesh_reverse_orientation, mesh_stitch,
};
pub use options::{
    MeshHoleFillOptionWindowState, MeshHoleFillQuality, MeshReduceMode,
    MeshReduceOptionWindowState, MeshSmoothOptionWindowState, MeshSmoothSelectionMode,
};
pub use repair::{
    HoleFillReport, decimate_mesh_shortest_edge, fill_planar_boundary_holes,
    fill_planar_boundary_holes_with_max_size, remove_degenerate_triangles, slice_mesh_with_plane,
    taubin_smooth_mesh, weld_duplicate_vertices,
};

use super::primary_surfaces::PrimarySurfaceError;
use std::fmt;

/// Error returned by triangle mesh / point-cloud I/O, repair, slicing, and NURBS fitting.
#[derive(Clone, Debug, PartialEq)]
pub enum MeshError {
    InvalidMesh(String),
    InvalidObj { line: usize, message: String },
    InvalidXyz { line: usize, message: String },
    InvalidParameter(String),
    SingularFit(String),
    SurfaceError(PrimarySurfaceError),
}

impl fmt::Display for MeshError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidMesh(msg) => write!(f, "invalid triangle mesh: {msg}"),
            Self::InvalidObj { line, message } => {
                write!(f, "invalid Wavefront OBJ at line {line}: {message}")
            }
            Self::InvalidXyz { line, message } => {
                write!(f, "invalid XYZ point cloud at line {line}: {message}")
            }
            Self::InvalidParameter(msg) => write!(f, "invalid mesh parameter: {msg}"),
            Self::SingularFit(msg) => write!(f, "singular NURBS surface fit: {msg}"),
            Self::SurfaceError(err) => write!(f, "mesh-to-NURBS surface error: {err}"),
        }
    }
}

impl std::error::Error for MeshError {}

impl From<PrimarySurfaceError> for MeshError {
    fn from(err: PrimarySurfaceError) -> Self {
        Self::SurfaceError(err)
    }
}

/// Canonical undirected edge key with `min(a, b) <= max(a, b)`.
pub(crate) fn canonical_edge(a: usize, b: usize) -> (usize, usize) {
    if a <= b { (a, b) } else { (b, a) }
}
