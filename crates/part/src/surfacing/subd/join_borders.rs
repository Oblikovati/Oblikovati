// SPDX-License-Identifier: GPL-2.0-only
//! Two sides of a cage that a weld or a strip of new faces connects (#4405).
use super::{
    SubdCage, SubdError, VertexWeld,
    bridge::MOST_ROWS,
    chains::{Chain, Edge, refused},
};
use crate::{surfacing::curve_tools::GEOM_EPS, vec3};

const OPPOSITE: &str =
    "the faces at the two sides look in opposite directions, expected one direction";

impl SubdCage {
    /// Connect two chains of border edges with `rows` faces for each edge.
    ///
    /// Example: `let made = cage.bridged_borders([&left, &right], 1)?;`
    pub(crate) fn bridged_borders(
        &self,
        sides: [&[Edge]; 2],
        rows: usize,
    ) -> Result<SubdCage, SubdError> {
        if !(1..=MOST_ROWS).contains(&rows) {
            return Err(refused(format!("{rows} faces, expected 1 to {MOST_ROWS}")));
        }
        let (pairs, is_closed) = self.facing_pairs(sides)?;
        let mut made = self.clone();
        let rails: Vec<Vec<usize>> = pairs.iter().map(|pair| made.rail(*pair, rows)).collect();
        for at in 0..rails.len() - usize::from(!is_closed) {
            let [left, right] = [&rails[at], &rails[(at + 1) % rails.len()]];
            let face = |row: usize| vec![right[row], left[row], left[row + 1], right[row + 1]];
            made.faces.extend((0..rows).map(face));
        }
        let faces = made.faces.clone();
        made.with_faces(faces)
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
        let far = |others: &[usize]| {
            let pairs = first.vertices.iter().zip(others);
            let far = pairs.map(|(a, b)| vec3::dist(self.vertices[*a], self.vertices[*b]));
            far.sum::<f64>()
        };
        let mut back = second.vertices.clone();
        back.reverse();
        if first.is_closed {
            let turns = (0..back.len()).map(|turn| turned(&back, turn));
            let nearest = turns.min_by(|a, b| far(a).total_cmp(&far(b)));
            back = nearest.unwrap_or(back);
        } else if far(&second.vertices) < far(&back) {
            return Err(refused(OPPOSITE.into()));
        }
        let pairs = first.vertices.iter().zip(back);
        Ok(pairs.map(|(a, b)| [*a, b]).collect())
    }

    /// The vertices of a row of `rows` edges between two vertices.
    fn rail(&mut self, [start, end]: [usize; 2], rows: usize) -> Vec<usize> {
        let ends = [start, end].map(|vertex| self.vertices[vertex]);
        let first = self.vertices.len();
        let between = (1..rows).map(|row| vec3::lerp(ends[0], ends[1], row as f64 / rows as f64));
        self.vertices.extend(between);
        let between = first..self.vertices.len();
        [vec![start], between.collect(), vec![end]].concat()
    }
}

fn turned(vertices: &[usize], turn: usize) -> Vec<usize> {
    [&vertices[turn..], &vertices[..turn]].concat()
}

#[cfg(test)]
#[path = "join_borders_tests.rs"]
mod tests;
