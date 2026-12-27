// SPDX-License-Identifier: GPL-2.0-only
//! A freeform cage whose smooth surface goes through a grid of points of another surface (#4395).
use super::resolve_mesh_subd::{CageTuple, build_grid_quads, sample_patch_grid};
use crate::{
    surfacing::primary_surfaces::{NurbsSurfacePatch, coons::COONS_CORNER_TOLERANCE},
    vec3,
};

/// More faces than this in one direction make a cage that nobody can edit by hand.
const MOST_FACES: usize = 64;

/// Make a cage with `faces` along the length and the width of `patch`.
///
/// The smooth surface of a regular cage is at (1, 4, 1) / 6 of three neighbors in each direction,
/// and its ends are fixed. The cage points come from this rule, thus the smooth surface goes
/// through the points of the patch.
pub(crate) fn grid_cage(
    patch: &NurbsSurfacePatch,
    [length, width]: [usize; 2],
) -> Result<CageTuple, String> {
    let allowed = 1..=MOST_FACES;
    if !allowed.contains(&length) || !allowed.contains(&width) {
        return Err(format!(
            "freeform faces {length} x {width}: expected 1 to {MOST_FACES} in each direction"
        ));
    }
    let [rows, columns] = [length + 1, width + 1];
    let mut points = sample_patch_grid(patch, rows, columns);
    require_four_corners(&points, columns)?;
    for row in points.chunks_mut(columns) {
        go_through_points(row);
    }
    for column in 0..columns {
        column_through_points(&mut points, columns, column);
    }
    Ok((points, build_grid_quads(rows, columns)))
}

fn column_through_points(points: &mut [[f64; 3]], columns: usize, column: usize) {
    let line = points.iter().skip(column).step_by(columns);
    let mut line: Vec<_> = line.copied().collect();
    go_through_points(&mut line);
    for (row, point) in line.into_iter().enumerate() {
        points[row * columns + column] = point;
    }
}

fn require_four_corners(points: &[[f64; 3]], columns: usize) -> Result<(), String> {
    let last = points.len() - 1;
    let corners = [0, columns - 1, last, last + 1 - columns].map(|index| points[index]);
    let is_near = |a: usize, b: usize| {
        vec3::norm(vec3::sub(corners[a], corners[b])) <= COONS_CORNER_TOLERANCE
    };
    let pairs = [(0, 1), (1, 2), (2, 3), (3, 0), (0, 2), (1, 3)];
    match pairs.iter().any(|(a, b)| is_near(*a, *b)) {
        true => Err(format!(
            "surface with the corners {corners:?}: expected four different corners"
        )),
        false => Ok(()),
    }
}

/// Solve `p[i-1] + 4 p[i] + p[i+1] = 6 q[i]` for the points between the fixed ends.
fn go_through_points(line: &mut [[f64; 3]]) {
    let last = line.len() - 1;
    if last < 2 {
        return;
    }
    let mut factors = vec![0.0; line.len()];
    for index in 1..last {
        let pivot = 4.0 - factors[index - 1];
        let before = line[index - 1];
        let end = if index + 1 == last {
            line[last]
        } else {
            [0.0; 3]
        };
        for axis in 0..3 {
            line[index][axis] = (6.0 * line[index][axis] - before[axis] - end[axis]) / pivot;
        }
        factors[index] = if index + 1 == last { 0.0 } else { 1.0 / pivot };
    }
    for index in (1..last).rev() {
        let after = line[index + 1];
        for axis in 0..3 {
            line[index][axis] -= factors[index] * after[axis];
        }
    }
}

#[cfg(test)]
#[path = "freeform_grid_tests.rs"]
mod tests;
