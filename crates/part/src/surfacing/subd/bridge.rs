// SPDX-License-Identifier: GPL-2.0-only
//! A bridge of new faces between two sets of faces of a cage (#4405).
//!
//! The faces of both sides go away. Each vertex around the first hole gets a rail to a vertex
//! around the second hole, and rings of vertices on the rails make the new faces.
use super::{
    SubdCage, SubdError,
    borders::{border_edges, face_edges},
    bridge_rails::{BridgeShape, PathFrames, Rail, RailForm},
};
use crate::{surfacing::curve_tools::GEOM_EPS, tolerances::INTEGER_ROUND_TOL, vec3};
use std::collections::{BTreeMap, BTreeSet};

type Vector = [f64; 3];

/// More rows than this make a cage that nobody can edit by hand.
pub(super) const MOST_ROWS: usize = 64;

/// The way over a point on an edge is longer than the edge by at most this part of its length.
// tol:relative — rounding of three distances.
const RAIL_ON_EDGE: f64 = 1.0e-12;

/// How the new faces go from the first side to the second side.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct BridgePath {
    /// The number of faces along the bridge.
    pub rows: usize,
    /// The number of full turns of the bridge about its path.
    pub twists: f64,
}

impl BridgePath {
    /// The number of rails that the twist goes over, for holes with these numbers of edges.
    fn checked_shift(self, [first, second]: [usize; 2]) -> Result<f64, SubdError> {
        let shift = self.twists * first as f64;
        let is_whole = shift.is_finite() && (shift - shift.round()).abs() <= INTEGER_ROUND_TOL;
        let reason = if !(1..=MOST_ROWS).contains(&self.rows) {
            format!("{} faces, expected 1 to {MOST_ROWS}", self.rows)
        } else if first != second {
            format!("sides with {first} and {second} border edges, expected the same number")
        } else if !is_whole {
            format!("{} twists, expected a multiple of 1/{first}", self.twists)
        } else {
            return Ok(shift.round());
        };
        Err(SubdError::InvalidCage(reason))
    }
}

/// The hole that the faces of one side leave: its vertices in the direction of the faces, its
/// center, and the direction that its faces look in.
struct Hole {
    vertices: Vec<usize>,
    center: Vector,
    normal: Vector,
}

impl SubdCage {
    /// Connect two sets of faces with new faces. Each set is connected and has one border, and
    /// the borders have the same number of edges. Sides that look away from each other get a
    /// tunnel through the body, and all other sides get an arch outside it.
    ///
    /// Example: `let ring = cage.bridged(&[vec![0], vec![1]], path, BridgeShape::Blend)?;`
    pub(crate) fn bridged(
        &self,
        sides: &[Vec<usize>; 2],
        path: BridgePath,
        shape: BridgeShape<'_>,
    ) -> Result<SubdCage, SubdError> {
        let removed = self.bridge_sides(sides)?;
        let holes = [self.hole(&sides[0])?, self.hole(&sides[1])?];
        let tube = Tube::new(self, &holes, (path, shape))?;
        let kept = self.faces.iter().enumerate();
        let kept = kept.filter(|(face, _)| !removed.contains(face));
        let mut faces: Vec<_> = kept.map(|(_, face)| face.clone()).collect();
        self.refuse_rails_on_edges(&tube, &faces)?;
        let mut cage = self.clone();
        let rings = tube.rings(&mut cage.vertices);
        faces.extend(rings.windows(2).flat_map(|pair| row(&pair[0], &pair[1])));
        cage.with_faces(faces)
    }

    /// The turns of a bridge from `side` that are nearest to a rotation: it goes on by complete
    /// edges.
    ///
    /// Example: `let twists = cage.nearest_twists(&[0], 80.0)?;` is a quarter for a face with 4 edges.
    pub(crate) fn nearest_twists(
        &self,
        side: &[usize],
        rotation_deg: f64,
    ) -> Result<f64, SubdError> {
        let count = self.hole(side)?.vertices.len() as f64;
        Ok((rotation_deg * count / 360.0).round() / count)
    }

    /// The faces of both sides. A face can be in one side only.
    fn bridge_sides(&self, sides: &[Vec<usize>; 2]) -> Result<BTreeSet<usize>, SubdError> {
        let mut removed = BTreeSet::new();
        for face in sides.iter().flatten() {
            if *face >= self.faces.len() || !removed.insert(*face) {
                let count = self.faces.len();
                let reason = format!("face {face}, expected different faces below {count}");
                return Err(SubdError::InvalidCage(reason));
            }
        }
        Ok(removed)
    }

