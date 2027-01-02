// SPDX-License-Identifier: GPL-2.0-only
//! Control cages of freeform bodies: how a step makes them, and what it reads from them. The cage
//! shows if a tool changed the body, because the limit surface of each body is finite (review of
//! #4453).

use crate::{
    steps::advanced_surfacing::{
        assertions::live_bodies,
        geometry_probe::{Point3, distance, feature_id},
        shared::add_named_feature,
        tool_picks::new_features,
    },
    world::BddWorld,
};
use oblikovati_api::wire::{
    CreaseFreeformEdgesArgs, FreeformGetCageArgs, MoveFreeformVerticesArgs,
};
use serde_json::json;
use std::collections::BTreeMap;

/// Largest difference in cm between two places that are the same place.
const SAME_CM: f64 = 1e-4;

/// The control cage of one freeform body, with the places in cm.
#[derive(Clone, Debug, PartialEq)]
pub(super) struct Cage {
    pub(super) vertices: Vec<Point3>,
    pub(super) faces: Vec<Vec<usize>>,
    /// The two ends and the weight, from 0 to 1, of each edge that is not smooth.
    pub(super) creases: Vec<([usize; 2], f64)>,
}

impl Cage {
    /// Each edge with the number of its faces.
    pub(super) fn edges(&self) -> BTreeMap<[usize; 2], usize> {
        let mut edges = BTreeMap::new();
        for face in &self.faces {
            for (index, start) in face.iter().enumerate() {
                let end = face[(index + 1) % face.len()];
                *edges
                    .entry([*start.min(&end), *start.max(&end)])
                    .or_insert(0) += 1;
            }
        }
        edges
    }

    /// The edges with one face only.
    pub(super) fn borders(&self) -> Vec<[usize; 2]> {
        let edges = self.edges().into_iter();
        edges
            .filter(|(_, faces)| *faces == 1)
            .map(|(edge, _)| edge)
            .collect()
    }

    pub(super) fn middle(&self, edge: [usize; 2]) -> Point3 {
        let [a, b] = edge.map(|vertex| self.vertices[vertex]);
        std::array::from_fn(|axis| (a[axis] + b[axis]) / 2.0)
    }

    /// The edge whose middle is nearest to `near`.
    pub(super) fn edge_near(&self, near: Point3) -> [usize; 2] {
        let edges = self.edges().into_keys();
        let far = |edge: &[usize; 2]| distance(self.middle(*edge), near);
        let nearest = edges.min_by(|a, b| far(a).total_cmp(&far(b)));
        nearest.expect("a cage with an edge")
    }

    pub(super) fn crease_of(&self, edge: [usize; 2]) -> f64 {
        let is_edge = |ends: &[usize; 2]| ends.iter().all(|end| edge.contains(end));
        let found = self.creases.iter().find(|(ends, _)| is_edge(ends));
        found.map_or(0.0, |(_, weight)| *weight)
    }

    /// Number of parts of the cage that have no common vertex.
    pub(super) fn parts(&self) -> usize {
        let mut part: Vec<usize> = (0..self.vertices.len()).collect();
        for _ in 0..self.vertices.len() {
            for [a, b] in self.edges().into_keys() {
                let low = part[a].min(part[b]);
                (part[a], part[b]) = (low, low);
            }
        }
        let used: std::collections::BTreeSet<usize> = self
            .faces
            .iter()
            .flatten()
            .map(|vertex| part[*vertex])
            .collect();
        used.len()
    }

    /// The index of the vertex at the place `at`.
    pub(super) fn vertex_at(&self, at: Point3) -> usize {
        let mut vertices = self.vertices.iter();
        let found = vertices.position(|vertex| distance(*vertex, at) < SAME_CM);
        found.unwrap_or_else(|| panic!("expected a vertex at {at:?} cm in {self:?}"))
    }

    pub(super) fn has_vertex_at(&self, at: Point3) -> bool {
        self.vertices
            .iter()
            .any(|vertex| distance(*vertex, at) < SAME_CM)
    }
}

/// Name of the freeform body that most scenarios start with.
pub(super) const BODY: &str = "BaseSubD";

/// The cage of the feature `name`.
///
/// # Example
/// `let cage = cage_of(world, "BaseSubD");`
pub(super) fn cage_of(world: &BddWorld, name: &str) -> Cage {
    let id = feature_id(world, name);
    read_cage(world, id).unwrap_or_else(|e| panic!("freeform.getCage({name:?}): {e}"))
}

fn read_cage(world: &BddWorld, id: u64) -> Result<Cage, String> {
    let client = world.client().expect("wire client");
    let read = client.freeform().get_cage(&FreeformGetCageArgs { id });
    let read = read.map_err(|e| e.to_string())?;
    let index = |vertex: i64| usize::try_from(vertex).expect("a vertex index");
    let faces = read.faces.unwrap_or_default().into_iter();
    let corners = |face: Vec<i64>| face.into_iter().map(index).collect();
    let creases = read.creased_edges.unwrap_or_default().into_iter();
    Ok(Cage {
        vertices: read.vertices.unwrap_or_default(),
        faces: faces
            .map(|face| corners(face.vertices.unwrap_or_default()))
            .collect(),
        creases: creases
            .map(|e| ([index(e.a), index(e.b)], e.sharpness))
            .collect(),
    })
}

