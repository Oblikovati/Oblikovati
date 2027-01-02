// SPDX-License-Identifier: GPL-2.0-only
//! Two sides of a cage that a weld or a strip of new faces connects (#4405).
use super::{
    SubdCage, SubdError, VertexWeld,
    bridge::MOST_ROWS,
    bridge_rails::{BridgeShape, PathFrames, Rail, RailForm},
    chains::{Chain, Edge, refused},
};
use crate::{surfacing::curve_tools::GEOM_EPS, tolerances::SQUARED_LENGTH_TOL, vec3};
use std::collections::BTreeSet;

const OPPOSITE: &str =
    "the faces at the two sides look in opposite directions, expected one direction";

/// How the strip between two borders goes.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct BorderStrip<'a> {
    /// The number of new faces for each edge.
    pub(crate) rows: usize,
    /// The turn of a closed side about the strip. It goes on by complete edges.
    pub(crate) rotation_deg: f64,
    /// The sides that start at their other end. Two such sides give the same strip as none.
    pub(crate) flips: [bool; 2],
    pub(crate) shape: BridgeShape<'a>,
}

/// The faces between each rail and the next one.
fn strip_faces(rails: &[Vec<usize>], is_closed: bool) -> Vec<Vec<usize>> {
    let next = rails.iter().cycle().skip(1);
    let pairs = rails.iter().zip(next);
    let pairs = pairs.take(rails.len() - usize::from(!is_closed));
    let faces = pairs.flat_map(|(left, right)| {
        let rows = left.windows(2).zip(right.windows(2));
        rows.map(|(left, right)| vec![right[0], left[0], left[1], right[1]])
    });
    faces.collect()
}

impl SubdCage {
    /// Connect two chains of border edges with a strip of new faces.
    ///
    /// A body whose faces look in the other direction than those of the first side turns over,
    /// because one body has one outer side.
    ///
    /// Example: `let made = cage.bridged_borders([&left, &right], strip)?;`
    pub(crate) fn bridged_borders(
        &self,
        sides: [&[Edge]; 2],
        strip: BorderStrip<'_>,
    ) -> Result<SubdCage, SubdError> {
        let rows = strip.rows;
        if !(1..=MOST_ROWS).contains(&rows) {
            return Err(refused(format!("{rows} faces, expected 1 to {MOST_ROWS}")));
        }
        let (mut made, mut pairs, is_closed) = self.strip_pairs(sides, strip.flips)?;
        turn_pairs(&mut pairs, strip.rotation_deg, is_closed)?;
        let form = self.strip_form(&pairs, strip)?;
        let rails = pairs.iter().enumerate();
        let rails: Vec<Vec<usize>> = rails
            .map(|(at, pair)| made.rail((at, *pair), rows, &form))
            .collect();
        let mut faces = made.faces.clone();
        faces.extend(strip_faces(&rails, is_closed));
        made.with_faces(faces)
    }

    /// The cage with both sides in one direction, and the vertices that the strip connects.
    fn strip_pairs(
        &self,
        sides: [&[Edge]; 2],
        flips: [bool; 2],
    ) -> Result<(SubdCage, Vec<[usize; 2]>, bool), SubdError> {
        let is_flipped = flips[0] != flips[1];
        let is_opposite = match self.facing_pairs(sides) {
            Ok((pairs, is_closed)) if !is_flipped => return Ok((self.clone(), pairs, is_closed)),
            Ok(_) => false,
            Err(cause) if cause == refused(OPPOSITE.into()) => true,
            Err(cause) => return Err(cause),
        };
        let turned = match (is_opposite, is_flipped) {
            (true, true) => self.clone(),
            (true, false) => self.turned_over(sides, 1)?,
            (false, _) => self.turned_over(sides, usize::from(flips[1]))?,
        };
        let (pairs, is_closed) = turned.near_pairs(sides)?;
        Ok((turned, pairs, is_closed))
    }

    fn near_pairs(&self, sides: [&[Edge]; 2]) -> Result<(Vec<[usize; 2]>, bool), SubdError> {
        let first = self.border_chain(sides[0])?;
        let pairs = self.nearest_pairs(&first, &self.border_chain(sides[1])?);
        Ok((pairs, first.is_closed))
    }