    /// A rail on an edge of the body makes a wall without thickness between the bridge and the
    /// faces beside it. This occurs for a tunnel between two sides at a corner of a box.
    fn refuse_rails_on_edges(&self, tube: &Tube, kept: &[Vec<usize>]) -> Result<(), SubdError> {
        let rails = tube.rails.iter().enumerate();
        let rails = rails.filter(|(_, rail)| rail.ends[0] != rail.ends[1]);
        let middles: Vec<_> = rails.map(|(at, _)| tube.point(at, 0.5)).collect();
        let has_rail = |edge: &[usize; 2]| {
            let [a, b] = edge.map(|vertex| self.vertices[vertex]);
            let length = vec3::dist(a, b);
            let detour = |at: &Vector| vec3::dist(a, *at) + vec3::dist(*at, b) - length;
            let mut detours = middles.iter().map(detour);
            detours.any(|detour| detour <= RAIL_ON_EDGE * length)
        };
        match kept.iter().flat_map(|face| face_edges(face)).find(has_rail) {
            None => Ok(()),
            Some(edge) => Err(SubdError::InvalidCage(format!(
                "the bridge goes along the edge {edge:?} of the body, expected sides away from it"
            ))),
        }
    }

    fn hole(&self, side: &[usize]) -> Result<Hole, SubdError> {
        let vertices = one_loop(border_edges(side.iter().map(|face| &self.faces[*face])))?;
        let corners: Vec<_> = vertices
            .iter()
            .map(|vertex| self.vertices[*vertex])
            .collect();
        let sum = corners.iter().copied().fold([0.0; 3], vec3::add);
        let center = vec3::scale(sum, 1.0 / corners.len() as f64);
        let normal = vec3::normalize(loop_area(&corners, center), GEOM_EPS).ok_or_else(|| {
            let reason = format!("the faces {side:?} have no common side, expected an open set");
            SubdError::InvalidCage(reason)
        })?;
        Ok(Hole {
            vertices,
            center,
            normal,
        })
    }
}

/// Two times the area in a loop, in the direction of its normal.
fn loop_area(corners: &[Vector], center: Vector) -> Vector {
    let arms = corners.iter().map(|at| vec3::sub(*at, center));
    let next = arms.clone().cycle().skip(1);
    let turns = arms.zip(next).map(|(a, b)| vec3::cross(a, b));
    turns.fold([0.0; 3], vec3::add)
}

/// The start of each border edge, in the order around the border.
fn one_loop(border: Vec<[usize; 2]>) -> Result<Vec<usize>, SubdError> {
    let count = border.len();
    let next: BTreeMap<usize, usize> = border.into_iter().map(|[a, b]| (a, b)).collect();
    let first = next.keys().next().copied();
    let around = std::iter::successors(first, |at| next.get(at).copied());
    let mut seen = BTreeSet::new();
    let around: Vec<usize> = around.take_while(|at| seen.insert(*at)).collect();
    if around.is_empty() || around.len() != count {
        let reason =
            format!("a side with {count} border edges, expected connected faces with one border");
        return Err(SubdError::InvalidCage(reason));
    }
    Ok(around)
}

/// The rails from the first hole to the second hole.
struct Tube {
    rails: Vec<Rail>,
    form: RailForm,
    rows: usize,
    /// The number of rails that the twist goes over from the first ring to the last ring.
    shift: f64,
}

fn rail_form(
    holes: &[Hole; 2],
    rows: usize,
    shape: BridgeShape<'_>,
) -> Result<RailForm, SubdError> {
    Ok(match shape {
        BridgeShape::Straight => RailForm::Straight,
        BridgeShape::Blend => RailForm::Blend(vec![tangents(holes); holes[0].vertices.len()]),
        BridgeShape::Along(curve) => {
            let centers = holes.each_ref().map(|hole| hole.center);
            RailForm::Along(PathFrames::new(curve, rows, centers)?)
        }
    })
}

