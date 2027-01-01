// SPDX-License-Identifier: GPL-2.0-only
//! The places to which the corners of faces go when a strip replaces an edge beside them (#4405).
use super::{BevelWidth, SubdCage, SubdError, canonical_edge, chains::refused};
use crate::{surfacing::curve_tools::GEOM_EPS, vec3};
use std::collections::{BTreeMap, BTreeSet};

/// A side of a strip goes over at most this part of an edge, thus no face goes away.
// tol:relative — a share of the length of an edge.
const MOST_SHARE: f64 = 0.49;

type Edges = BTreeSet<(usize, usize)>;
type Vector = [f64; 3];

/// The new vertices at the ends of the selected edges.
#[derive(Default)]
pub(super) struct CornerPoints {
    /// For a face and its corner beside a selected edge.
    pub(super) inside: BTreeMap<(usize, usize), usize>,
    /// For a vertex and the other end of an edge that is not selected.
    sliding: BTreeMap<(usize, usize), usize>,
    /// The vertices at which a strip ends between faces that keep the vertex.
    pub(super) tips: BTreeSet<usize>,
}

impl CornerPoints {
    /// Where the edge from `vertex` to `other` starts now.
    pub(super) fn on_edge(&self, vertex: usize, other: usize) -> usize {
        *self.sliding.get(&(vertex, other)).unwrap_or(&vertex)
    }
}

/// One corner of a face, with the corners before and after it.
#[derive(Clone, Copy)]
struct Corner {
    face: usize,
    before: usize,
    vertex: usize,
    after: usize,
}

impl Corner {
    /// The end of the edge of this corner that does not go to `other`.
    fn end_beside(&self, other: usize) -> usize {
        match self.after == other {
            true => self.before,
            false => self.after,
        }
    }
}

struct Widths<'a> {
    cage: &'a SubdCage,
    selected: &'a Edges,
    width: BevelWidth,
}

/// The cage with the new vertices, and which of them each corner gets.
pub(super) fn corner_points(
    cage: &SubdCage,
    selected: &Edges,
    width: BevelWidth,
) -> Result<(SubdCage, CornerPoints), SubdError> {
    let corners = corners_of(cage);
    check_edges(&corners, selected)?;
    let widths = Widths {
        cage,
        selected,
        width,
    };
    let mut made = cage.clone();
    let mut points = CornerPoints::default();
    for corner in &corners {
        points.add(&mut made, (&widths, &corners), *corner)?;
    }
    points.tips = widths.tips(&corners, &points);
    Ok((made, points))
}

