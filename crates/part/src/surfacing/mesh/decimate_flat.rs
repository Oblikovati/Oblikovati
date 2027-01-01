// SPDX-License-Identifier: GPL-2.0-only
//! Triangles without a height in a coarse mesh (#4405). Three clusters on a straight border make one.
//! No plane fits it, and without it a corner stays on the side of the next triangle. The kernel then
//! sewed 108,000 triangles in 65 s, and a sheet of a million sound triangles takes 27 s.
use super::{TriangleMesh, canonical_edge, shells::sides};
use crate::{tolerances::COARSE_SOLVER_TOL, vec3};

/// The kernel sews with [`COARSE_SOLVER_TOL`], and a triangle with a smaller height needs that.
const FLAT_CM: f64 = 2.0 * COARSE_SOLVER_TOL;
/// A change can make a neighbour flat, and two flat triangles can have one neighbour.
const MOST_PASSES: usize = 8;

/// Put the corner of each flat triangle into the triangle at its longest side. At the border the
/// flat triangle only goes away.
///
/// Example: `without_flat_triangles(&mut coarse);`
pub(super) fn without_flat_triangles(mesh: &mut TriangleMesh) {
    for _ in 0..MOST_PASSES {
        let flat: Vec<usize> = (0..mesh.triangles.len())
            .filter(|at| flat_corners(mesh, *at).is_some())
            .collect();
        if flat.is_empty() {
            return;
        }
        turn_sides(mesh, &flat);
    }
}

/// The ends of the longest side and then the third corner, when the triangle is flat.
fn flat_corners(mesh: &TriangleMesh, triangle: usize) -> Option<[usize; 3]> {
    let [a, b, c] = mesh.triangles[triangle].map(|at| mesh.vertices[at]);
    let opposite = [[b, c], [c, a], [a, b]].map(|[from, to]| vec3::dist(from, to));
    let tip = (0..3).max_by(|one, other| opposite[*one].total_cmp(&opposite[*other]))?;
    let across = vec3::cross(vec3::sub(b, a), vec3::sub(c, a));
    let twice_area = vec3::dot(across, across).sqrt();
    (twice_area <= FLAT_CM * opposite[tip])
        .then(|| [1, 2, 0].map(|more| mesh.triangles[triangle][(tip + more) % 3]))
}

fn turn_sides(mesh: &mut TriangleMesh, flat: &[usize]) {
    let sides = sides(&mesh.triangles);
    let [mut is_changed, mut is_gone] = [0; 2].map(|_| vec![false; mesh.triangles.len()]);
    for triangle in flat {
        let corners = flat_corners(mesh, *triangle).filter(|_| !is_changed[*triangle]);
        let Some(corners) = corners else { continue };
        let mut at_side = sides[&canonical_edge(corners[0], corners[1])].iter();
        let other = at_side.find(|it| *it != triangle).copied();
        if other.is_some_and(|other| is_changed[other]) {
            continue;
        }
        is_gone[*triangle] = other.is_none();
        is_changed[*triangle] = true;
        if let Some(other) = other {
            is_changed[other] = true;
            turn_side(mesh, [*triangle, other], corners);
        }
    }
    drop_triangles(mesh, is_gone);
}

fn drop_triangles(mesh: &mut TriangleMesh, is_gone: Vec<bool>) {
    let mut gone = is_gone.into_iter();
    mesh.triangles.retain(|_| !gone.next().unwrap_or(false));
}

/// The two triangles at the side from `a` to `b` get the side from `c` to the far corner.
fn turn_side(mesh: &mut TriangleMesh, [flat, other]: [usize; 2], [a, b, c]: [usize; 3]) {
    let far = mesh.triangles[other].into_iter();
    if let Some(far) = far.clone().find(|at| *at != a && *at != b) {
        mesh.triangles[flat] = [b, c, far];
        mesh.triangles[other] = [c, a, far];
    }
}

#[cfg(test)]
#[path = "decimate_flat_tests.rs"]
mod tests;