impl Tube {
    fn new(
        cage: &SubdCage,
        holes: &[Hole; 2],
        (path, shape): (BridgePath, BridgeShape<'_>),
    ) -> Result<Self, SubdError> {
        let shift = path.checked_shift(holes.each_ref().map(|hole| hole.vertices.len()))?;
        let starts = holes[0].vertices.iter().copied();
        let ends = starts.zip(nearest_order(cage, holes));
        let rail = |(a, b): (usize, usize)| Rail {
            ends: [a, b],
            places: [cage.vertices[a], cage.vertices[b]],
        };
        Ok(Self {
            rails: ends.map(rail).collect(),
            form: rail_form(holes, path.rows, shape)?,
            rows: path.rows,
            shift,
        })
    }

    /// The vertex numbers of each ring. A vertex that both sides have stays at its place.
    fn rings(&self, vertices: &mut Vec<Vector>) -> Vec<Vec<usize>> {
        let count = self.rails.len();
        let mut rings = vec![self.rails.iter().map(|rail| rail.ends[0]).collect()];
        for row in 1..self.rows {
            let along = row as f64 / self.rows as f64;
            let ring = (0..count).map(|at| self.ring_vertex(at, along, vertices));
            rings.push(ring.collect());
        }
        let last = (0..count).map(|at| self.rails[self.rail_after(at, self.shift)].ends[1]);
        rings.push(last.collect());
        rings
    }

    fn ring_vertex(&self, at: usize, along: f64, vertices: &mut Vec<Vector>) -> usize {
        let [start, end] = self.rails[at].ends;
        if start == end && self.shift == 0.0 {
            return start;
        }
        let turned = self.shift * along;
        let beside = [turned.floor(), turned.floor() + 1.0];
        let [a, b] = beside.map(|step| self.point(self.rail_after(at, step), along));
        vertices.push(vec3::lerp(a, b, turned - turned.floor()));
        vertices.len() - 1
    }

    fn point(&self, at: usize, along: f64) -> Vector {
        self.form.point((at, &self.rails[at]), along)
    }

    /// The rail that is `steps` rails after the rail `at`.
    fn rail_after(&self, at: usize, steps: f64) -> usize {
        let count = self.rails.len();
        (at + steps.rem_euclid(count as f64) as usize) % count
    }
}

/// The directions of the bridge at its start and at its end.
fn tangents([first, second]: &[Hole; 2]) -> [Vector; 2] {
    let across = vec3::sub(second.center, first.center);
    let is_behind = |across: Vector, hole: &Hole| {
        vec3::dot(across, hole.normal) < -GEOM_EPS * vec3::norm(across)
    };
    let is_tunnel = is_behind(across, first) && is_behind(vec3::scale(across, -1.0), second);
    let out = if is_tunnel { -1.0 } else { 1.0 };
    [
        vec3::scale(first.normal, out),
        vec3::scale(second.normal, -out),
    ]
}

/// The vertices of the second hole that belong to those of the first hole. The second hole goes
/// around in the other direction, because both holes have their body on the same side. The start
/// gives the shortest rails.
fn nearest_order(cage: &SubdCage, [first, second]: &[Hole; 2]) -> Vec<usize> {
    let count = second.vertices.len();
    let order = |start: usize| -> Vec<usize> {
        let back = (0..count).map(|at| second.vertices[(start + count - at) % count]);
        back.collect()
    };
    let length = |start: usize| -> f64 {
        let pairs = first.vertices.iter().zip(order(start));
        pairs
            .map(|(a, b)| vec3::dist(cage.vertices[*a], cage.vertices[b]))
            .sum()
    };
    let lengths = (0..count).map(|start| (length(start), start));
    let nearest = lengths.min_by(|a, b| a.0.total_cmp(&b.0));
    order(nearest.map_or(0, |(_, start)| start))
}

/// The faces between two rings. A face at a vertex that both rings have is a triangle, and an edge
/// that both rings have gives no face.
fn row(from: &[usize], to: &[usize]) -> Vec<Vec<usize>> {
    let face = |at: usize| {
        let next = (at + 1) % from.len();
        let mut corners = vec![from[at], from[next], to[next], to[at]];
        corners.dedup();
        if corners.first() == corners.last() {
            corners.pop();
        }
        corners
    };
    let faces = (0..from.len()).map(face);
    faces.filter(|face| face.len() > 2).collect()
}

#[cfg(test)]
#[path = "bridge_tests.rs"]
mod tests;
