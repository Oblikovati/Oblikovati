// SPDX-License-Identifier: GPL-2.0-only
//! The border of a mesh that a vertex clustering makes coarse (#4405). The mean place of a cluster at
//! the border is in the mesh, thus the border went inward by half of a cell.
use super::TriangleMesh;
use crate::vec3;
use std::f64::consts::PI;

type Vec3 = [f64; 3];

/// A corner of the border turns by more than this angle, in radians.
const CORNER_TURN: f64 = 0.35;

/// The places at the border that one cluster has.
#[derive(Clone, Copy, Default)]
struct BorderPlaces {
    sum: Vec3,
    count: u32,
    /// The sharpest turn, and where it is.
    turn: f64,
    corner: Vec3,
}

impl BorderPlaces {
    fn add(&mut self, at: Vec3, turn: f64) {
        self.sum = vec3::add(self.sum, at);
        self.count += 1;
        if turn > self.turn {
            (self.turn, self.corner) = (turn, at);
        }
    }

    fn place(&self) -> Option<Vec3> {
        let mean = || vec3::scale(self.sum, 1.0 / f64::from(self.count));
        match self.turn > CORNER_TURN {
            true => Some(self.corner),
            false => (self.count > 0).then(mean),
        }
    }
}

/// Put each cluster with vertices of the border on the border, and on its corner when it has one.
/// `clusters` has the cluster of each vertex, and `places` the place of each cluster.
///
/// Example: `hold_border(&mesh, &clusters, &mut coarse.vertices);`
pub(super) fn hold_border(mesh: &TriangleMesh, clusters: &[usize], places: &mut [Vec3]) {
    let is_border = border_vertices(mesh);
    let mut found = vec![BorderPlaces::default(); places.len()];
    for (vertex, angle) in border_angles(mesh, &is_border).into_iter().enumerate() {
        if is_border[vertex] {
            found[clusters[vertex]].add(mesh.vertices[vertex], (angle - PI).abs());
        }
    }
    for (place, found) in places.iter_mut().zip(&found) {
        *place = found.place().unwrap_or(*place);
    }
}

/// The triangles around a vertex in the mesh go from each neighbour to the next one and back to the
/// first, thus the differences of their numbers have the sum 0. At the border they do not come back.
fn border_vertices(mesh: &TriangleMesh) -> Vec<bool> {
    let mut sums = vec![0_i64; mesh.vertices.len()];
    for [a, b, c] in &mesh.triangles {
        let [i, j, k] = [*a as i64, *b as i64, *c as i64];
        sums[*a] += k - j;
        sums[*b] += i - k;
        sums[*c] += j - i;
    }
    sums.into_iter().map(|sum| sum != 0).collect()
}

/// The angle of the mesh at each vertex of the border: a half turn where the border is straight.
fn border_angles(mesh: &TriangleMesh, is_border: &[bool]) -> Vec<f64> {
    let mut angles = vec![0.0; mesh.vertices.len()];
    for corners in &mesh.triangles {
        for step in 0..3 {
            let [at, next, last] = [0, 1, 2].map(|more| corners[(step + more) % 3]);
            if is_border[at] {
                angles[at] += angle([at, next, last].map(|it| mesh.vertices[it]));
            }
        }
    }
    angles
}

fn angle([at, next, last]: [Vec3; 3]) -> f64 {
    let [one, other] = [vec3::sub(next, at), vec3::sub(last, at)];
    let across = vec3::cross(one, other);
    vec3::dot(across, across)
        .sqrt()
        .atan2(vec3::dot(one, other))
}

#[cfg(test)]
#[path = "decimate_border_tests.rs"]
mod tests;
