// SPDX-License-Identifier: GPL-2.0-only
//! The closed mesh between a mesh and its offset (#4405).

use super::{MeshError, TriangleMesh, mesh_offset};
use crate::surfacing::primary_surfaces::{vec_dot, vec_sub};
use std::collections::BTreeMap;

/// Join `mesh` and its offset by `distance` with a wall along each open border. The result has no
/// border, and its normals point out. A closed mesh has no walls, and becomes a hollow body.
///
/// Example: `let shell = mesh_offset_shell(&mesh, 0.2)?;`
pub fn mesh_offset_shell(mesh: &TriangleMesh, distance: f64) -> Result<TriangleMesh, MeshError> {
    if distance == 0.0 {
        let cause = "offset distance 0: a closed mesh needs a distance that is not zero";
        return Err(MeshError::InvalidParameter(cause.into()));
    }
    let skin = mesh_offset(mesh, distance)?;
    refuse_turned_triangles(mesh, &skin, distance)?;
    let count = mesh.vertices.len();
    let inner = mesh.triangles.iter().map(|&[a, b, c]| [a, c, b]);
    let outer = skin.triangles.iter().map(|it| it.map(|at| at + count));
    let walls = open_borders(&mesh.triangles)?.into_iter();
    let walls = walls.flat_map(|[a, b]| [[a, b, b + count], [a, b + count, a + count]]);
    let mut triangles: Vec<[usize; 3]> = inner.chain(outer).chain(walls).collect();
    if distance < 0.0 {
        // The offset is then below the mesh, thus all triangles point in.
        triangles.iter_mut().for_each(|it| it.swap(1, 2));
    }
    let vertices = [mesh.vertices.as_slice(), &skin.vertices].concat();
    TriangleMesh::new(vertices, triangles)
}

/// A distance larger than the radius of a concave place turns triangles there, and the two sides of
/// the shell would then cross.
fn refuse_turned_triangles(
    mesh: &TriangleMesh,
    skin: &TriangleMesh,
    distance: f64,
) -> Result<(), MeshError> {
    match turned_triangles(mesh, skin) {
        0 => Ok(()),
        turned => Err(MeshError::InvalidParameter(format!(
            "offset distance {distance} cm: {turned} triangles turn over at a concave place; expected a smaller distance"
        ))),
    }
}

/// A triangle that goes through a point keeps its normal, but each of its edges then has the
/// opposite direction.
fn turned_triangles(mesh: &TriangleMesh, skin: &TriangleMesh) -> usize {
    let (before, after) = (mesh.face_normals(), skin.face_normals());
    let edge = |of: &TriangleMesh, at: usize| {
        let [a, b, _] = of.triangles[at];
        vec_sub(of.vertices[b], of.vertices[a])
    };
    let has_turned = |at: &usize| {
        vec_dot(before[*at], after[*at]) <= 0.0 || vec_dot(edge(mesh, *at), edge(skin, *at)) <= 0.0
    };
    (0..mesh.triangles.len()).filter(has_turned).count()
}

/// The edges of one triangle only, in the direction of this triangle.
fn open_borders(triangles: &[[usize; 3]]) -> Result<Vec<[usize; 2]>, MeshError> {
    let mut uses: BTreeMap<[usize; 2], [usize; 2]> = BTreeMap::new();
    for &[a, b, c] in triangles {
        for [from, to] in [[a, b], [b, c], [c, a]] {
            let edge = [from.min(to), from.max(to)];
            uses.entry(edge).or_default()[usize::from(from > to)] += 1;
        }
    }
    if let Some((edge, _)) = uses.iter().find(|(_, [up, down])| *up > 1 || *down > 1) {
        return Err(MeshError::InvalidMesh(format!(
            "edge {edge:?}: expected at most two triangles that have the same orientation"
        )));
    }
    let open = uses.into_iter().filter(|(_, [up, down])| up + down == 1);
    Ok(open
        .map(|([a, b], [up, _])| if up == 1 { [a, b] } else { [b, a] })
        .collect())
}

#[cfg(test)]
#[path = "offset_shell_tests.rs"]
mod tests;