impl CornerPoints {
    /// The new vertex of a corner at a selected edge.
    fn add(
        &mut self,
        made: &mut SubdCage,
        (widths, corners): (&Widths<'_>, &[Corner]),
        corner: Corner,
    ) -> Result<(), SubdError> {
        let (vertex, [before, after]) = (corner.vertex, [corner.before, corner.after]);
        let is_cut = [before, after].map(|end| widths.is_cut(vertex, end));
        let new = match is_cut {
            [false, false] => return Ok(()),
            [true, true] => made.added(widths.between(corner)?),
            [true, false] => self.slid(made, (widths, corners), [vertex, after]),
            [false, true] => self.slid(made, (widths, corners), [vertex, before]),
        };
        self.inside.insert((corner.face, vertex), new);
        Ok(())
    }

    /// The new vertex on an edge that is not selected. The two faces of the edge have the same one.
    fn slid(
        &mut self,
        made: &mut SubdCage,
        (widths, corners): (&Widths<'_>, &[Corner]),
        [vertex, other]: [usize; 2],
    ) -> usize {
        let new = self.sliding.entry((vertex, other));
        *new.or_insert_with(|| made.added(widths.along(corners, [vertex, other])))
    }
}

fn corners_of(cage: &SubdCage) -> Vec<Corner> {
    let of_face = |(number, face): (usize, &Vec<usize>)| {
        let (face, count) = (face.clone(), face.len());
        (0..count).map(move |at| Corner {
            face: number,
            before: face[(at + count - 1) % count],
            vertex: face[at],
            after: face[(at + 1) % count],
        })
    };
    cage.faces.iter().enumerate().flat_map(of_face).collect()
}

fn check_edges(corners: &[Corner], selected: &Edges) -> Result<(), SubdError> {
    let known: Edges = corners
        .iter()
        .map(|corner| canonical_edge(corner.vertex, corner.after))
        .collect();
    match selected.difference(&known).next() {
        Some(edge) => Err(refused(format!(
            "edge {edge:?}, expected an edge of a face"
        ))),
        None if selected.is_empty() => Err(refused("0 edges, expected 1 or more".into())),
        None => Ok(()),
    }
}

impl SubdCage {
    fn added(&mut self, at: Vector) -> usize {
        self.vertices.push(at);
        self.vertices.len() - 1
    }
}

impl Widths<'_> {
    fn is_cut(&self, a: usize, b: usize) -> bool {
        self.selected.contains(&canonical_edge(a, b))
    }

    /// The ends of the strips at which an edge without a new start stays.
    fn tips(&self, corners: &[Corner], points: &CornerPoints) -> BTreeSet<usize> {
        let mut cuts = BTreeMap::<usize, usize>::new();
        for (a, b) in self.selected {
            *cuts.entry(*a).or_default() += 1;
            *cuts.entry(*b).or_default() += 1;
        }
        let keeps = |corner: &&Corner| {
            cuts.get(&corner.vertex) == Some(&1)
                && [corner.before, corner.after].iter().any(|end| {
                    !self.is_cut(corner.vertex, *end)
                        && points.on_edge(corner.vertex, *end) == corner.vertex
                })
        };
        let tips = corners.iter().filter(keeps);
        tips.map(|corner| corner.vertex).collect()
    }

    fn length(&self, a: usize, b: usize) -> f64 {
        vec3::dist(self.cage.vertices[a], self.cage.vertices[b])
    }

    /// The place on an edge that is not selected and starts at a selected one.
    fn along(&self, corners: &[Corner], [vertex, other]: [usize; 2]) -> Vector {
        let length = self.length(vertex, other);
        let width = match self.width {
            BevelWidth::DistanceCm(width) => width,
            BevelWidth::Relative(share) => share * self.shortest(corners, [vertex, other]),
        };
        let share = (width / length).min(MOST_SHARE);
        vec3::lerp(self.cage.vertices[vertex], self.cage.vertices[other], share)
    }

    /// The shorter one of the two edges at the ends of a selected edge, in the faces that have
    /// this edge and a selected edge.
    fn shortest(&self, corners: &[Corner], [vertex, other]: [usize; 2]) -> f64 {
        let beside = corners.iter().filter(|corner| {
            let ends = [corner.before, corner.after];
            corner.vertex == vertex
                && ends.contains(&other)
                && ends.iter().any(|end| self.is_cut(vertex, *end))
        });
        let far_edge = |corner: &Corner| {
            let far = corner.end_beside(other);
            let mut same = corners.iter().filter(|it| it.face == corner.face);
            let far = same.find(|it| it.vertex == far)?;
            Some(self.length(far.vertex, far.end_beside(vertex)))
        };
        let far_edges = beside.filter_map(far_edge);
        far_edges.fold(self.length(vertex, other), f64::min)
    }

    /// The place in a face that has the same distance from two selected edges.
    fn between(&self, corner: Corner) -> Result<Vector, SubdError> {
        let at = self.cage.vertices[corner.vertex];
        let [before, after] = self.inward(corner)?;
        let ends = [corner.before, corner.after];
        let [first, second] = ends.map(|end| self.length(corner.vertex, end));
        let least = first.min(second);
        let width = match self.width {
            BevelWidth::DistanceCm(width) => width,
            BevelWidth::Relative(share) => share * least,
        };
        let sum = vec3::add(before, after);
        let Some(direction) = vec3::normalize(sum, GEOM_EPS) else {
            return Ok(vec3::lerp(at, self.cage.vertices[corner.after], MOST_SHARE));
        };
        let far = (2.0 * width / vec3::norm(sum)).min(MOST_SHARE * least);
        Ok(vec3::add(at, vec3::scale(direction, far)))
    }

    /// The directions from the two edges of a corner into its face.
    fn inward(&self, corner: Corner) -> Result<[Vector; 2], SubdError> {
        let at = self.cage.vertices[corner.vertex];
        let leg = |end: usize| vec3::normalize(vec3::sub(self.cage.vertices[end], at), GEOM_EPS);
        let face = &self.cage.faces[corner.face];
        let normal = super::cage::polygon_area_vector(face, &self.cage.vertices);
        let normal = vec3::normalize(normal, GEOM_EPS);
        match (leg(corner.before), leg(corner.after), normal) {
            (Some(before), Some(after), Some(normal)) => {
                Ok([vec3::cross(before, normal), vec3::cross(normal, after)])
            }
            _ => Err(refused(format!("face {} has no area", corner.face))),
        }
    }
}
