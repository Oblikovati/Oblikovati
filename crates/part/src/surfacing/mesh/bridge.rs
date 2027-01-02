// SPDX-License-Identifier: GPL-2.0-only
//! A band of triangles between two border runs of a mesh (#4405).
use super::{
    MeshError, TriangleMesh, canonical_edge,
    defects::goes_along,
    shells::{Sides, reversed_shells, shell_numbers, sides},
};
use crate::{tolerances::GEOMETRIC_COINCIDENCE_TOL, vec3};
use serde::{Deserialize, Serialize};

type Vec3 = [f64; 3];

/// Two border runs of a mesh, as the numbers of their vertices, and the rows between them. A run
/// that is a complete border has its first vertex at its end again.
///
/// # Example
/// ```ignore
/// let bridge = MeshBridge { first: vec![3, 4], second: vec![9, 8], spans: 1 };
/// ```
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct MeshBridge {
    pub first: Vec<usize>,
    pub second: Vec<usize>,
    pub spans: usize,
}

/// The mesh with the band of `bridge`. Runs with different numbers of vertices are matched by the
/// length along them. A second run on a shell of its own gets the orientation of the first one.
///
/// Example: `let joined = bridged_mesh(&mesh, &bridge)?;`
pub(crate) fn bridged_mesh(
    mesh: &TriangleMesh,
    bridge: &MeshBridge,
) -> Result<TriangleMesh, MeshError> {
    mesh.validate()?;
    let sides = sides(&mesh.triangles);
    let (first, mut second) = (&bridge.first, bridge.second.clone());
    let is_along = sense(mesh, &sides, first)?;
    let second_sense = sense(mesh, &sides, &second)?;
    check_apart(first, &second)?;
    let is_turned = align(mesh, first, &mut second);
    let mut made = mesh.clone();
    // The two runs of one oriented border go in opposite directions along the gap.
    if is_along == (second_sense != is_turned) {
        made = turned_shell(mesh, &sides, [first, &second])?;
    }
    add_band(&mut made, [first, &second], (bridge.spans.max(1), is_along));
    Ok(made)
}

fn add_band(mesh: &mut TriangleMesh, runs: [&Vec<usize>; 2], (spans, is_along): (usize, bool)) {
    let rows = added_rows(mesh, runs, spans);
    for rows in rows.windows(2) {
        let band = band(mesh, [&rows[0], &rows[1]], is_along);
        mesh.triangles.extend(band);
    }
}

/// True when the triangles beside the run go along it in its direction.
fn sense(mesh: &TriangleMesh, sides: &Sides, run: &[usize]) -> Result<bool, MeshError> {
    let refuse = |expected: &str| {
        let cause = format!("mesh bridge: expected {expected}, got the vertices {run:?}");
        MeshError::InvalidParameter(cause)
    };
    let sense = |ends: &[usize]| {
        let at = sides.get(&canonical_edge(ends[0], ends[1]))?;
        let [only] = at[..] else { return None };
        Some(goes_along(mesh.triangles[only], (ends[0], ends[1])))
    };
    let senses: Option<Vec<bool>> = run.windows(2).map(sense).collect();
    let senses = senses.ok_or_else(|| refuse("a run of border sides"))?;
    match senses.first() {
        None => Err(refuse("two or more vertices")),
        Some(first) if senses.contains(&!first) => Err(refuse("triangles with one orientation")),
        Some(first) => Ok(*first),
    }
}

fn check_apart(first: &[usize], second: &[usize]) -> Result<(), MeshError> {
    let cause = if let Some(at) = first.iter().find(|at| second.contains(at)) {
        format!("mesh bridge: Runs share a vertex: {at}")
    } else if is_closed(first) != is_closed(second) {
        "mesh bridge: expected two open runs or two complete borders, got one of each".into()
    } else {
        return Ok(());
    };
    Err(MeshError::InvalidParameter(cause))
}

