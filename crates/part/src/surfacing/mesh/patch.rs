// SPDX-License-Identifier: GPL-2.0-only
//! Mesh Patch: a fill of the holes with a limit for the size of its triangles (#4405).
use super::{
    MeshError, PatchShape, TriangleMesh, border_loops, joins::stitch_loops,
    repair::fill_chosen_holes,
};
use std::collections::BTreeSet;

/// Close the holes of `mesh` with the numbers `borders`, or all holes without a number. The numbers
/// are those of [`border_loops`]. Gaps of at most `tolerance` cm in these borders close first, and no
/// edge in a patch is longer than about `longest` cm.
///
/// Example: `let closed = patched_holes(&mesh, (1.0, 0.05), &[])?;`
pub(crate) fn patched_holes(
    mesh: &TriangleMesh,
    (longest, tolerance): (f64, f64),
    borders: &[usize],
) -> Result<TriangleMesh, MeshError> {
    check_size("max edge length", longest)?;
    check_size("stitch tolerance", tolerance)?;
    let chosen = chosen_loops(mesh, borders)?;
    // A mesh without a small gap has nothing to stitch.
    let stitched = stitch_loops(mesh, &chosen, tolerance).unwrap_or_else(|_| mesh.clone());
    if border_loops(&stitched)?.is_empty() {
        return match stitched == *mesh {
            true => Err(MeshError::InvalidParameter("Mesh has no holes".into())),
            false => Ok(stitched),
        };
    }
    // The stitch keeps the numbers of the vertices, but it can divide a border.
    let places = chosen.into_iter().flatten().collect();
    filled_holes(&stitched, longest, (&places, !borders.is_empty()))
}

/// The borders with these numbers, or all of them.
fn chosen_loops(mesh: &TriangleMesh, borders: &[usize]) -> Result<Vec<Vec<usize>>, MeshError> {
    let loops = border_loops(mesh)?;
    if borders.is_empty() {
        return Ok(loops);
    }
    let border = |at: &usize| {
        loops.get(*at).cloned().ok_or_else(|| {
            let count = loops.len();
            MeshError::InvalidParameter(format!(
                "mesh patch: borders {at}, expected a number less than {count}"
            ))
        })
    };
    borders.iter().map(border).collect()
}

fn check_size(name: &str, size: f64) -> Result<(), MeshError> {
    if size.is_finite() && size > 0.0 {
        return Ok(());
    }
    Err(MeshError::InvalidParameter(format!(
        "mesh patch: {name} {size} cm, expected more than 0"
    )))
}

/// Fill the holes at the vertices `places`. When the user selected them, each one must close.
fn filled_holes(
    mesh: &TriangleMesh,
    longest: f64,
    (places, needs_all): (&BTreeSet<usize>, bool),
) -> Result<TriangleMesh, MeshError> {
    let is_chosen = |border: &[usize]| border.iter().any(|at| places.contains(at));
    let filled = fill_chosen_holes(mesh, (PatchShape::Faired, longest), is_chosen)?;
    let (count, reasons) = (filled.holes_filled, filled.holes_refused);
    match count == 0 || (needs_all && !reasons.is_empty()) {
        true => Err(MeshError::InvalidParameter(format!(
            "Mesh has no holes: {}",
            reasons.join("; ")
        ))),
        false => Ok(filled.mesh),
    }
}

#[cfg(test)]
#[path = "patch_tests.rs"]
mod tests;
