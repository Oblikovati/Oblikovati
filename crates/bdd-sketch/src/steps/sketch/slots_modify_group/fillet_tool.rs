// SPDX-License-Identifier: GPL-2.0-only
//! The Fillet panel of a sketch in the live window (#4430): the switch for an own radius, and the
//! radius dimensions that it makes.

use super::common;
use crate::{
    steps::{expect, sketch::assertions},
    world::BddWorld,
};

/// Measured sizes have three decimals, in millimeters.
const ROUNDED_MM: f64 = 0.0006;

/// Turn on the control with the equal sign: each next fillet then has its own radius.
///
/// # Example
/// `fillet_tool::make_fillets_independent(world)`
pub(super) fn make_fillets_independent(world: &mut BddWorld) {
    common::click_ui(world, "Equal");
    expect::widget_checked(world, &["Equal"], true);
}

/// The radius dimensions of the sketch have the sizes `expected` in millimeters, in rising order.
///
/// # Example
/// `fillet_tool::has_radius_sizes(world, &[0.5, 2.0])`
pub(super) fn has_radius_sizes(world: &BddWorld, expected: &[f64]) {
    let sketch = common::active_sketch_index(world);
    let rows = assertions::sketch_dimensions(world, sketch).into_iter();
    let radii = rows.filter(|row| row.kind == "radius");
    let mut sizes: Vec<_> = radii.map(|row| row.value * 10.0).collect();
    sizes.sort_by(f64::total_cmp);
    let same = |(size, wanted): (&f64, &f64)| (size - wanted).abs() < ROUNDED_MM;
    let fits = sizes.len() == expected.len() && sizes.iter().zip(expected).all(same);
    assert!(
        fits,
        "radius dimensions: expected {expected:?} mm, got {sizes:?} mm"
    );
}
