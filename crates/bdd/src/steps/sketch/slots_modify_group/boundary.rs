// SPDX-License-Identifier: GPL-2.0-only
//! The horizontal line of the Trim and Extend fixtures, and the lines that it can touch (#4430).

use super::common::{active_sketch_entities, entity_points_cm};
use crate::{
    steps::sketch::{
        measure_tool,
        pick::{self, Target},
    },
    wait::wait_for,
    world::BddWorld,
};
use std::time::Duration;

type Place = [f64; 2];
type Ends = [Place; 2];

const CHANGE_TIME: Duration = Duration::from_secs(3);
/// Two places are equal when they are nearer than this, in centimeters.
const SAME_CM: f64 = 1.0e-5; // tol:test
/// The contract gives a size with three digits after the point, in millimeters.
const ROUNDED_MM: f64 = 6.0e-4; // tol:test
/// A part of the line that is away from its ends and from each boundary.
const ON_LINE: f64 = 0.25;

/// The horizontal line from left to right, and all other lines.
fn lines(world: &BddWorld) -> (Ends, Vec<Ends>) {
    let rows = active_sketch_entities(world);
    let of_kind = rows.iter().filter(|row| row.kind == "line");
    let ends = of_kind.filter_map(|row| Ends::try_from(entity_points_cm(row)).ok());
    let (level, others): (Vec<Ends>, Vec<Ends>) =
        ends.partition(|[from, to]| (from[1] - to[1]).abs() < SAME_CM);
    let [[from, to]] = level[..] else {
        panic!("sketch: expected one horizontal line, got {level:?}");
    };
    let line = if from[0] <= to[0] {
        [from, to]
    } else {
        [to, from]
    };
    (line, others)
}

/// The places where the boundaries cross the continuation of the horizontal line, from left to
/// right.
fn crossings([start, _]: Ends, boundaries: &[Ends]) -> Vec<f64> {
    let across = boundaries.iter().map(|[from, to]| {
        let part = (start[1] - from[1]) / (to[1] - from[1]);
        from[0] + (to[0] - from[0]) * part
    });
    let mut places: Vec<f64> = across.collect();
    places.sort_by(f64::total_cmp);
    places
}

fn settles(world: &BddWorld, wanted: &str, fits: impl Fn(Ends, &[f64]) -> bool) {
    let settled = wait_for(CHANGE_TIME, || {
        let (line, boundaries) = lines(world);
        fits(line, &crossings(line, &boundaries)).then_some(())
    });
    assert!(
        settled.is_some(),
        "horizontal line: expected {wanted}, got the lines {:?} (cm)",
        lines(world)
    );
}

/// The right end of the line is on the boundary `number`, which counts from the left.
///
/// # Example
/// `boundary::is_reached(world, 0)`
pub(super) fn is_reached(world: &BddWorld, number: usize) {
    settles(
        world,
        &format!("its right end on the boundary {number}"),
        |line, places| {
            let place = places.get(number);
            place.is_some_and(|place| (line[1][0] - place).abs() < SAME_CM)
        },
    );
}

/// The right end of the line does not reach a boundary.
///
/// # Example
/// `boundary::is_short(world)`
pub(super) fn is_short(world: &BddWorld) {
    settles(world, "a gap at its right end", |line, places| {
        places
            .first()
            .is_some_and(|place| line[1][0] < place - SAME_CM)
    });
}

/// The line has the length `millimetres`.
///
/// # Example
/// `boundary::is_long(world, 12.767)`
pub(super) fn is_long(world: &BddWorld, millimetres: f64) {
    settles(world, &format!("{millimetres} mm"), |[from, to], _| {
        ((to[0] - from[0]) * 10.0 - millimetres).abs() < ROUNDED_MM
    });
}

/// The place in the middle between the first two boundaries, on the line or on its continuation.
///
/// # Example
/// `pick::click(world, boundary::between(world))`
pub(super) fn between(world: &BddWorld) -> Target {
    let (line, boundaries) = lines(world);
    match crossings(line, &boundaries)[..] {
        [near, far, ..] => Target::At([(near + far) / 2.0, line[0][1]]),
        ref found => panic!("boundaries: expected two or more, got {found:?}"),
    }
}

/// Close an earlier report, and measure the horizontal line.
///
/// # Example
/// `boundary::measure(world)`
pub(super) fn measure(world: &mut BddWorld) {
    close_report(world);
    pick::look_at_sketch(world);
    let ([from, to], _) = lines(world);
    let at = [from[0] + (to[0] - from[0]) * ON_LINE, from[1]];
    measure_tool::select(world, &[Target::At(at)]);
}

/// Close the report of Measure when it is open.
///
/// # Example
/// `boundary::close_report(world)`
pub(super) fn close_report(world: &mut BddWorld) {
    if !measure_tool::rows(world).is_empty() {
        measure_tool::close(world);
    }
}

#[cfg(test)]
mod tests {
    use super::crossings;

    #[test]
    fn boundaries_cross_the_line_from_left_to_right() {
        let line = [[0.0, 1.0], [1.0, 1.0]];
        let diagonal = [[2.0, 0.0], [4.0, 2.0]];
        let vertical = [[2.0, 0.0], [2.0, 5.0]];
        assert_eq!(crossings(line, &[diagonal, vertical]), [2.0, 3.0]);
    }
}