fn is_closed(run: &[usize]) -> bool {
    run.len() > 2 && run.first() == run.last()
}

/// Give the second run the direction in which its ends are nearer to those of the first one. True
/// when this is not its own direction.
fn align(mesh: &TriangleMesh, first: &[usize], second: &mut Vec<usize>) -> bool {
    let turned: Vec<usize> = second.iter().rev().copied().collect();
    let mut ways = [second.clone(), turned];
    if is_closed(second) {
        ways = ways.map(|way| from_nearest(mesh, first[0], &way));
    }
    let gaps = ways.each_ref().map(|way| match is_closed(way) {
        true => gap_along(mesh, first, way),
        false => gap_at_ends(mesh, first, way),
    });
    let is_turned = gaps[1] < gaps[0];
    let [own, turned] = ways;
    *second = if is_turned { turned } else { own };
    is_turned
}

/// The closed run from its vertex that is nearest to `start`.
fn from_nearest(mesh: &TriangleMesh, start: usize, run: &[usize]) -> Vec<usize> {
    let open = &run[1..];
    let gap = |at: &usize| vec3::dist(mesh.vertices[*at], mesh.vertices[start]);
    let nearest = (0..open.len()).min_by(|a, b| gap(&open[*a]).total_cmp(&gap(&open[*b])));
    let [before, after] = {
        let (before, after) = open.split_at(nearest.unwrap_or_default());
        [before, after]
    };
    [after, before, &after[..1]].concat()
}

fn gap_at_ends(mesh: &TriangleMesh, one: &[usize], other: &[usize]) -> f64 {
    let gap = |a: usize, b: usize| vec3::dist(mesh.vertices[a], mesh.vertices[b]);
    gap(one[0], other[0]) + gap(one[one.len() - 1], other[other.len() - 1])
}

fn gap_along(mesh: &TriangleMesh, one: &[usize], other: &[usize]) -> f64 {
    let [one, other] = [one, other].map(|run| Run::new(mesh, run));
    let parts = one.parts.iter().zip(&one.places);
    parts
        .map(|(part, at)| vec3::dist(other.at(*part), *at))
        .sum()
}

/// The places of a run, and the part of its length at each of them.
struct Run {
    places: Vec<Vec3>,
    parts: Vec<f64>,
}

impl Run {
    fn new(mesh: &TriangleMesh, run: &[usize]) -> Self {
        let places: Vec<Vec3> = run.iter().map(|at| mesh.vertices[*at]).collect();
        let mut parts = vec![0.0];
        for ends in places.windows(2) {
            parts.push(parts[parts.len() - 1] + vec3::dist(ends[0], ends[1]));
        }
        let length = parts[parts.len() - 1];
        parts.iter_mut().for_each(|part| *part /= length);
        Self { places, parts }
    }

    /// The place at a part of the length, from 0 to 1.
    fn at(&self, part: f64) -> Vec3 {
        let side = self.parts.partition_point(|it| *it < part);
        let side = side.clamp(1, self.parts.len() - 1);
        let [from, to] = [self.parts[side - 1], self.parts[side]];
        let ends = [self.places[side - 1], self.places[side]];
        vec3::lerp(ends[0], ends[1], (part - from) / (to - from))
    }

    /// The part of the length at a share of the number of vertices, from 0 to 1.
    fn part_at(&self, share: f64) -> f64 {
        let place = share * (self.parts.len() - 1) as f64;
        let side = (place as usize).min(self.parts.len() - 2);
        let [from, to] = [self.parts[side], self.parts[side + 1]];
        from + (to - from) * (place - side as f64)
    }
}

