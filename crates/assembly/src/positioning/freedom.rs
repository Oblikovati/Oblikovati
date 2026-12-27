// SPDX-License-Identifier: GPL-2.0-only
//! The motions that the relations leave, from the null space of their derivatives.

use super::{
    system::{Handle, System},
    vector::{Vec3, cross, dot, minus, plus, scaled},
};
use crate::tolerances::FREEDOM_RANK_TOL;
use oblikovati_solve::linalg::{ColumnPivotedQr, DenseMatrix};
use std::collections::BTreeMap;

/// All small motions that keep the relations of one system satisfied.
pub(crate) struct Freedom {
    /// Orthonormal vectors over the variables of the system.
    basis: Vec<Vec<f64>>,
    handles: BTreeMap<u64, Handle>,
}

/// The motions of one component. A turn about an axis beside the centre counts as a turn only.
#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct BodyFreedom {
    pub(crate) shifts: Vec<Vec3>,
    pub(crate) turns: Vec<Vec3>,
    /// A point that stays in place in all turns, when there is one; else the nearest to that.
    pub(crate) center: Vec3,
}

impl Freedom {
    pub(crate) fn of(system: &System<'_>) -> Result<Self, String> {
        let count = system.variable_count();
        let evaluation = system.evaluate()?;
        let rows: Vec<Vec<f64>> = evaluation
            .jacobian()
            .iter()
            .filter_map(|row| normalized(row, 0.0))
            .collect();
        Ok(Self {
            basis: null_space(&rows, count)?,
            handles: system.handles.clone(),
        })
    }

    pub(crate) fn count(&self) -> usize {
        self.basis.len()
    }

    /// The part of `motion` that the relations do not fix.
    pub(crate) fn share(&self, motion: &[f64]) -> Vec<f64> {
        let mut sum = vec![0.0; motion.len()];
        for free in &self.basis {
            let size = product(motion, free);
            let parts = sum.iter_mut().zip(free);
            parts.for_each(|(value, along)| *value += size * along);
        }
        sum
    }

    /// The motions of `body`, whatever the other components do.
    pub(crate) fn body(&self, body: u64) -> BodyFreedom {
        let Some(handle) = self.handles.get(&body) else {
            return BodyFreedom::default();
        };
        let twists = self.basis.iter().map(|motion| handle.twist(motion));
        split(&independent(twists.map(Vec::from).collect()), handle)
    }

    /// The number of independent motions of `b` against `a`, measured at the point `at`.
    pub(crate) fn between(&self, a: u64, b: u64, at: Vec3) -> usize {
        let reach = [a, b]
            .into_iter()
            .filter_map(|body| self.handles.get(&body));
        let reach = reach.map(|handle| handle.reach).fold(1.0_f64, f64::max);
        let motion = |body: u64, vector: &[f64]| match self.handles.get(&body) {
            Some(handle) => handle.motion_at(vector, at),
            None => [[0.0; 3]; 2],
        };
        let differences = self.basis.iter().map(|vector| {
            let ([va, wa], [vb, wb]) = (motion(a, vector), motion(b, vector));
            let turn = scaled(minus(wb, wa), reach);
            [minus(vb, va), turn].concat()
        });
        independent(differences.collect()).len()
    }
}

impl Handle {
    /// The six numbers of this component in a vector over all variables.
    fn twist(&self, motion: &[f64]) -> [f64; 6] {
        std::array::from_fn(|i| motion[self.first() + i])
    }

    /// The velocity of the point `at` and the turn rate.
    fn motion_at(&self, motion: &[f64], at: Vec3) -> [Vec3; 2] {
        let [x, y, z, u, v, w] = self.twist(motion);
        let turn = scaled([u, v, w], 1.0 / self.reach);
        [plus([x, y, z], cross(turn, minus(at, self.pivot))), turn]
    }
}

/// The vector of unit length, or `None` when it is not longer than `limit`.
fn normalized(row: &[f64], limit: f64) -> Option<Vec<f64>> {
    let size = norm(row);
    (size > limit).then(|| row.iter().map(|value| value / size).collect())
}

fn norm(row: &[f64]) -> f64 {
    row.iter().fold(0.0_f64, |sum, value| sum.hypot(*value))
}

fn product(a: &[f64], b: &[f64]) -> f64 {
    a.iter().zip(b).map(|(x, y)| x * y).sum()
}

fn null_space(rows: &[Vec<f64>], count: usize) -> Result<Vec<Vec<f64>>, String> {
    if rows.is_empty() {
        let unit = |at: usize| (0..count).map(|i| f64::from(u8::from(i == at))).collect();
        return Ok((0..count).map(unit).collect());
    }
    let matrix = DenseMatrix::new(count, rows.to_vec()).map_err(|cause| cause.to_string())?;
    let factor = ColumnPivotedQr::factor(&matrix.transpose(), FREEDOM_RANK_TOL);
    let basis = factor.and_then(|factor| factor.nullspace_basis());
    basis.map_err(|cause| cause.to_string())
}

/// An orthonormal basis of `vectors`: the longest remaining vector is next, and the first of two
/// equal ones. The limit is absolute, because the input has the scale of unit motions.
pub(crate) fn independent(mut vectors: Vec<Vec<f64>>) -> Vec<Vec<f64>> {
    let mut basis: Vec<Vec<f64>> = Vec::new();
    loop {
        let sizes = vectors.iter().map(|vector| norm(vector)).enumerate();
        let longest = sizes.fold((0, 0.0), |best, next| match next.1 > best.1 {
            true => next,
            false => best,
        });
        let next = vectors.get(longest.0);
        let Some(next) = next.and_then(|vector| normalized(vector, FREEDOM_RANK_TOL)) else {
            return basis;
        };
        vectors.iter_mut().for_each(|vector| remove(vector, &next));
        basis.push(next);
    }
}

