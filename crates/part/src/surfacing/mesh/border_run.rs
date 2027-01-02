// SPDX-License-Identifier: GPL-2.0-only
//! The border run that the user picks by one side of it or more (#4405).
use super::{MeshError, TriangleMesh, defects::goes_along, shells::sides};
use crate::{tolerances::SINGULARITY_TOL, vec3};
use std::collections::BTreeMap;

/// A border that turns by more than this angle at a vertex has a corner there.
const CORNER_DEGREES: f64 = 30.0; // tol:angle — a border side of a fine circle turns less

/// The border from each vertex to the next one. A vertex where two borders meet has no next one.
struct Border<'a> {
    mesh: &'a TriangleMesh,
    next: BTreeMap<usize, usize>,
    before: BTreeMap<usize, usize>,
}

/// The vertices along the border sides with the given ends. With `to_corners`, the run goes on to
/// the next corner at both ends, or around the complete border when it has no corner.
///
/// Example: `let run = border_run(&mesh, &[[4, 5]], true)?;`
pub(crate) fn border_run(
    mesh: &TriangleMesh,
    picked: &[[usize; 2]],
    to_corners: bool,
) -> Result<Vec<usize>, MeshError> {
    let border = Border::new(mesh);
    let mut next = BTreeMap::new();
    for ends in picked {
        let [from, to] = border.directed(*ends)?;
        next.insert(from, to);
        if to_corners {
            border.extend(&mut next, [from, to]);
        }
    }
    chained(&next)
}

impl<'a> Border<'a> {
    fn new(mesh: &'a TriangleMesh) -> Self {
        let (mut next, mut before) = (BTreeMap::new(), BTreeMap::new());
        for ((a, b), at) in sides(&mesh.triangles) {
            let [only] = at[..] else { continue };
            let is_along = goes_along(mesh.triangles[only], (a, b));
            let (from, to) = if is_along { (a, b) } else { (b, a) };
            next.entry(from).or_insert_with(Vec::new).push(to);
            before.entry(to).or_insert_with(Vec::new).push(from);
        }
        let (next, before) = (single_ways(next), single_ways(before));
        Self { mesh, next, before }
    }

    fn directed(&self, [a, b]: [usize; 2]) -> Result<[usize; 2], MeshError> {
        let goes =
            |from, to| self.next.get(&from) == Some(&to) || self.before.get(&to) == Some(&from);
        match (goes(a, b), goes(b, a)) {
            (true, _) => Ok([a, b]),
            (_, true) => Ok([b, a]),
            _ => Err(MeshError::InvalidParameter(
                "mesh border: expected a side with a triangle at one side only".into(),
            )),
        }
    }

    fn extend(&self, run: &mut BTreeMap<usize, usize>, [first, last]: [usize; 2]) {
        let (mut from, mut to) = (first, last);
        while let Some(next) = self
            .straight_on([from, to], &self.next)
            .filter(|_| to != first)
        {
            run.insert(to, next);
            (from, to) = (to, next);
        }
        let (mut to, mut from) = (last, first);
        while let Some(before) = self.straight_on([to, from], &self.before) {
            if run.insert(before, from).is_some() {
                break;
            }
            (to, from) = (from, before);
        }
    }

    /// The vertex after `at`, unless the border has a corner there.
    fn straight_on(&self, [from, at]: [usize; 2], ways: &BTreeMap<usize, usize>) -> Option<usize> {
        // Where two borders meet, one of the two directions is not in its list.
        let to = *ways.get(&at).filter(|_| self.is_simple(at))?;
        let way = |a: usize, b: usize| {
            let way = vec3::sub(self.mesh.vertices[b], self.mesh.vertices[a]);
            vec3::normalize(way, SINGULARITY_TOL)
        };
        let turn = vec3::dot(way(from, at)?, way(at, to)?);
        (turn >= CORNER_DEGREES.to_radians().cos()).then_some(to)
    }

    fn is_simple(&self, at: usize) -> bool {
        self.next.contains_key(&at) && self.before.contains_key(&at)
    }
}

/// The ways from the vertices that have only one.
fn single_ways(ways: BTreeMap<usize, Vec<usize>>) -> BTreeMap<usize, usize> {
    let single = ways.into_iter().filter(|(_, to)| to.len() == 1);
    single.map(|(from, to)| (from, to[0])).collect()
}

/// The sides in one sequence. A closed run has its first vertex at its end again.
fn chained(next: &BTreeMap<usize, usize>) -> Result<Vec<usize>, MeshError> {
    let ends: Vec<usize> = next.values().copied().collect();
    let start = next.keys().find(|at| !ends.contains(at));
    let start = start.or(next.keys().next());
    let mut run: Vec<usize> = start.copied().into_iter().collect();
    while let Some(to) = run.last().and_then(|at| next.get(at)) {
        run.push(*to);
        if run.len() > next.len() {
            break;
        }
    }
    match run.len() == next.len() + 1 {
        true => Ok(run),
        false => Err(MeshError::InvalidParameter(format!(
            "mesh border: expected {} sides in one sequence, got a gap between them",
            next.len()
        ))),
    }
}

#[cfg(test)]
#[path = "border_run_tests.rs"]
mod tests;
