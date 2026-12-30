// SPDX-License-Identifier: GPL-2.0-only
//! Measures of a cage that several tests read (#4405).
use super::{SubdCage, borders::face_edges};
use crate::vec3;
use std::collections::BTreeSet;

/// Volume in a closed cage: positive when the faces look out.
pub(super) fn volume(cage: &SubdCage) -> f64 {
    let at = |id: usize| cage.vertices[id];
    let of_face = |face: &Vec<usize>| -> f64 {
        let fans = (1..face.len() - 1).map(|i| [face[0], face[i], face[i + 1]].map(at));
        fans.map(|[a, b, c]| vec3::dot(a, vec3::cross(b, c)) / 6.0)
            .sum()
    };
    cage.faces.iter().map(of_face).sum()
}

/// Each edge of a closed cage has two faces, which use it in opposite directions.
pub(super) fn assert_closed(cage: &SubdCage) {
    let edges = cage.faces.iter().flat_map(|face| face_edges(face));
    let edges: BTreeSet<_> = edges.collect();
    let sides: usize = cage.faces.iter().map(Vec::len).sum();
    assert_eq!(edges.len(), sides, "a direction of an edge has two faces");
    assert!(edges.iter().all(|[a, b]| edges.contains(&[*b, *a])));
}

/// Vertices - edges + faces: 2 for a closed body without a hole, and 0 for one with one hole.
pub(super) fn euler(cage: &SubdCage) -> i64 {
    let edges = cage.faces.iter().map(Vec::len).sum::<usize>() / 2;
    cage.vertices.len() as i64 - edges as i64 + cage.faces.len() as i64
}
