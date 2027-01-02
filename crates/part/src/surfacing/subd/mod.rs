// SPDX-License-Identifier: GPL-2.0-only
//! Subdivision (SubD / Catmull-Clark) control cages
//! and exact SubD-to-NURBS bicubic B-spline conversion (Milestone M49 P4, #4257).

mod align_curve;
mod align_surface;
mod bevel;
mod bevel_corners;
mod borders;
mod bridge;
mod bridge_rails;
pub mod cage;
#[cfg(test)]
mod cage_checks_tests;
pub mod catmull_clark;
mod chains;
mod cut;
mod divide_faces;
mod edge_match;
mod edge_match_part;
mod edge_samples;
mod extrude;
mod extrude_edges;
mod fill_hole;
mod flatten;
mod grid_spacing;
mod insert_edge;
mod join_borders;
mod keep_surface;
mod mirror;
mod part_lines;
mod patch_points;
mod picked_row;
mod pieces;
mod planarize_edges;
pub mod primitives_ext;
mod round_primitives;
mod smooth;
mod split;
mod symmetry_seam;
mod thicken;
pub(crate) mod to_nurbs;
mod uniform;
mod weld;

#[cfg(test)]
mod patch_points_tests;
#[cfg(test)]
mod revolve_sweep_tests;
#[cfg(test)]
mod tests;

pub use align_curve::{CurveAlignment, CurveDistribution, CurveProjection};
pub use align_surface::{SurfaceAlignment, SurfaceContact, SurfaceProjection};
pub use bevel::{BevelWidth, EdgeBevel};
pub(crate) use bridge::BridgePath;
pub(crate) use bridge_rails::BridgeShape;
pub use cage::SubdCage;
pub use catmull_clark::catmull_clark_subdivide;
pub(crate) use cut::EdgePlace;
pub use divide_faces::FaceDivision;
pub use extrude::CageExtrusion;
pub use fill_hole::HoleFill;
pub(crate) use grid_spacing::spaced_cage;
pub use insert_edge::EdgeInsertion;
pub(crate) use join_borders::BorderStrip;
pub(crate) use mirror::MirrorPlane;
pub use picked_row::AlignedPart;
pub use planarize_edges::EdgePlane;
pub use primitives_ext::{CageSweep, subd_revolve_sweep, subd_sphere_cage, subd_torus_cage};
pub(crate) use round_primitives::{
    subd_cylinder_cage, subd_round_sphere_cage, subd_round_torus_cage,
};
pub use smooth::CageSmoothing;
pub use thicken::ThickenBorder;
pub use to_nurbs::subd_to_nurbs_patches;
pub use weld::VertexWeld;

use super::primary_surfaces::PrimarySurfaceError;
use std::fmt;

/// Error returned by SubD cage construction, subdivision, and NURBS export.
#[derive(Clone, Debug, PartialEq)]
pub enum SubdError {
    InvalidCage(String),
    InvalidSharpness { sharpness: f64 },
    NotAQuad { face: usize, corners: usize },
    NoPatches,
    SurfaceError(PrimarySurfaceError),
}

impl fmt::Display for SubdError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidCage(msg) => write!(f, "invalid SubD cage: {msg}"),
            Self::InvalidSharpness { sharpness } => write!(
                f,
                "SubD crease sharpness {sharpness} out of valid range [0.0, 1.0]"
            ),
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