    /// Turn the faces of the body that has the side `turned`, which is not the body of the other
    /// side.
    fn turned_over(&self, sides: [&[Edge]; 2], turned: usize) -> Result<SubdCage, SubdError> {
        let pieces = self.pieces();
        let mut own = pieces
            .iter()
            .filter(|piece| self.has_side(piece, sides[turned]));
        let own = own.find(|piece| !self.has_side(piece, sides[1 - turned]));
        let own =
            own.ok_or_else(|| refused(format!("{OPPOSITE}, or sides of two separate bodies")))?;
        let mut made = self.clone();
        for face in own {
            made.faces[*face].reverse();
        }
        Ok(made)
    }

    fn has_side(&self, piece: &[usize], side: &[Edge]) -> bool {
        let corners = piece.iter().flat_map(|face| &self.faces[*face]);
        let corners: BTreeSet<&usize> = corners.collect();
        side.iter().flatten().any(|vertex| corners.contains(vertex))
    }

    fn strip_form(
        &self,
        pairs: &[[usize; 2]],
        strip: BorderStrip<'_>,
    ) -> Result<RailForm, SubdError> {
        Ok(match strip.shape {
            BridgeShape::Straight => RailForm::Straight,
            BridgeShape::Blend => RailForm::Blend(self.ways_out(pairs)?),
            BridgeShape::Along(path) => {
                let center = |side: usize| {
                    let places = pairs.iter().map(|pair| self.vertices[pair[side]]);
                    vec3::scale(places.fold([0.0; 3], vec3::add), 1.0 / pairs.len() as f64)
                };
                RailForm::Along(PathFrames::new(path, strip.rows, [center(0), center(1)])?)
            }
        })
    }

    /// The directions in which the faces beside both sides go on at each pair of vertices.
    fn ways_out(&self, pairs: &[[usize; 2]]) -> Result<Vec<[[f64; 3]; 2]>, SubdError> {
        let beside = self.vertices_beside();
        let way_out = |vertex: usize| {
            let on_side = |to: &usize| pairs.iter().any(|pair| pair.contains(to));
            let inside = beside[vertex].iter().filter(|to| !on_side(to));
            let arms = inside.map(|to| vec3::sub(self.vertices[vertex], self.vertices[*to]));
            let sum = arms.fold([0.0; 3], vec3::add);
            let reason = || {
                refused(format!(
                    "vertex {vertex} has no face that a blend can continue"
                ))
            };
            vec3::normalize(sum, SQUARED_LENGTH_TOL).ok_or_else(reason)
        };
        let ways = pairs
            .iter()
            .map(|[from, to]| Ok([way_out(*from)?, vec3::scale(way_out(*to)?, -1.0)]));
        ways.collect()
    }

    /// Make one border of two: the vertices of the first side go to those of the second side, or
    /// both go to the middle between them.
    ///
    /// Example: `let made = cage.welded_borders([&left, &right], VertexWeld::ToMiddle)?;`
    pub(crate) fn welded_borders(
        &self,
        sides: [&[Edge]; 2],
        weld: VertexWeld,
    ) -> Result<SubdCage, SubdError> {
        let (pairs, _) = self.facing_pairs(sides)?;
        let mut made = self.clone();
        for [from, to] in &pairs {
            let [start, end] = [from, to].map(|vertex| self.vertices[*vertex]);
            let at = match weld {
                VertexWeld::ToMiddle => vec3::lerp(start, end, 0.5),
                _ => end,
            };
            (made.vertices[*from], made.vertices[*to]) = (at, at);
        }
        let same = VertexWeld::Within {
            tolerance_cm: GEOM_EPS,
        };
        made.welded_at(&pairs.concat(), same)
    }

    /// Weld all vertices of the border that are at most `tolerance_cm` from each other.
    ///
    /// Example: `let made = cage.with_near_borders_welded(0.01)?;`
    pub(crate) fn with_near_borders_welded(
        &self,
        tolerance_cm: f64,
    ) -> Result<SubdCage, SubdError> {
        let border: Vec<usize> = self.border().into_iter().map(|[start, _]| start).collect();
        self.welded_at(&border, VertexWeld::Within { tolerance_cm })
    }

