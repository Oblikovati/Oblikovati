// SPDX-License-Identifier: GPL-2.0-only
//! The free borders of cage faces, and the checks of a cage that another cage makes (#4405).
use super::{SubdCage, SubdError, canonical_edge};
use std::collections::{BTreeMap, BTreeSet};

/// The edges of a face in the direction of the face.
pub(super) fn face_edges(face: &[usize]) -> impl Iterator<Item = [usize; 2]> + '_ {
    let next = |at: usize| face[(at + 1) % face.len()];
    face.iter()
        .enumerate()
        .map(move |(at, start)| [*start, next(at)])
}

/// The edges that only one of the faces has, in the direction of that face.
///
/// Example: `assert_eq!(border_edges([&vec![0, 1, 2]].into_iter()).len(), 3);`
pub(super) fn border_edges<'a>(faces: impl Iterator<Item = &'a Vec<usize>>) -> Vec<[usize; 2]> {
    let mut uses = BTreeMap::<_, (usize, [usize; 2])>::new();
    for edge in faces.flat_map(|face| face_edges(face)) {
        let entry = uses.entry(canonical_edge(edge[0], edge[1]));
        entry.or_insert((0, edge)).0 += 1;
    }
    let border = uses.into_values().filter(|(count, _)| *count == 1);
    border.map(|(_, edge)| edge).collect()
}

impl SubdCage {
    /// Whether one bicubic patch for each face is exact: all faces have four sides, four faces meet
    /// at each vertex in the inside and two at a border, and no edge or vertex is sharp. A division
    /// of such a cage gives more patches and the same surface.
    ///
    /// Example: `assert!(!SubdCage::box_cage(1.0, 1.0, 1.0)?.has_exact_patches());`
    pub(crate) fn has_exact_patches(&self) -> bool {
        let mut uses = vec![0; self.vertices.len()];
        self.faces.iter().flatten().for_each(|at| uses[*at] += 1);
        let borders = border_edges(self.faces.iter());
        let border: BTreeSet<usize> = borders.into_iter().flatten().collect();
        let is_regular = |(at, count): (usize, &usize)| match border.contains(&at) {
            true => *count <= 2,
            false => *count == 4,
        };
        let is_smooth = self.edge_creases.is_empty() && self.vertex_creases.is_empty();
        is_smooth
            && self.faces.iter().all(|face| face.len() == 4)
            && uses.iter().enumerate().all(is_regular)
    }

    /// All edges in the order of their numbers: that of their first use in the faces.
    ///
    /// Example: `let first = cage.numbered_edges()[0];`
    pub(crate) fn numbered_edges(&self) -> Vec<[usize; 2]> {
        let mut known = BTreeSet::new();
        let edges = self.faces.iter().flat_map(|face| face_edges(face));
        let edges = edges.filter(|[a, b]| known.insert(canonical_edge(*a, *b)));
        edges.collect()
    }

    /// The ends of the edges with these numbers. The number of an edge is the place of its first
    /// use in the order of the faces.
    ///
    /// Example: `assert_eq!(cage.edges_numbered(&[0])?.len(), 1);`
    pub(crate) fn edges_numbered(&self, numbers: &[usize]) -> Result<Vec<[usize; 2]>, SubdError> {
        let edges = self.numbered_edges();
        let ends = numbers.iter().map(|number| {
            let missing = || format!("edge {number}, expected less than {}", edges.len());
            let found = edges.get(*number).copied();
            found.ok_or_else(|| SubdError::InvalidCage(missing()))
        });
        ends.collect()
    }

    /// Make a cage from the vertices and the creases of this cage with other faces. Vertices and
    /// creases that no face uses go away. Two faces must use an edge in opposite directions, or
    /// the result has no inside.
    pub(super) fn with_faces(mut self, faces: Vec<Vec<usize>>) -> Result<SubdCage, SubdError> {
        self.faces = faces;
        self.check_directions()?;
        let edges = self.faces.iter().flat_map(|face| face_edges(face));
        let edges: BTreeSet<_> = edges.map(|[a, b]| canonical_edge(a, b)).collect();
        self.edge_creases.retain(|edge, _| edges.contains(edge));
        let used: BTreeSet<usize> = self.faces.iter().flatten().copied().collect();
        self.vertex_creases.retain(|at, _| used.contains(at));
        self.only_vertices(&used)
    }

    /// The cage with new numbers for its vertices. All faces and creases are on `used` vertices.
    fn only_vertices(self, used: &BTreeSet<usize>) -> Result<SubdCage, SubdError> {
        let places: BTreeMap<usize, usize> = used.iter().copied().zip(0..).collect();
        let moved = |(a, b): (usize, usize)| canonical_edge(places[&a], places[&b]);
        let faces = self.faces.iter();
        let faces = faces.map(|face| face.iter().map(|vertex| places[vertex]).collect());
        let vertices = used.iter().map(|vertex| self.vertices[*vertex]);
        let mut cage = SubdCage::new(vertices.collect(), faces.collect())?;
        let creases = self.edge_creases.into_iter();
        cage.edge_creases = creases.map(|(edge, sharp)| (moved(edge), sharp)).collect();
        let creases = self.vertex_creases.into_iter();
        cage.vertex_creases = creases.map(|(at, sharp)| (places[&at], sharp)).collect();
        Ok(cage)
    }

    fn check_directions(&self) -> Result<(), SubdError> {
        let mut known = BTreeSet::new();
        let mut edges = self.faces.iter().flat_map(|face| face_edges(face));
        match edges.find(|edge| !known.insert(*edge)) {
            None => Ok(()),
            Some(edge) => Err(SubdError::InvalidCage(format!(
                "edge {edge:?} has two faces with the same direction, expected one in each direction"
            ))),
        }
    }
}

#[cfg(test)]
#[path = "borders_tests.rs"]
mod tests;
