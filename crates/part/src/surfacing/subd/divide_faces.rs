// SPDX-License-Identifier: GPL-2.0-only
//! Faces of a cage that become grids of smaller faces (#4405).
//!
//! The faces beside them get the new vertices on their common edges and stay one face each. Thus
//! the change stays local, and the first level of the surface makes faces with four corners again.
use super::{
    SubdCage, SubdError,
    split::{FacePlace, NewVertices},
};
use crate::{tolerances::DIRECTION_TOL, vec3};
use serde::{Deserialize, Serialize};

/// More parts than this along one edge make a cage that nobody can edit by hand.
const MOST_PARTS: usize = 64;

/// The numbers of parts of a face along its first and its second edge.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct FaceDivision {
    pub parts: [usize; 2],
    /// Move the vertices such that the surface stays at its place.
    pub keeps_surface: bool,
}

impl FaceDivision {
    fn wrong_count(self) -> Option<String> {
        let [width, length] = self.parts;
        let is_count = |count| (1..=MOST_PARTS).contains(&count);
        let is_right = is_count(width) && is_count(length) && width * length > 1;
        (!is_right).then(|| {
            format!("{width} x {length} faces, expected 2 or more and at most {MOST_PARTS} along an edge")
        })
    }
}

/// A side of a face: its vertices, and the positions in them where the parts start and end.
struct Side {
    vertices: Vec<usize>,
    marks: Vec<usize>,
}

impl Side {
    fn mark(&self, at: usize) -> usize {
        self.vertices[self.marks[at]]
    }

    /// The vertices of one part without its last one.
    fn part(&self, at: usize) -> &[usize] {
        &self.vertices[self.marks[at]..self.marks[at + 1]]
    }
}

/// The vertices of the new faces in one face: `nodes[i][j]` is part i along the first edge and
/// part j along the second edge.
struct Grid {
    sides: [Side; 4],
    nodes: Vec<Vec<usize>>,
    parts: [usize; 2],
}

impl SubdCage {
    /// The cage with a grid of new faces in each of `faces`.
    ///
    /// Example: `let made = cage.with_divided_faces(&[0], division)?;`
    pub(crate) fn with_divided_faces(
        &self,
        faces: &[usize],
        division: FaceDivision,
    ) -> Result<SubdCage, SubdError> {
        self.check_division(faces, division)?;
        let mut made = self.clone();
        let mut places = NewVertices::new();
        for face in faces {
            let grid = made.grid_in(*face, self.four_corners(*face), division.parts);
            places.extend(grid.places(*face, self.vertices.len()));
            made.replace_face(*face, grid.faces());
        }
        if division.keeps_surface {
            made.move_to_surface_of(self, &places)?;
        }
        let faces = made.faces.clone();
        made.with_faces(faces)
    }

    /// The first part gets the number of the face, and the others get the last numbers.
    fn replace_face(&mut self, face: usize, mut parts: Vec<Vec<usize>>) {
        self.faces[face] = parts.swap_remove(0);
        self.faces.extend(parts);
    }

    fn check_division(&self, faces: &[usize], division: FaceDivision) -> Result<(), SubdError> {
        let mut sorted = faces.to_vec();
        sorted.sort_unstable();
        let twice = sorted.windows(2).find(|pair| pair[0] == pair[1]);
        let reason = if let Some(reason) = division.wrong_count() {
            reason
        } else if faces.is_empty() {
            "0 faces, expected 1 or more".to_owned()
        } else if let Some(face) = twice {
            format!("face {} two times, expected one time", face[0])
        } else if let Some(reason) = self.wrong_face(faces, division.keeps_surface) {
            reason
        } else {
            return Ok(());
        };
        Err(SubdError::InvalidCage(reason))
    }

    fn wrong_face(&self, faces: &[usize], keeps_surface: bool) -> Option<String> {
        let corners = |face: usize| self.faces.get(face).map_or(0, Vec::len);
        let (is_right, expected): (fn(usize) -> bool, _) = match keeps_surface {
            true => (|count| count == 4, "4"),
            false => (|count| count >= 4, "4 or more"),
        };
        let wrong = faces.iter().find(|face| !is_right(corners(**face)))?;
        let count = corners(*wrong);
        Some(format!(
            "face {wrong} has {count} corners, expected {expected}"
        ))
    }

    /// The four vertices of a face where its border turns most, in the order of the face. A face
    /// beside a divided face has more vertices, which are on its straight sides.
    fn four_corners(&self, face: usize) -> [usize; 4] {
        let ring = &self.faces[face];
        let mut order: Vec<usize> = (0..ring.len()).collect();
        let straightness = |at: usize| {
            let [before, own, next] =
                [ring.len() - 1, 0, 1].map(|step| self.vertices[ring[(at + step) % ring.len()]]);
            let along = |from, to| vec3::normalize(vec3::sub(to, from), DIRECTION_TOL);
            let [first, second] =
                [along(before, own), along(own, next)].map(Option::unwrap_or_default);
            vec3::dot(first, second)
        };
        if ring.len() > 4 {
            order.sort_by(|a, b| straightness(*a).total_cmp(&straightness(*b)));
            order.truncate(4);
            order.sort_unstable();
        }
        std::array::from_fn(|at| ring[order[at]])
    }