    /// The vertices that are opposite each other on two sides, and whether the sides are closed.
    fn facing_pairs(&self, sides: [&[Edge]; 2]) -> Result<(Vec<[usize; 2]>, bool), SubdError> {
        let [first, second] = [self.border_chain(sides[0])?, self.border_chain(sides[1])?];
        let sizes = [first.vertices.len(), second.vertices.len()];
        if sizes[0] != sizes[1] || first.is_closed != second.is_closed {
            return Err(refused(format!(
                "sides with {} and {} border edges, expected the same number",
                sides[0].len(),
                sides[1].len()
            )));
        }
        let pairs = self.nearest_order(&first, &second)?;
        Ok((pairs, first.is_closed))
    }

    /// Both sides go in the direction of their faces, thus the second one goes back along the
    /// first one. A closed side can start at each of its vertices.
    fn nearest_order(&self, first: &Chain, second: &Chain) -> Result<Vec<[usize; 2]>, SubdError> {
        let pairs = self.nearest_pairs(first, second);
        let far = pairs
            .iter()
            .map(|[a, b]| vec3::dist(self.vertices[*a], self.vertices[*b]));
        let is_opposite = !first.is_closed && self.far(first, &second.vertices) < far.sum();
        match is_opposite {
            true => Err(refused(OPPOSITE.into())),
            false => Ok(pairs),
        }
    }

    /// The sum of the distances from the vertices of a side to other vertices.
    fn far(&self, first: &Chain, others: &[usize]) -> f64 {
        let pairs = first.vertices.iter().zip(others);
        let far = pairs.map(|(a, b)| vec3::dist(self.vertices[*a], self.vertices[*b]));
        far.sum()
    }

    fn nearest_pairs(&self, first: &Chain, second: &Chain) -> Vec<[usize; 2]> {
        let mut back = second.vertices.clone();
        back.reverse();
        if first.is_closed {
            let turns = (0..back.len()).map(|turn| turned(&back, turn));
            let nearest = turns.min_by(|a, b| self.far(first, a).total_cmp(&self.far(first, b)));
            back = nearest.unwrap_or(back);
        }
        let pairs = first.vertices.iter().zip(back);
        pairs.map(|(a, b)| [*a, b]).collect()
    }

    /// The vertices of a row of `rows` edges between two vertices.
    fn rail(
        &mut self,
        (at, [start, end]): (usize, [usize; 2]),
        rows: usize,
        form: &RailForm,
    ) -> Vec<usize> {
        let rail = Rail {
            ends: [start, end],
            places: [start, end].map(|vertex| self.vertices[vertex]),
        };
        let first = self.vertices.len();
        let between = (1..rows).map(|row| form.point((at, &rail), row as f64 / rows as f64));
        self.vertices.extend(between);
        let between = first..self.vertices.len();
        [vec![start], between.collect(), vec![end]].concat()
    }
}

/// Connect each vertex of a closed side with a later one of the other side.
fn turn_pairs(
    pairs: &mut [[usize; 2]],
    rotation_deg: f64,
    is_closed: bool,
) -> Result<(), SubdError> {
    if !(-180.0..=180.0).contains(&rotation_deg) || (rotation_deg != 0.0 && !is_closed) {
        return Err(refused(format!(
            "rotation {rotation_deg} deg, expected -180 to 180 deg, and 0 deg for an open side"
        )));
    }
    let count = pairs.len() as f64;
    let steps = (rotation_deg * count / 360.0).round().rem_euclid(count) as usize;
    let ends: Vec<usize> = pairs.iter().map(|pair| pair[1]).collect();
    let ends = turned(&ends, steps);
    pairs
        .iter_mut()
        .zip(ends)
        .for_each(|(pair, end)| pair[1] = end);
    Ok(())
}

fn turned(vertices: &[usize], turn: usize) -> Vec<usize> {
    [&vertices[turn..], &vertices[..turn]].concat()
}

#[cfg(test)]
#[path = "join_borders_tests.rs"]
mod tests;
