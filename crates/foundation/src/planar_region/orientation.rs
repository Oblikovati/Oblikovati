// SPDX-License-Identifier: GPL-2.0-only
//! The exact orientation of three points (J. R. Shewchuk, "Adaptive Precision Floating-Point
//! Arithmetic and Fast Robust Geometric Predicates", 1997).

use std::cmp::Ordering;

/// `Greater` when `c` is on the left of the line from `a` to `b`, `Equal` when it is on the line.
/// The sign is exact when no product goes out of the range of `f64`.
pub(super) fn orientation(a: [f64; 2], b: [f64; 2], c: [f64; 2]) -> Ordering {
    let left = (a[0] - c[0]) * (b[1] - c[1]);
    let right = (a[1] - c[1]) * (b[0] - c[0]);
    let determinant = left - right;
    // tol:parametric — (3 + 16 u) u with u = 2^-53 bounds the rounding error of the determinant.
    let bound = (3.0 + 8.0 * f64::EPSILON) * (f64::EPSILON / 2.0) * (left.abs() + right.abs());
    if determinant.abs() > bound {
        return determinant.total_cmp(&0.0);
    }
    exact_sign([
        (a[0], b[1]),
        (-a[1], b[0]),
        (b[0], c[1]),
        (-b[1], c[0]),
        (c[0], a[1]),
        (-c[1], a[0]),
    ])
}

/// The sign of a sum of products, from an expansion without rounding.
fn exact_sign(products: [(f64, f64); 6]) -> Ordering {
    let mut expansion = Vec::with_capacity(12);
    for (a, b) in products {
        let high = a * b;
        grow(&mut expansion, a.mul_add(b, -high));
        grow(&mut expansion, high);
    }
    // The last component is larger than the sum of all others.
    let sign = expansion.last().copied().unwrap_or(0.0);
    sign.partial_cmp(&0.0).unwrap_or(Ordering::Equal)
}

/// Add one value to an expansion whose components do not overlap and increase in magnitude.
fn grow(expansion: &mut Vec<f64>, value: f64) {
    let mut carry = value;
    let mut kept = 0;
    for at in 0..expansion.len() {
        let part = expansion[at];
        let sum = carry + part;
        let virtual_part = sum - carry;
        let error = (carry - (sum - virtual_part)) + (part - virtual_part);
        carry = sum;
        if error != 0.0 {
            expansion[kept] = error;
            kept += 1;
        }
    }
    expansion.truncate(kept);
    if carry != 0.0 {
        expansion.push(carry);
    }
}
