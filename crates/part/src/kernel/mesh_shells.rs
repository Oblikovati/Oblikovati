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
    let mut turned: Vec<Option<bool>> = vec![None; triangles.len()];
    let mut shells = Vec::new();
    for first in 0..triangles.len() {
        if turned[first].is_some() {
            continue;
        }
        turned[first] = Some(false);
        let mut members = vec![first];
        let mut next = 0;
        while let Some(current) = members.get(next).copied() {
            next += 1;
            join_neighbors(current, triangles, uses, (&mut turned, &mut members))?;
        }
        members.sort_unstable();
        shells.push(members);
    }
    for (triangle, turn) in triangles.iter_mut().zip(turned) {
        if turn == Some(true) {
            *triangle = flipped(*triangle);
        }
    }
    Some(shells)
}

fn join_neighbors(
    current: usize,
    triangles: &[Corners],
    uses: &SideUses,
    (turned, members): (&mut [Option<bool>], &mut Vec<usize>),
) -> Option<()> {
    for (side, rises) in sides(triangles[current]) {
        let Some([one, two]) = uses.get(&side).and_then(SideUse::pair) else {
            continue;
        };
        let (other, other_rises) = if one.0 == current { two } else { one };
        let turn = turned[current]? ^ (rises == other_rises);
        match turned[other] {
            Some(known) if known != turn => return None,
            Some(_) => {}
            None => {
                turned[other] = Some(turn);
                members.push(other);
            }
        }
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
    let node = |index| {
        let node = mesh.node(index).map_err(|cause| cause.to_string())?;
        Ok::<_, String>([node.x(), node.y(), node.z()])
    };
    let Some([first, ..]) = shell.first() else {
        return Ok(0.0);
    };
    let origin = node(*first)?;
    let mut total = 0.0;
    for corners in shell {
        let [mut a, mut b, mut c] = [node(corners[0])?, node(corners[1])?, node(corners[2])?];
        for axis in 0..3 {
            a[axis] -= origin[axis];
            b[axis] -= origin[axis];
            c[axis] -= origin[axis];
        }
        total += a[0] * (b[1] * c[2] - b[2] * c[1])
            + a[1] * (b[2] * c[0] - b[0] * c[2])
            + a[2] * (b[0] * c[1] - b[1] * c[0]);
    }
    Ok(total)
}

#[cfg(test)]
#[path = "mesh_shells_tests.rs"]
mod tests;
