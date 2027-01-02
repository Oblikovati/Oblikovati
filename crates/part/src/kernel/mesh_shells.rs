// SPDX-License-Identifier: GPL-2.0-only
//! The closed shells of a triangle mesh. Two triangles are in one shell when they are the only
//! two at a common side; thus bodies that touch at an edge or a corner stay apart.
use martensite_tkmath::poly::Triangulation;
use std::collections::HashMap;

pub(super) type Corners = [i32; 3];

/// One triangle at a side; `true` when it runs from the lower to the higher node.
type Use = (usize, bool);

/// The triangles at one side. A third one makes the side unfit to join two triangles.
struct SideUse {
    first: Use,
    second: Option<Use>,
    has_more: bool,
}

impl SideUse {
    /// The only two triangles at the side.
    fn pair(&self) -> Option<[Use; 2]> {
        let second = self.second.filter(|_| !self.has_more)?;
        Some([self.first, second])
    }
}

type SideUses = HashMap<(i32, i32), SideUse>;

/// The shells with outward triangles, in the order of their first triangle, or nothing when one
/// shell is open, has no inside, or has only one side.
/// Example: `closed_shells(&mesh)?.is_some_and(|shells| shells.len() == 2)`.
pub(super) fn closed_shells(mesh: &Triangulation) -> Result<Option<Vec<Vec<Corners>>>, String> {
    let mut triangles = triangles_of(mesh)?;
    let uses = side_uses(&triangles);
    let Some(shells) = shell_members(&mut triangles, &uses) else {
        return Ok(None);
    };
    let mut outward = Vec::with_capacity(shells.len());
    for members in shells {
        let shell: Vec<Corners> = members.iter().map(|index| triangles[*index]).collect();
        let volume = six_volumes(mesh, &shell)?;
        if !is_closed(&shell) || volume == 0.0 {
            return Ok(None);
        }
        outward.push(match volume > 0.0 {
            true => shell,
            false => shell.into_iter().map(flipped).collect(),
        });
    }
    Ok((!outward.is_empty()).then_some(outward))
}

/// A triangle with one corner two times has no area, and the kernel makes no face of it.
fn triangles_of(mesh: &Triangulation) -> Result<Vec<Corners>, String> {
    let all = (1..=mesh.nb_triangles()).map(|index| {
        let (a, b, c) = mesh
            .triangle(index)
            .map_err(|cause| cause.to_string())?
            .get();
        Ok([a, b, c])
    });
    let all: Vec<Corners> = all.collect::<Result<_, String>>()?;
    let has_area = |[a, b, c]: &Corners| a != b && b != c && c != a;
    Ok(all.into_iter().filter(has_area).collect())
}

fn flipped([a, b, c]: Corners) -> Corners {
    [a, c, b]
}

/// Each side as its two nodes in rising order; `true` when the triangle runs in that order.
fn sides([a, b, c]: Corners) -> [((i32, i32), bool); 3] {
    [(a, b), (b, c), (c, a)].map(|(from, to)| ((from.min(to), from.max(to)), from < to))
}

fn side_uses(triangles: &[Corners]) -> SideUses {
    let mut uses = SideUses::with_capacity(triangles.len() * 3 / 2);
    for (index, triangle) in triangles.iter().enumerate() {
        for (side, rises) in sides(*triangle) {
            let this = (index, rises);
            let entry = uses.entry(side);
            entry
                .and_modify(|known| match known.second {
                    Some(_) => known.has_more = true,
                    None => known.second = Some(this),
                })
                .or_insert(SideUse {
                    first: this,
                    second: None,
                    has_more: false,
                });
        }
    }
    uses
}

/// Walk over the common sides. A neighbor that runs along the side in the same direction is
/// turned; a shell that needs one triangle in both directions has only one side: no result.
fn shell_members(triangles: &mut [Corners], uses: &SideUses) -> Option<Vec<Vec<usize>>> {
    let (mut turned, mut shells) = (vec![None; triangles.len()], Vec::new());
    for first in 0..triangles.len() {
        if turned[first].is_none() {
            shells.push(walk_shell_component(first, triangles, uses, &mut turned)?);
        }
    }
    for (tri, turn) in triangles.iter_mut().zip(turned) {
        if turn == Some(true) {
            *tri = flipped(*tri);
        }
    }
    Some(shells)
}

fn walk_shell_component(
    first: usize,
    triangles: &[Corners],
    uses: &SideUses,
    turned: &mut [Option<bool>],
) -> Option<Vec<usize>> {
    turned[first] = Some(false);
    let (mut members, mut next) = (vec![first], 0);
    while let Some(&cur) = members.get(next) {
        next += 1;
        join_neighbors(cur, triangles, uses, turned, &mut members)?;
    }
    members.sort_unstable();
    Some(members)
}

fn join_neighbors(
    current: usize,
    triangles: &[Corners],
    uses: &SideUses,
    turned: &mut [Option<bool>],
    members: &mut Vec<usize>,
) -> Option<()> {
    let cur_turn = turned[current]?;
    for (side, rises) in sides(triangles[current]) {
        if let Some([one, two]) = uses.get(&side).and_then(SideUse::pair) {
            let (other, other_rises) = if one.0 == current { two } else { one };
            record_neighbor_turn(other, cur_turn ^ (rises == other_rises), turned, members)?;
        }
    }
    Some(())
}

fn record_neighbor_turn(
    other: usize,
    turn: bool,
    turned: &mut [Option<bool>],
    members: &mut Vec<usize>,
) -> Option<()> {
    if turned[other].is_some_and(|known| known != turn) {
        return None;
    }
    if turned[other].replace(turn).is_none() {
        members.push(other);
    }
    Some(())
}

/// Each side has exactly one use in each direction.
fn is_closed(shell: &[Corners]) -> bool {
    let uses = side_uses(shell);
    let mut pairs = uses.values().map(SideUse::pair);
    pairs.all(|pair| pair.is_some_and(|[one, two]| one.1 != two.1))
}

/// Six times the signed volume, from the first corner: a far shell must not lose digits.
fn six_volumes(mesh: &Triangulation, shell: &[Corners]) -> Result<f64, String> {
    let node = |idx| {
        mesh.node(idx)
            .map(|n| [n.x(), n.y(), n.z()])
            .map_err(|c| c.to_string())
    };
    let Some([first, ..]) = shell.first() else {
        return Ok(0.0);
    };
    let o = node(*first)?;
    let mut total = 0.0;
    for corners in shell {
        let [a, b, c] = [node(corners[0])?, node(corners[1])?, node(corners[2])?]
            .map(|p| crate::vec3::sub(p, o));
        total += crate::vec3::dot(a, crate::vec3::cross(b, c));
    }
    Ok(total)
}

#[cfg(test)]
#[path = "mesh_shells_tests.rs"]
mod tests;