    fn grid_in(&mut self, face: usize, corners: [usize; 4], parts: [usize; 2]) -> Grid {
        let ends = |at: usize| [corners[at], corners[(at + 1) % 4]];
        let sides = [0, 1, 2, 3].map(|at| self.divide_side(face, ends(at), parts[at % 2]));
        let [width, length] = parts;
        let mut node = |i: usize, j: usize| match (i, j) {
            (i, 0) => sides[0].mark(i),
            (i, j) if i == width => sides[1].mark(j),
            (i, j) if j == length => sides[2].mark(width - i),
            (0, j) => sides[3].mark(length - j),
            _ => self.inner_vertex(&sides, [i, j], parts),
        };
        let mut row = |i: usize| (0..=length).map(|j| node(i, j)).collect();
        let nodes = (0..=width).map(&mut row).collect();
        Grid {
            sides,
            nodes,
            parts,
        }
    }

    /// The side of a face between two corners with a vertex at each end of a part. A vertex that
    /// is there already, from the face beside it, stays.
    fn divide_side(&mut self, face: usize, ends: [usize; 2], parts: usize) -> Side {
        let mut marks = vec![ends[0]];
        for part in 1..parts {
            let side = self.side_of(face, ends);
            let share = part as f64 / parts as f64;
            marks.push(self.vertex_on(&side, share));
        }
        marks.push(ends[1]);
        let vertices = self.side_of(face, ends);
        let place = |mark: &usize| vertices.iter().position(|vertex| vertex == mark);
        let marks = marks.iter().filter_map(place).collect();
        Side { vertices, marks }
    }

    fn side_of(&self, face: usize, [from, to]: [usize; 2]) -> Vec<usize> {
        let ring = &self.faces[face];
        let start = ring.iter().position(|vertex| *vertex == from).unwrap_or(0);
        let mut side: Vec<usize> = ring[start..]
            .iter()
            .chain(&ring[..start])
            .copied()
            .collect();
        let end = side.iter().position(|vertex| *vertex == to);
        side.truncate(end.map_or(side.len(), |end| end + 1));
        side
    }

    /// The vertex at `share` of the length of a side; a new one when there is none.
    fn vertex_on(&mut self, side: &[usize], share: f64) -> usize {
        let length = |ends: &[usize]| vec3::dist(self.vertices[ends[0]], self.vertices[ends[1]]);
        let lengths: Vec<f64> = side.windows(2).map(length).collect();
        let total = lengths.iter().sum::<f64>();
        let mut rest = share * total;
        for (ends, length) in side.windows(2).zip(&lengths) {
            if rest <= DIRECTION_TOL * total {
                return ends[0];
            }
            if rest < length - DIRECTION_TOL * total {
                return self.split_edge([ends[0], ends[1]], rest / length);
            }
            rest -= length;
        }
        side[side.len() - 1]
    }

    /// A vertex inside the face, from the places of the vertices on its four sides.
    fn inner_vertex(&mut self, sides: &[Side; 4], [i, j]: [usize; 2], parts: [usize; 2]) -> usize {
        let place = |side: usize, mark: usize| self.vertices[sides[side].mark(mark)];
        let [width, length] = parts;
        let share = [i as f64 / width as f64, j as f64 / length as f64];
        let across = vec3::lerp(place(3, length - j), place(1, j), share[0]);
        let along = vec3::lerp(place(0, i), place(2, width - i), share[1]);
        let near = vec3::lerp(place(0, 0), place(1, 0), share[0]);
        let far = vec3::lerp(place(3, 0), place(2, 0), share[0]);
        let flat = vec3::lerp(near, far, share[1]);
        let made = vec3::sub(vec3::add(across, along), flat);
        self.vertices.push(made);
        self.vertices.len() - 1
    }
}

impl Grid {
    /// The new faces, each with all vertices that are on its border.
    fn faces(&self) -> Vec<Vec<usize>> {
        let [width, length] = self.parts;
        let cells = (0..width).flat_map(|i| (0..length).map(move |j| [i, j]));
        cells.map(|cell| self.cell(cell)).collect()
    }

    fn cell(&self, [i, j]: [usize; 2]) -> Vec<usize> {
        let [width, length] = self.parts;
        let corner = |i: usize, j: usize| vec![self.nodes[i][j]];
        let border = |is_border: bool, side: usize, part: usize, inside: Vec<usize>| {
            if is_border {
                self.sides[side].part(part).to_vec()
            } else {
                inside
            }
        };
        [
            border(j == 0, 0, i, corner(i, j)),
            border(i + 1 == width, 1, j, corner(i + 1, j)),
            border(j + 1 == length, 2, width - 1 - i, corner(i + 1, j + 1)),
            border(i == 0, 3, length - 1 - j, corner(i, j + 1)),
        ]
        .concat()
    }

    /// The places in the face of the vertices with `first` or a higher number.
    fn places(&self, face: usize, first: usize) -> NewVertices {
        let [width, length] = self.parts.map(|count| count as f64);
        let mut places = NewVertices::new();
        for (i, row) in self.nodes.iter().enumerate() {
            for (j, node) in row.iter().enumerate().filter(|(_, node)| **node >= first) {
                let at = [i as f64 / width, j as f64 / length];
                places.push((*node, FacePlace { face, at }));
            }
        }
        places
    }
}

#[cfg(test)]
#[path = "divide_faces_tests.rs"]
mod tests;
