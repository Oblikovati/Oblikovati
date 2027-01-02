// SPDX-License-Identifier: GPL-2.0-only
//! The poles and the knots of two objects that become one at a joint (#4405).

use crate::tolerances::{CONFUSION_TOL, DIRECTION_TOL};

type Pole = [f64; 4];

/// Rows of homogeneous poles across the joint, with the clamped knots across it from 0 to 1.
pub(super) struct PoleStrip {
    pub(super) degree: usize,
    pub(super) knots: Vec<f64>,
    pub(super) rows: Vec<Vec<Pole>>,
}

/// Join the last row of the first strip and the first row of the second one. Both have the same
/// degree. The parameter ranges of the parts have the ratio of `lengths`.
///
/// # Example
/// `let one = attached_strip([a, b], [2.0, 3.0], Some(0.0))?;`
pub(super) fn attached_strip(
    [mut a, mut b]: [PoleStrip; 2],
    lengths: [f64; 2],
    blend_bias: Option<f64>,
) -> Result<PoleStrip, String> {
    if lengths.iter().any(|length| *length <= CONFUSION_TOL) {
        return Err(format!(
            "attach lengths {lengths:?} cm: expected more than 0"
        ));
    }
    match_weights(&a, &mut b)?;
    let joint = lengths[0] / (lengths[0] + lengths[1]);
    a.knots.iter_mut().for_each(|knot| *knot *= joint);
    let second = |knot: f64| joint + knot * (1.0 - joint);
    b.knots.iter_mut().for_each(|knot| *knot = second(*knot));
    match blend_bias {
        None => Ok(connected(&a, &b)),
        Some(bias) => blended(&a, &b, bias),
    }
}

/// One factor on all weights does not change a shape, thus the second object gets the weights of
/// the first one at the joint. Different factors along the joint would change its shape.
fn match_weights(a: &PoleStrip, b: &mut PoleStrip) -> Result<(), String> {
    let ends = a.rows[a.rows.len() - 1].iter().zip(&b.rows[0]);
    let factors: Vec<f64> = ends.map(|(end, start)| end[3] / start[3]).collect();
    let is_same = |factor: &f64| (factor / factors[0] - 1.0).abs() <= DIRECTION_TOL;
    if !factors.iter().all(is_same) {
        return Err(format!(
            "attach weights with the ratios {factors:?} along the joint: expected one ratio"
        ));
    }
    for pole in b.rows.iter_mut().flatten() {
        *pole = pole.map(|value| value * factors[0]);
    }
    Ok(())
}

/// Both ends go to the middle between them, and the corner stays.
fn connected(a: &PoleStrip, b: &PoleStrip) -> PoleStrip {
    let (last, before) = a.rows.split_last().expect("a clamped strip has rows");
    let middle = between(last, &b.rows[0], 0.5);
    let rows = [before, &[middle], &b.rows[1..]].concat();
    PoleStrip {
        degree: a.degree,
        knots: joined_knots(a, b, 0),
        rows,
    }
}

/// The curvature is continuous from degree 3. Degree 2 has no free pole at the joint, thus it
/// gives a continuous tangent only.
fn blended(a: &PoleStrip, b: &PoleStrip, bias: f64) -> Result<PoleStrip, String> {
    let (degree, count) = (a.degree, a.rows.len());
    let (order, rows) = match degree {
        1 => return Err("a blend of degree 1: expected degree 2 or more, or type Connect".into()),
        2 => (1, [&a.rows[..count - 1], &b.rows[1..]].concat()),
        _ => {
            let ratio = 0.5 * (1.0 + bias);
            let middle = between(&beyond_first(a, b), &before_second(a, b), ratio);
            (2, [&a.rows[..count - 2], &[middle], &b.rows[2..]].concat())
        }
    };
    Ok(PoleStrip {
        degree,
        knots: joined_knots(a, b, order),
        rows,
    })
}

/// The knots of both parts. The joint has a knot of the multiplicity degree minus `order`, thus
/// the derivatives up to `order` are continuous there.
fn joined_knots(a: &PoleStrip, b: &PoleStrip, order: usize) -> Vec<f64> {
    let kept = a.knots.len() - 1 - order;
    [&a.knots[..kept], &b.knots[a.degree + 1..]].concat()
}

/// The pole at the joint when the first object continues without a change into the second part.
/// A pole is the blossom of its knots, which is linear in each of them.
fn beyond_first(a: &PoleStrip, b: &PoleStrip) -> Vec<Pole> {
    let (last, count) = (a.knots.len() - 1, a.rows.len());
    let (far, joint) = (a.knots[last - a.degree - 2], a.knots[last]);
    let next = b.knots[a.degree + 1];
    let ratio = (next - far) / (joint - far);
    between(&a.rows[count - 3], &a.rows[count - 2], ratio)
}

/// As [`beyond_first`], for the second object that continues into the first part.
fn before_second(a: &PoleStrip, b: &PoleStrip) -> Vec<Pole> {
    let (joint, far) = (b.knots[0], b.knots[a.degree + 2]);
    let previous = a.knots[a.knots.len() - a.degree - 2];
    let ratio = (far - previous) / (far - joint);
    between(&b.rows[2], &b.rows[1], ratio)
}

fn between(from: &[Pole], to: &[Pole], ratio: f64) -> Vec<Pole> {
    let pole = |(from, to): (&Pole, &Pole)| {
        std::array::from_fn(|axis| from[axis] + ratio * (to[axis] - from[axis]))
    };
    from.iter().zip(to).map(pole).collect()
}