/// The cages of the bodies that the last tool made. The part has no other body, thus the tool
/// replaced its sources. The cage of a replaced body stays in the list of features.
///
/// # Example
/// `assert_eq!(made_cages(world).len(), 2);`
pub(super) fn made_cages(world: &BddWorld) -> Vec<Cage> {
    let made = new_features(world);
    assert_eq!(
        live_bodies(world).len(),
        made.len(),
        "bodies of the part, and the features of the tool: {made:?}"
    );
    made.iter().map(|name| cage_of(world, name)).collect()
}

/// The cage of the one body that the last tool left in the part.
///
/// # Example
/// `let cage = made_cage(world);`
pub(super) fn made_cage(world: &BddWorld) -> Cage {
    let mut cages = made_cages(world);
    assert_eq!(cages.len(), 1, "bodies that the tool made");
    cages.remove(0)
}

/// Add a cube of 10 cm with 2 x 2 cage faces for each side.
///
/// # Example
/// `add_cube_cage(world, "BaseSubD");`
pub(super) fn add_cube_cage(world: &mut BddWorld, name: &str) {
    let size = "10 cm";
    let args = json!({ "sizeX": size, "sizeY": size, "sizeZ": size, "level": 1 });
    add_named_feature(world, "freeformBox", args, name);
}

/// Add an open sheet of 10 x 10 cm with `faces` cage faces along each side.
///
/// # Example
/// `add_sheet(world, "BaseSubD", 4);`
pub(super) fn add_sheet(world: &mut BddWorld, name: &str, faces: usize) {
    let args = json!({ "sizeX": "10 cm", "sizeY": "10 cm", "level": faces });
    add_named_feature(world, "freeformPlane", args, name);
}

/// Move vertices of the cage of `name` by the vector `by` in cm.
///
/// # Example
/// `move_vertices(world, "BaseSubD", &[0, 1], [0.0, 0.0, 1.0]);`
pub(super) fn move_vertices(world: &BddWorld, name: &str, vertices: &[usize], by: Point3) {
    let args = MoveFreeformVerticesArgs {
        id: feature_id(world, name),
        vertices: Some(vertices.iter().map(|vertex| *vertex as i64).collect()),
        translation: by,
    };
    let client = world.client().expect("wire client");
    let moved = client.freeform().move_vertices(&args);
    moved.unwrap_or_else(|e| panic!("freeform.moveVertices({args:?}): {e}"));
}

/// Give the cage edge of `name` that is nearest to `near` the crease `weight`, from 0 to 1.
///
/// # Example
/// `crease_near(world, "BaseSubD", [5.0, 0.0, 10.0], 1.0);`
pub(super) fn crease_near(world: &BddWorld, name: &str, near: Point3, weight: f64) {
    let edge = cage_of(world, name)
        .edge_near(near)
        .map(|vertex| vertex as i64);
    let args = CreaseFreeformEdgesArgs {
        id: feature_id(world, name),
        edges: Some(vec![edge]),
        sharpness: weight,
    };
    let client = world.client().expect("wire client");
    let creased = client.freeform().crease_edges(&args);
    creased.unwrap_or_else(|e| panic!("freeform.creaseEdges({args:?}): {e}"));
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Two squares side by side along X, with a common edge from vertex 1 to vertex 2.
    fn two_squares() -> Cage {
        let place = |x: f64, y: f64| [x, y, 0.0];
        Cage {
            vertices: vec![
                place(0.0, 0.0),
                place(1.0, 0.0),
                place(1.0, 1.0),
                place(0.0, 1.0),
                place(2.0, 0.0),
                place(2.0, 1.0),
            ],
            faces: vec![vec![0, 1, 2, 3], vec![1, 4, 5, 2]],
            creases: vec![([2, 1], 0.5)],
        }
    }

    #[test]
    fn a_common_edge_is_not_a_border() {
        let cage = two_squares();
        assert_eq!(cage.borders().len(), 6);
        assert!(!cage.borders().contains(&[1, 2]));
        assert_eq!(cage.edge_near([1.0, 0.4, 0.0]), [1, 2]);
    }

    #[test]
    fn a_crease_is_found_from_each_end() {
        assert_eq!(two_squares().crease_of([1, 2]), 0.5);
        assert_eq!(two_squares().crease_of([0, 1]), 0.0);
    }

    #[test]
    fn parts_have_no_common_vertex() {
        let mut cage = two_squares();
        assert_eq!(cage.parts(), 1);
        cage.vertices.extend([[1.0, 0.0, 0.0], [1.0, 1.0, 0.0]]);
        cage.faces[1] = vec![6, 4, 5, 7];
        assert_eq!(cage.parts(), 2);
    }
}
