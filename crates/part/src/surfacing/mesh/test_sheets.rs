// SPDX-License-Identifier: GPL-2.0-only
//! Meshes for the tests of the mesh tools (#4405).
use super::TriangleMesh;

/// A sheet of 10 x 10 cm with `cells` cells along each side, and a height for each place. The places
/// along Y are next to each other.
///
/// Example: `let waves = sheet(40, |x, _| x.sin());`
pub(crate) fn sheet(cells: usize, height: impl Fn(f64, f64) -> f64) -> TriangleMesh {
    let count = cells + 1;
    let at = |step: usize| 10.0 * step as f64 / cells as f64;
    let places = (0..count * count).map(|index| (at(index / count), at(index % count)));
    let cells = (0..cells * cells).map(|index| (index / cells) * count + index % cells);
    let triangles = cells.flat_map(|a| [[a, a + count, a + count + 1], [a, a + count + 1, a + 1]]);
    TriangleMesh {
        vertices: places.map(|(x, y)| [x, y, height(x, y)]).collect(),
        triangles: triangles.collect(),
    }
}
