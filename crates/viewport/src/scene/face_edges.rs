// SPDX-License-Identifier: GPL-2.0-only
//! The edges of the solid faces, for the picture only (#4423).
//!
//! The scene has triangles and no curves. A side that only one triangle of a face uses is a part
//! of an edge of that face. The two triangles at the seam of a closed face use the same side,
//! thus the seam does not show.

use crate::ViewportTriangle;
use std::collections::HashSet;

type Corner = [u32; 3];
type Side = [Corner; 2];

/// The sides of the triangles that are edges of a face; two faces give a common edge one time.
pub(crate) fn face_edges(triangles: &[ViewportTriangle]) -> Vec<[[f32; 3]; 2]> {
    let mut edges: Vec<Side> = Vec::new();
    let mut known: HashSet<Side> = HashSet::new();
    let mut sides: Vec<Side> = Vec::new();
    for face in triangles.chunk_by(|a, b| a.face_index == b.face_index) {
        sides.clear();
        sides.extend(face.iter().flat_map(triangle_sides));
        keep_single(&mut sides);
        edges.extend(sides.iter().filter(|side| known.insert(**side)));
    }
    let point = |corner: Corner| corner.map(f32::from_bits);
    edges.into_iter().map(|side| side.map(point)).collect()
}

/// Keep the sides that occur one time. A mesh feature has a face for each triangle, and a sort for
/// each one of a million faces was the largest part of the upload (#4405).
fn keep_single(sides: &mut Vec<Side>) {
    if let [a, b, c] = sides[..]
        && a != b
        && b != c
        && c != a
    {
        return;
    }
    sides.sort_unstable();
    let single = sides.chunk_by(|a, b| a == b).filter(|uses| uses.len() == 1);
    *sides = single.map(|uses| uses[0]).collect();
}

fn triangle_sides(triangle: &ViewportTriangle) -> [Side; 3] {
    // Zero has two bit patterns, and both are the same position.
    let [a, b, c] = triangle
        .positions
        .map(|corner| corner.map(|value| (value + 0.).to_bits()));
    [[a, b], [b, c], [c, a]].map(|[start, end]| [start.min(end), start.max(end)])
}
