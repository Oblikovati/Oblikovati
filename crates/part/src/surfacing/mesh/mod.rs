// SPDX-License-Identifier: GPL-2.0-only
//! Hybrid triangle mesh processing, OBJ I/O, scan repair, smoothing, decimation,
//! and Mesh-to-NURBS surface fitting (Milestone M49 P4, #4258).

mod align;
mod border_run;
mod bridge;
mod crossings;
mod cut;
mod decimate_border;
mod decimate_flat;
mod decimate_large;
mod defects;
pub mod fit_nurbs;
mod hole_patch;
mod hole_refine;
mod intersection;
pub mod io;
mod joins;
mod mend;
mod nearest;
mod offset_shell;
pub mod ops_ext;
mod patch;
mod project;
mod project_normal;
mod quadric;
mod region;
pub mod repair;
mod repair_helpers;
mod section;
mod shells;
mod smooth;
#[cfg(test)]
pub(crate) mod test_sheets;
mod thin_plate;

#[cfg(test)]
mod ops_ext_tests;
#[cfg(test)]
mod tests;

pub use align::MeshPosition;
pub(crate) use align::{aligned_mesh, target_deviation};
pub(crate) use border_run::border_run;
pub use bridge::MeshBridge;
pub(crate) use bridge::{bridged_mesh, vertices_at_places};
pub(crate) use crossings::crossing_places;
pub(crate) use cut::cut_mesh;
pub(crate) use defects::{MeshDefects, defect_places};
pub use fit_nurbs::fit_nurbs_patch_to_points;
pub(crate) use hole_patch::PatchShape;
pub(crate) use intersection::mesh_intersection;
pub use io::TriangleMesh;
pub(crate) use joins::{border_loops, joined_meshes, stitch_borders};
pub(crate) use mend::mended_mesh;
pub(crate) use nearest::{mesh_deviation, vertex_gaps};
pub use offset_shell::mesh_offset_shell;
pub use ops_ext::mesh_offset;
pub(crate) use patch::patched_holes;
pub(crate) use project::{Rays, curve_path, projected_along};
pub(crate) use project_normal::projected_normal;
pub(crate) use quadric::reduced_within;
pub(crate) use region::{MeshRegion, RegionReach, RegionStep, divided_mesh, region_triangles};
pub(crate) use repair::fill_boundary_holes;
pub use repair::{
    HoleFillReport, decimate_mesh_shortest_edge, taubin_smooth_mesh, weld_duplicate_vertices,
};

pub(crate) use shells::{nearest_shell, reversed_shells, shell_numbers};
pub(crate) use smooth::{SmoothLimits, greatest_travel, smoothed_mesh};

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
