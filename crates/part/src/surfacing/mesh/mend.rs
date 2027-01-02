// SPDX-License-Identifier: GPL-2.0-only
//! The repair of a mesh (#4405). Each pass removes the problems in this order: degenerate triangles,
//! edges with more than two triangles, vertices that connect separate fans, and opposite
//! orientations. A repair can make another problem, thus the passes repeat.
use super::{
    TriangleMesh,
    defects::{MeshDefects, away, corners, fans, goes_along, is_degenerate, is_folded, is_turned},
    repair_helpers::compact_mesh,
    shells::{Sides, shell_numbers, sides},
};
use crate::vec3;
use std::collections::{BTreeMap, BTreeSet, VecDeque};

const MOST_PASSES: usize = 5;
/// A vertex with fewer triangles than this number is not made, because it is no surface.
const LEAST_FAN: usize = 3;

/// The repair of a mesh with one vertex for each place. Folded triangles change only when
/// `unfolds` is true.
///
/// Example: `let mended = mended_mesh(&mesh, false);`
pub(crate) fn mended_mesh(mesh: &TriangleMesh, unfolds: bool) -> TriangleMesh {
    let mut mended = mesh.clone();
    for _ in 0..MOST_PASSES {
        let before = mended.clone();
        mended = without_slivers(&mended);
        mended = without_fins(&mended);
        mended = with_split_vertices(&mended);
        orient(&mut mended);
        if unfolds {
            unfold(&mut mended);
        }
        if mended == before || MeshDefects::of(&mended, false) == MeshDefects::default() {
            break;
        }
    }
    mended
}

fn kept(mesh: &TriangleMesh, is_kept: impl Fn(usize) -> bool) -> TriangleMesh {
    let triangles = mesh.triangles.iter().enumerate();
    let triangles = triangles.map(|(index, it)| is_kept(index).then_some(*it));
    compact_mesh(&mesh.vertices, &triangles.collect::<Vec<_>>())
}

/// A thin triangle goes away when its longest side moves to the other vertex of the neighbour. A
/// thin triangle at the border has no neighbour there, and nothing closes a gap in its place.
fn without_slivers(mesh: &TriangleMesh) -> TriangleMesh {
    let mut mended = mesh.clone();
    let mut dropped = BTreeSet::new();
    for index in 0..mesh.triangles.len() {
        if !is_degenerate(&mended, mended.triangles[index]) {
            continue;
        }
        let side = longest_side(&mended, index);
        let neighbour = neighbour_at(&mended, index, side);
        let is_flipped = neighbour.is_some_and(|other| flip(&mut mended, side, [index, other]));
        if !is_flipped {
            dropped.insert(index);
        }
    }
    kept(&mended, |index| !dropped.contains(&index))
}

fn longest_side(mesh: &TriangleMesh, triangle: usize) -> (usize, usize) {
    let [a, b, c] = mesh.triangles[triangle];
    let length = |(from, to): (usize, usize)| vec3::dist(mesh.vertices[from], mesh.vertices[to]);
    let sides = [(b, c), (c, a)].into_iter();
    sides.fold((a, b), |longest, side| {
        if length(side) > length(longest) {
            side
        } else {
            longest
        }
    })
}

/// The only other triangle at a side.
fn neighbour_at(mesh: &TriangleMesh, triangle: usize, (from, to): (usize, usize)) -> Option<usize> {
    let others = mesh.triangles.iter().enumerate();
    let others =
        others.filter(|(index, it)| *index != triangle && it.contains(&from) && it.contains(&to));
    let mut others = others.map(|(index, _)| index);
    others.next().filter(|_| others.next().is_none())
}

/// Connect the two free vertices of two triangles in place of their common side. `false` when a
/// side connects them already.
fn flip(mesh: &mut TriangleMesh, side: (usize, usize), pair: [usize; 2]) -> bool {
    let apex = |triangle: usize| {
        let all = mesh.triangles[triangle].into_iter();
        all.clone().find(|at| *at != side.0 && *at != side.1)
    };
    let (Some(one), Some(other)) = (apex(pair[0]), apex(pair[1])) else {
        return false;
    };
    let connects = |it: &[usize; 3]| it.contains(&one) && it.contains(&other);
    if one == other || mesh.triangles.iter().any(connects) {
        return false;
    }
    let is_along = goes_along(mesh.triangles[pair[0]], side);
    let (from, to) = if is_along { side } else { (side.1, side.0) };
    mesh.triangles[pair[0]] = [from, other, one];
    mesh.triangles[pair[1]] = [other, to, one];
    true
}

/// Remove each triangle that only hangs at a side with more than two triangles.
fn without_fins(mesh: &TriangleMesh) -> TriangleMesh {
    let sides = sides(&mesh.triangles);
    let mut fins = BTreeSet::new();
    for (side, at) in sides.iter().filter(|(_, at)| at.len() > 2) {
        let pair = flattest_pair(mesh, *side, at);
        let others = at.iter().filter(|it| !pair.contains(it));
        fins.extend(others.filter(|it| is_fin(mesh, &sides, **it)).copied());
    }
    kept(mesh, |index| !fins.contains(&index))
}

/// A fin has one side with other triangles.
fn is_fin(mesh: &TriangleMesh, sides: &Sides, triangle: usize) -> bool {
    let [a, b, c] = mesh.triangles[triangle];
    let used = [(a, b), (b, c), (c, a)].into_iter();
    let used = used.filter(|(from, to)| sides[&super::canonical_edge(*from, *to)].len() > 1);
    used.count() == 1
}

