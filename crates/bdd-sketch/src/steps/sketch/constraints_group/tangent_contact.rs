// SPDX-License-Identifier: GPL-2.0-only
//! The contact of a Tangent relation (#4430). A mark and a moved curve do not tell that the curves
//! touch, thus these checks measure it.

use super::relation_tool;
use crate::steps::sketch::dimensions_group::line_tool;
use crate::steps::sketch::shared_asserts::active_sketch_entities;
use crate::steps::sketch::trace;
use crate::world::BddWorld;

type Place = [f64; 2];

/// A line and a round curve nearer than this, in centimeters, touch.
const CONTACT_CM: f64 = 1.0e-5; // tol:test

/// The radius of the first curve of `kind`, in centimeters.
fn radius_of(world: &BddWorld, kind: &str) -> f64 {
    let rows = active_sketch_entities(world);
    let row = rows.iter().find(|row| row.kind == kind);
    let row = row.unwrap_or_else(|| panic!("sketch: expected a {kind:?}, got {rows:?}"));
    row.radius
}

/// The distance from `at` to the line through both ends, also when the segment ends before it.
fn distance_to_line(at: Place, [from, to]: [Place; 2]) -> f64 {
    let along = [to[0] - from[0], to[1] - from[1]];
    let beside = along[0] * (at[1] - from[1]) - along[1] * (at[0] - from[0]);
    beside.abs() / along[0].hypot(along[1])
}

/// The line through the first line of the sketch touches the first circle or arc.
///
/// # Example
/// `tangent_contact::line_touches(world, "circle")`
pub(super) fn line_touches(world: &BddWorld, kind: &str) {
    let center = relation_tool::center_of(world, kind);
    let apart = distance_to_line(center, line_tool::ends(world, 0));
    let radius = radius_of(world, kind);
    assert!(
        (apart - radius).abs() < CONTACT_CM,
        "line: expected it {radius} cm from the center of the {kind}, got {apart} cm"
    );
}

/// The first arc is larger than each arc at the start of the command.
///
/// # Example
/// `tangent_contact::arc_is_larger(world)`
pub(super) fn arc_is_larger(world: &BddWorld) {
    let before = trace::start(world).into_iter();
    let before = before.filter(|shape| shape.kind == "arc");
    let before = before.map(|shape| shape.radius).fold(0.0, f64::max);
    let now = radius_of(world, "arc");
    assert!(
        now > before + CONTACT_CM,
        "arc: expected a radius over {before} cm, got {now} cm"
    );
}

#[cfg(test)]
mod tests {
    use super::distance_to_line;

    #[test]
    fn a_line_goes_on_after_its_ends() {
        assert_eq!(distance_to_line([9.0, 3.0], [[0.0, 0.0], [2.0, 0.0]]), 3.0);
    }
}
