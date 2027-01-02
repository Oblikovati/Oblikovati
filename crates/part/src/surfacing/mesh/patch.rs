// SPDX-License-Identifier: GPL-2.0-only
//! Mesh Patch: a fill of the holes with a limit for the size of its triangles (#4405).
use super::{
    MeshError, PatchShape, TriangleMesh, border_loops, repair::fill_holes_with_edges,
    stitch_borders,
};

/// Close the holes of `mesh`. Gaps of at most `tolerance` cm in the border close first, and no edge
/// in a patch is longer than about `longest` cm.
///
/// Example: `let closed = patched_holes(&mesh, 1.0, 0.05)?;`
pub(crate) fn patched_holes(
    mesh: &TriangleMesh,
    longest: f64,
    tolerance: f64,
) -> Result<TriangleMesh, MeshError> {
    check_size("max edge length", longest)?;
    check_size("stitch tolerance", tolerance)?;
    // A mesh without a small gap has nothing to stitch.
    let stitched = stitch_borders(mesh, tolerance).unwrap_or_else(|_| mesh.clone());
    if border_loops(&stitched)?.is_empty() {
        return match stitched == *mesh {
            true => Err(MeshError::InvalidParameter("Mesh has no holes".into())),
            false => Ok(stitched),
        };
    }
    filled_holes(&stitched, longest)
}

fn check_size(name: &str, size: f64) -> Result<(), MeshError> {
    if size.is_finite() && size > 0.0 {
        return Ok(());
    }
    Err(MeshError::InvalidParameter(format!(
        "mesh patch: {name} {size} cm, expected more than 0"
    )))
}

fn filled_holes(mesh: &TriangleMesh, longest: f64) -> Result<TriangleMesh, MeshError> {
    let filled = fill_holes_with_edges(mesh, usize::MAX, PatchShape::Faired, longest)?;
    match filled.holes_filled {
        0 => Err(MeshError::InvalidParameter(format!(
            "Mesh has no holes: {}",
            filled.holes_refused.join("; ")
        ))),
        _ => Ok(filled.mesh),
    }
}

#[cfg(test)]
#[path = "patch_tests.rs"]
mod tests;