/// The two triangles at a side that continue each other best.
fn flattest_pair(mesh: &TriangleMesh, side: (usize, usize), at: &[usize]) -> [usize; 2] {
    let directions: Vec<_> = at.iter().map(|it| away(mesh, *it, side)).collect();
    let pairs = (0..at.len()).flat_map(|one| (one + 1..at.len()).map(move |other| [one, other]));
    let bend = |[one, other]: [usize; 2]| vec3::dot(directions[one], directions[other]);
    let flattest = pairs.min_by(|a, b| bend(*a).total_cmp(&bend(*b)));
    flattest.map_or([at[0]; 2], |pair| pair.map(|place| at[place]))
}

/// Give each fan of triangles at a vertex its own vertex. The fans at a side with more than two
/// triangles divide there: only the flattest two triangles stay together.
fn with_split_vertices(mesh: &TriangleMesh) -> TriangleMesh {
    let all = sides(&mesh.triangles);
    let crowded = all.iter().filter(|(_, at)| at.len() > 2);
    let divided: BTreeSet<usize> = crowded.flat_map(|((a, b), _)| [*a, *b]).collect();
    let pairs = all.iter().filter(|(_, at)| at.len() > 1);
    let pairs = pairs.map(|(side, at)| match at.len() {
        2 => (*side, at.clone()),
        _ => (*side, flattest_pair(mesh, *side, at).to_vec()),
    });
    let fans = fans(mesh, &pairs.collect());
    let mut split = mesh.clone();
    for (vertex, fans) in fans.into_iter().filter(|(_, fans)| fans.len() > 1) {
        let is_surface = fans.iter().all(|fan| fan.len() >= LEAST_FAN);
        let others = fans[1..]
            .iter()
            .filter(|_| is_surface || divided.contains(&vertex));
        others.for_each(|fan| give_vertex(&mut split, vertex, fan));
    }
    split
}

fn give_vertex(mesh: &mut TriangleMesh, vertex: usize, fan: &[usize]) {
    let copy = mesh.vertices.len();
    mesh.vertices.push(mesh.vertices[vertex]);
    for triangle in fan {
        for at in mesh.triangles[*triangle]
            .iter_mut()
            .filter(|at| **at == vertex)
        {
            *at = copy;
        }
    }
}

/// Give all triangles of a shell one orientation. The normals of a closed shell point out, and those
/// of an open shell stay as most of its triangles have them.
fn orient(mesh: &mut TriangleMesh) {
    let sides = sides(&mesh.triangles);
    let turned = turned_triangles(mesh, &sides);
    let numbers = shell_numbers(mesh);
    let is_open = sides.values().filter(|at| at.len() == 1);
    let open: BTreeSet<usize> = is_open.map(|at| numbers[at[0]]).collect();
    turn(mesh, (0..turned.len()).filter(|index| turned[*index]));
    for (number, shell) in shells_by_number(&numbers) {
        let changed = shell.iter().filter(|index| turned[**index]).count();
        let is_wrong = match open.contains(&number) {
            true => 2 * changed > shell.len(),
            false => volume(mesh, &shell) < 0.0,
        };
        turn(mesh, shell.into_iter().filter(|_| is_wrong));
    }
}

fn turn(mesh: &mut TriangleMesh, triangles: impl Iterator<Item = usize>) {
    triangles.for_each(|index| mesh.triangles[index].swap(1, 2));
}

fn shells_by_number(numbers: &[usize]) -> BTreeMap<usize, Vec<usize>> {
    let mut shells: BTreeMap<usize, Vec<usize>> = BTreeMap::new();
    for (index, number) in numbers.iter().enumerate() {
        shells.entry(*number).or_default().push(index);
    }
    shells
}

/// The triangles that do not have the orientation of the first triangle of their shell.
fn turned_triangles(mesh: &TriangleMesh, sides: &Sides) -> Vec<bool> {
    let mut neighbours = vec![Vec::new(); mesh.triangles.len()];
    for (side, at) in sides.iter().filter(|(_, at)| at.len() == 2) {
        let turns = is_turned(mesh, *side, at);
        neighbours[at[0]].push((at[1], turns));
        neighbours[at[1]].push((at[0], turns));
    }
    let mut turned = vec![None; mesh.triangles.len()];
    for first in 0..turned.len() {
        if turned[first].is_none() {
            turned[first] = Some(false);
            spread(&neighbours, &mut turned, first);
        }
    }
    turned.into_iter().map(|it| it == Some(true)).collect()
}

fn spread(neighbours: &[Vec<(usize, bool)>], turned: &mut [Option<bool>], first: usize) {
    let mut waiting = VecDeque::from([first]);
    while let Some(at) = waiting.pop_front() {
        for (next, turns) in &neighbours[at] {
            if turned[*next].is_none() {
                turned[*next] = turned[at].map(|own| own != *turns);
                waiting.push_back(*next);
            }
        }
    }
}

/// Six times the volume in a closed shell. It is negative when the normals point in.
fn volume(mesh: &TriangleMesh, shell: &[usize]) -> f64 {
    let part = |index: &usize| {
        let [a, b, c] = corners(mesh, mesh.triangles[*index]);
        vec3::dot(a, vec3::cross(b, c))
    };
    shell.iter().map(part).sum()
}

fn unfold(mesh: &mut TriangleMesh) {
    let folded = sides(&mesh.triangles).into_iter();
    let folded = folded.filter(|(side, at)| at.len() == 2 && is_folded(mesh, *side, at));
    let folded: Vec<_> = folded.collect();
    for (side, at) in folded {
        let has_side = |index: &usize| {
            let triangle = mesh.triangles[*index];
            triangle.contains(&side.0) && triangle.contains(&side.1)
        };
        // A flip before this one can have moved the side.
        if at.iter().all(has_side) {
            flip(mesh, side, [at[0], at[1]]);
        }
    }
}

#[cfg(test)]
#[path = "mend_tests.rs"]
mod tests;
