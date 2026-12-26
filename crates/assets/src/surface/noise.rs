// SPDX-License-Identifier: GPL-2.0-only
//! Repeatable noise: the same place gives the same value on each computer.

/// A value from 0 to 1 for one point of the grid.
fn grid_value([x, y, z]: [i64; 3]) -> f64 {
    let mixed = (x as u32).wrapping_mul(0x9E37_79B1)
        ^ (y as u32).wrapping_mul(0x85EB_CA77)
        ^ (z as u32).wrapping_mul(0xC2B2_AE3D);
    let mixed = (mixed ^ (mixed >> 15)).wrapping_mul(0x2C1B_3C6D);
    let mixed = (mixed ^ (mixed >> 12)).wrapping_mul(0x297A_2D39);
    f64::from(mixed ^ (mixed >> 15)) / f64::from(u32::MAX)
}

/// Smooth noise from 0 to 1 with one feature for each unit of length.
pub(super) fn smooth(point: [f64; 3]) -> f64 {
    let cell = point.map(f64::floor);
    let share: [f64; 3] = std::array::from_fn(|axis| ease(point[axis] - cell[axis]));
    (0..8_usize)
        .map(|corner| {
            let step: [usize; 3] = std::array::from_fn(|axis| (corner >> axis) & 1);
            let grid = std::array::from_fn(|axis| cell[axis] as i64 + step[axis] as i64);
            let weight: f64 = (0..3)
                .map(|axis| {
                    if step[axis] == 1 {
                        share[axis]
                    } else {
                        1.0 - share[axis]
                    }
                })
                .product();
            weight * grid_value(grid)
        })
        .sum()
}

pub(super) fn ease(share: f64) -> f64 {
    let share = share.clamp(0.0, 1.0);
    share * share * (3.0 - 2.0 * share)
}

/// The noise of a `Noise Type` list; `Regular` has one level.
pub(super) fn of_type(name: &str, point: [f64; 3], levels: f64) -> f64 {
    if name == "Regular" {
        return smooth(point);
    }
    let is_folded = name == "Turbulence";
    let (mut sum, mut total, mut weight, mut scale) = (0.0, 0.0, 1.0, 1.0);
    for _ in 0..levels.round().clamp(1.0, 10.0) as usize {
        let value = smooth(point.map(|it| it * scale));
        let folded = if is_folded {
            (2.0 * value - 1.0).abs()
        } else {
            value
        };
        sum += weight * folded;
        total += weight;
        weight *= 0.5;
        scale *= 2.0;
    }
    sum / total
}

/// Spread the values between `low` and `high` over 0 to 1.
pub(super) fn between(value: f64, low: f64, high: f64) -> f64 {
    if high <= low {
        return if value < low { 0.0 } else { 1.0 };
    }
    ((value - low) / (high - low)).clamp(0.0, 1.0)
}
