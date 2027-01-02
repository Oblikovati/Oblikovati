// SPDX-License-Identifier: GPL-2.0-only
//! A movement that changes no size, and the one that fits pairs of points best (#4405).
use super::symmetric_eigen::symmetric_eigen;
use crate::{tolerances::SINGULARITY_TOL, vec3};

type Vec3 = [f64; 3];

/// Points with a distance from one line of less than this part of their length do not tell the turn
/// around it. A click in the view has an error of this size.
const LINE_SHARE: f64 = 0.01; // tol:ratio — the width of points that are not on one line

/// A turn around the origin, and then a shift in cm.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct RigidPose {
    rows: [Vec3; 3],
    shift: Vec3,
}

impl RigidPose {
    pub(crate) const NONE: Self = Self {
        rows: [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]],
        shift: [0.0; 3],
    };

    /// Example: `let moved = pose.apply([1.0, 0.0, 0.0]);`
    pub(crate) fn apply(&self, at: Vec3) -> Vec3 {
        vec3::add(self.rows.map(|row| vec3::dot(row, at)), self.shift)
    }

    /// This movement, and then `next`.
    pub(crate) fn then(&self, next: &Self) -> Self {
        let column = |at: usize| self.rows.map(|row| row[at]);
        let row = |row: Vec3| std::array::from_fn(|at| vec3::dot(row, column(at)));
        Self {
            rows: next.rows.map(row),
            shift: next.apply(self.shift),
        }
    }

    /// The turn of the unit quaternion `[w, x, y, z]` that moves `from` to `to`.
    fn of_quaternion(quaternion: [f64; 4], [from, to]: [Vec3; 2]) -> Self {
        let rows = rows_of(quaternion);
        let shift = [0.0; 3];
        let turned = Self { rows, shift }.apply(from);
        Self {
            rows,
            shift: vec3::sub(to, turned),
        }
    }

    /// A turn around `centre` by the length of `turn` in radians, and a shift.
    ///
    /// Example: `let quarter = RigidPose::around([0.0; 3], [0.0, 0.0, FRAC_PI_2], [0.0; 3]);`
    pub(crate) fn around(centre: Vec3, turn: Vec3, shift: Vec3) -> Self {
        let (sin, cos) = (vec3::norm(turn) / 2.0).sin_cos();
        let axis = vec3::normalize(turn, SINGULARITY_TOL).unwrap_or([0.0; 3]);
        let [x, y, z] = vec3::scale(axis, sin);
        Self::of_quaternion([cos, x, y, z], [centre, vec3::add(centre, shift)])
    }

    /// The movement with the smallest sum of squares of the distances between the points of each pair
    /// `[from, to]`. It is the method of Horn (1987): the turn is the quaternion of the largest
    /// eigenvalue.
    ///
    /// Example: `let pose = RigidPose::of_pairs(&pairs)?;`
    pub(crate) fn of_pairs(pairs: &[[Vec3; 2]]) -> Result<Self, String> {
        let sides = [0, 1].map(|side| pairs.iter().map(|it| it[side]).collect::<Vec<_>>());
        if pairs.len() < 3 {
            return Err(format!(
                "expected 3 or more point pairs, got {}",
                pairs.len()
            ));
        }
        if sides.iter().any(|points| are_collinear(points)) {
            return Err("expected point pairs that are not collinear".into());
        }
        let centres = sides.each_ref().map(|points| centre_of(points));
        let (sizes, columns) = symmetric_eigen(turn_matrix(pairs, centres), 200);
        let largest = (1..4).fold(0, |m, at| if sizes[at] > sizes[m] { at } else { m });
        Ok(Self::of_quaternion(
            columns.map(|row| row[largest]),
            centres,
        ))
    }
}

/// The matrix of the turn of a unit quaternion.
fn rows_of([w, x, y, z]: [f64; 4]) -> [Vec3; 3] {
    let twice = |a: f64, b: f64| 2.0 * (a * b);
    let [xx, yy, zz] = [twice(x, x), twice(y, y), twice(z, z)];
    let [xy, xz, yz] = [twice(x, y), twice(x, z), twice(y, z)];
    let [wx, wy, wz] = [twice(w, x), twice(w, y), twice(w, z)];
    [
        [1.0 - (yy + zz), xy - wz, xz + wy],
        [xy + wz, 1.0 - (xx + zz), yz - wx],
        [xz - wy, yz + wx, 1.0 - (xx + yy)],
    ]
}

fn centre_of(points: &[Vec3]) -> Vec3 {
    let sum = points.iter().fold([0.0; 3], |sum, at| vec3::add(sum, *at));
    vec3::scale(sum, 1.0 / points.len() as f64)
}

/// The quadratic form of the unit quaternions whose largest value is at the best turn.
fn turn_matrix(pairs: &[[Vec3; 2]], centres: [Vec3; 2]) -> [[f64; 4]; 4] {
    let mut s = [[0.0; 3]; 3];
    for pair in pairs {
        let [from, to] = [0, 1].map(|side| vec3::sub(pair[side], centres[side]));
        for (row, size) in s.iter_mut().zip(from) {
            *row = vec3::add(*row, vec3::scale(to, size));
        }
    }
    let [[xx, xy, xz], [yx, yy, yz], [zx, zy, zz]] = s;
    [
        [xx + yy + zz, yz - zy, zx - xz, xy - yx],
        [yz - zy, xx - yy - zz, xy + yx, zx + xz],
        [zx - xz, xy + yx, yy - xx - zz, yz + zy],
        [xy - yx, zx + xz, yz + zy, zz - xx - yy],
    ]
}

fn are_collinear(points: &[Vec3]) -> bool {
    let farthest = |from: Vec3| {
        let gap = |at: &&Vec3| vec3::dist(**at, from);
        let found = points.iter().max_by(|a, b| gap(a).total_cmp(&gap(b)));
        found.copied().unwrap_or(from)
    };
    let end = farthest(points[0]);
    let along = vec3::sub(farthest(end), end);
    let length = vec3::norm(along);
    let width = |at: &Vec3| vec3::norm(vec3::cross(along, vec3::sub(*at, end))) / length;
    // Points at one place have no length, and then no width is a number.
    !points.iter().any(|at| width(at) > LINE_SHARE * length)
}

#[cfg(test)]
#[path = "rigid_pose_tests.rs"]
mod tests;