/// The vertices of each row from the first run to the second one. The rows between them are new
/// vertices, and their number changes evenly.
fn added_rows(mesh: &mut TriangleMesh, runs: [&Vec<usize>; 2], spans: usize) -> Vec<Vec<usize>> {
    let [one, other] = runs.map(|run| Run::new(mesh, run));
    let mut rows = vec![runs[0].clone()];
    for row in 1..spans {
        let share = row as f64 / spans as f64;
        let [from, to] = runs.map(|run| run.len() as f64);
        let count = (from + (to - from) * share).round() as usize;
        let start = mesh.vertices.len();
        let places = (0..count).map(|at| {
            let along = at as f64 / (count - 1) as f64;
            let part = one.part_at(along) * (1.0 - share) + other.part_at(along) * share;
            vec3::lerp(one.at(part), other.at(part), share)
        });
        mesh.vertices.extend(places);
        rows.push((start..start + count).collect());
        close_row(mesh, rows.last_mut(), is_closed(runs[0]));
    }
    rows.push(runs[1].clone());
    rows
}

/// The last vertex of a row around a complete border is its first one.
fn close_row(mesh: &mut TriangleMesh, row: Option<&mut Vec<usize>>, closes: bool) {
    if let Some(row) = row.filter(|_| closes) {
        mesh.vertices.pop();
        let last = row.len() - 1;
        row[last] = row[0];
    }
}

/// The triangles between two rows. The next triangle has its side on the row that is behind.
fn band(mesh: &TriangleMesh, rows: [&Vec<usize>; 2], is_along: bool) -> Vec<[usize; 3]> {
    let parts = rows.map(|row| Run::new(mesh, row).parts);
    let (mut at, mut made) = ([0, 0], Vec::new());
    while at[0] + 1 < rows[0].len() || at[1] + 1 < rows[1].len() {
        let next = [0, 1].map(|row| parts[row].get(at[row] + 1).copied().unwrap_or(f64::MAX));
        let [low, high] = [rows[0][at[0]], rows[1][at[1]]];
        let row = usize::from(next[0] > next[1]);
        at[row] += 1;
        let triangle = match row {
            0 => [low, rows[0][at[0]], high],
            _ => [rows[1][at[1]], high, low],
        };
        // The triangles beside the first run go along it, thus the new ones go back.
        made.push(facing(triangle, !is_along));
    }
    made
}

/// The triangle with its own orientation, or with the other one.
fn facing([a, b, c]: [usize; 3], own: bool) -> [usize; 3] {
    if own { [a, b, c] } else { [b, a, c] }
}

/// The mesh with the shell of the second run turned over.
fn turned_shell(
    mesh: &TriangleMesh,
    sides: &Sides,
    runs: [&Vec<usize>; 2],
) -> Result<TriangleMesh, MeshError> {
    let numbers = shell_numbers(mesh);
    let shell = |run: &Vec<usize>| numbers[sides[&canonical_edge(run[0], run[1])][0]];
    let [one, other] = runs.map(shell);
    match one == other {
        false => reversed_shells(mesh, Some(other)),
        true => Err(MeshError::InvalidParameter(
            "mesh bridge: expected runs on the two sides of a gap, got a twisted band".into(),
        )),
    }
}

/// The numbers in `to` of the vertices of `from` at the same places.
///
/// Example: `let own = vertices_at_places(&source, &[4, 5], &welded)?;`
pub(crate) fn vertices_at_places(
    from: &TriangleMesh,
    numbers: &[usize],
    to: &TriangleMesh,
) -> Result<Vec<usize>, MeshError> {
    let same = |number: &usize| {
        let place = from.vertices.get(*number)?;
        let is_there = |at: &Vec3| vec3::dist(*at, *place) <= GEOMETRIC_COINCIDENCE_TOL;
        to.vertices.iter().position(is_there)
    };
    let found = numbers.iter().map(|number| {
        same(number).ok_or_else(|| {
            let count = from.vertices.len();
            MeshError::InvalidParameter(format!(
                "mesh vertex {number}: expected a number less than {count}"
            ))
        })
    });
    found.collect()
}

#[cfg(test)]
#[path = "bridge_tests.rs"]
mod tests;