/// Take the part along the unit vector `axis` out of `vector`.
fn remove(vector: &mut [f64], axis: &[f64]) {
    let size = product(vector, axis);
    let parts = vector.iter_mut().zip(axis);
    parts.for_each(|(value, along)| *value -= size * along);
}

/// Separate the twists of one component into pure shifts and turns.
fn split(twists: &[Vec<f64>], handle: &Handle) -> BodyFreedom {
    let (rest, screws) = extract_screws(twists);
    let shifts = independent(rest.iter().map(|t| t[..3].to_vec()).collect());
    let turns: Vec<Vec<f64>> = screws.iter().map(|s| s[3..].to_vec()).collect();
    BodyFreedom {
        center: still_point(&screws, &shifts, handle),
        shifts: along_world(&shifts),
        turns: along_world(&independent(turns)),
    }
}

fn extract_screws(twists: &[Vec<f64>]) -> (Vec<Vec<f64>>, Vec<Vec<f64>>) {
    let (mut rest, mut screws) = (twists.to_vec(), Vec::<Vec<f64>>::new());
    while let Some(at) = strongest_turn(&rest) {
        let screw = rest.swap_remove(at);
        let size = norm(&screw[3..]);
        let screw: Vec<f64> = screw.iter().map(|v| v / size).collect();
        for other in rest.iter_mut().chain(&mut screws) {
            let share = product(&other[3..], &screw[3..]);
            other
                .iter_mut()
                .zip(&screw)
                .for_each(|(v, a)| *v -= share * a);
        }
        screws.push(screw);
    }
    (rest, screws)
}

fn strongest_turn(twists: &[Vec<f64>]) -> Option<usize> {
    let sizes = twists.iter().map(|twist| norm(&twist[3..])).enumerate();
    let strongest = sizes.fold((0, 0.0), |best, next| match next.1 > best.1 {
        true => next,
        false => best,
    });
    (strongest.1 > FREEDOM_RANK_TOL).then_some(strongest.0)
}

/// The point with the least velocity in all turns, after the free shifts are taken out. For turns
/// `w` with the velocity `v` at the pivot, the normal equations are
/// `sum(|w|^2 I - w w^T) x = sum(w x v)`, and they are diagonal in an orthonormal set of turns.
fn still_point(screws: &[Vec<f64>], shifts: &[Vec<f64>], handle: &Handle) -> Vec3 {
    let turns = independent(screws.iter().map(|s| s[3..].to_vec()).collect());
    let right = turns.iter().fold([0.0; 3], |acc, turn| {
        plus(acc, turn_moment(turn, screws, shifts, handle.reach))
    });
    let count = turns.len() as f64;
    let (mut offset, mut beside) = ([0.0; 3], right);
    for turn in turns.iter().map(|t| vector(t)) {
        let share = dot(right, turn);
        beside = minus(beside, scaled(turn, share));
        if count > 1.0 {
            offset = plus(offset, scaled(turn, share / (count - 1.0)));
        }
    }
    plus(
        handle.pivot,
        plus(offset, scaled(beside, 1.0 / count.max(1.0))),
    )
}

fn turn_moment(turn: &[f64], screws: &[Vec<f64>], shifts: &[Vec<f64>], reach: f64) -> Vec3 {
    let mut velocity = vec![0.0; 3];
    for screw in screws {
        let share = product(turn, &screw[3..]) / product(&screw[3..], &screw[3..]);
        velocity
            .iter_mut()
            .zip(&screw[..3])
            .for_each(|(v, a)| *v += share * a * reach);
    }
    shifts.iter().for_each(|shift| remove(&mut velocity, shift));
    cross(vector(turn), vector(&velocity))
}

fn vector(values: &[f64]) -> Vec3 {
    [values[0], values[1], values[2]]
}

/// A basis of the same space that follows the axes of the assembly as far as possible.
fn along_world(basis: &[Vec<f64>]) -> Vec<Vec3> {
    let world = (0..3).map(|axis| {
        let shares = basis.iter().map(|direction| (direction, direction[axis]));
        shares.fold(vec![0.0; 3], |mut sum, (direction, share)| {
            let parts = sum.iter_mut().zip(direction);
            parts.for_each(|(value, along)| *value += share * along);
            sum
        })
    });
    independent(world.collect())
        .iter()
        .map(|axis| vector(axis))
        .collect()
}

/// For each relation in order: true when it takes no motion that the relations before it left.
pub(crate) fn repeated(system: &System<'_>) -> Result<Vec<bool>, String> {
    let evaluation = system.evaluate()?;
    let mut basis: Vec<Vec<f64>> = Vec::new();
    let mut result = Vec::new();
    for range in evaluation.source_rows() {
        let rows = evaluation.jacobian()[range.clone()].iter();
        let mut rows: Vec<Vec<f64>> = rows.filter_map(|row| normalized(row, 0.0)).collect();
        for row in &mut rows {
            // The second pass removes the rounding of the first one.
            (0..2).for_each(|_| basis.iter().for_each(|axis| remove(row, axis)));
        }
        let new = independent(rows);
        result.push(new.is_empty() && !range.is_empty());
        basis.extend(new);
    }
    Ok(result)
}
