// SPDX-License-Identifier: GPL-2.0-only
//! The connected shells of a mesh, and their orientation (#4405).
use super::{MeshError, TriangleMesh, canonical_edge, nearest::distance_to_triangle};
use std::collections::BTreeMap;

/// The triangles at each side of a mesh. A side has its lower vertex first.
pub(super) type Sides = BTreeMap<(usize, usize), Vec<usize>>;

/// Example: `let open = sides(&mesh.triangles).values().filter(|at| at.len() == 1).count();`
pub(super) fn sides(triangles: &[[usize; 3]]) -> Sides {
    let mut found = Sides::new();
    for (index, &[a, b, c]) in triangles.iter().enumerate() {
        for (from, to) in [(a, b), (b, c), (c, a)] {
            found
                .entry(canonical_edge(from, to))
                .or_default()
                .push(index);
        }
    }
    found
}

/// Items that are in the same group after a sequence of joins.
pub(super) struct Groups(Vec<usize>);

impl Groups {
    pub(super) fn new(count: usize) -> Self {
        Self((0..count).collect())
    }

    /// The lowest item of the group of `item`.
    pub(super) fn first(&mut self, mut item: usize) -> usize {
        while self.0[item] != item {
            self.0[item] = self.0[self.0[item]];
            item = self.0[item];
        }
        item
    }

    pub(super) fn join(&mut self, one: usize, other: usize) {
        let [a, b] = [self.first(one), self.first(other)];
        self.0[a.max(b)] = a.min(b);
    }
}

/// The number of the shell of each triangle. Triangles with a common side are in one shell, and
/// the shells have the order of their first triangles.
///
/// Example: `let is_first: Vec<bool> = shell_numbers(&mesh).iter().map(|at| *at == 0).collect();`
pub(crate) fn shell_numbers(mesh: &TriangleMesh) -> Vec<usize> {
    let count = mesh.triangles.len();
    let mut groups = Groups::new(count);
    for at_side in sides(&mesh.triangles).values() {
        for pair in at_side.windows(2) {
            groups.join(pair[0], pair[1]);
        }
    }
    let mut numbers = BTreeMap::new();
    let number = |triangle| {
        let next = numbers.len();
        *numbers.entry(groups.first(triangle)).or_insert(next)
    };
    (0..count).map(number).collect()
}

/// The shell with the triangle that is nearest to `at`.
///
/// Example: `let clicked = nearest_shell(&mesh, [2.0, 2.0, 4.0]);`
pub(crate) fn nearest_shell(mesh: &TriangleMesh, at: [f64; 3]) -> Option<usize> {
    let gaps = mesh.triangles.iter().enumerate().map(|(index, corners)| {
        let gap = distance_to_triangle(corners.map(|corner| mesh.vertices[corner]), at);
        (gap, index)
    });
    let (_, nearest) = gaps.min_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1)))?;
    Some(shell_numbers(mesh)[nearest])
}

/// The mesh with the opposite normals on one shell, or on all shells when `shell` is `None`.
///
/// Example: `let inside_out = reversed_shells(&mesh, Some(0))?;`
pub(crate) fn reversed_shells(
    mesh: &TriangleMesh,
    shell: Option<usize>,
) -> Result<TriangleMesh, MeshError> {
    mesh.validate()?;
    if mesh.triangles.is_empty() {
        return Err(MeshError::InvalidMesh("Empty mesh".into()));
    }
    let numbers = shell_numbers(mesh);
    check_shell(shell, &numbers)?;
    let mut reversed = mesh.clone();
    for (corners, number) in reversed.triangles.iter_mut().zip(numbers) {
        if shell.is_none_or(|shell| shell == number) {
            corners.swap(1, 2);
        }
    }
    Ok(reversed)
}

fn check_shell(shell: Option<usize>, numbers: &[usize]) -> Result<(), MeshError> {
    let count = numbers.iter().max().map_or(0, |last| last + 1);
    let Some(shell) = shell.filter(|shell| *shell >= count) else {
        return Ok(());
    };
    Err(MeshError::InvalidParameter(format!(
        "mesh shell {shell}: expected a number less than {count}"
    )))
}

#[cfg(test)]
#[path = "shells_tests.rs"]
mod tests;
