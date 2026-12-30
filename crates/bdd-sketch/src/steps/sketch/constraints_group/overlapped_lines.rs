// SPDX-License-Identifier: GPL-2.0-only
//! Measure on two lines that can lie on each other (#4430): a click on the shared part always
//! selects the same line, thus each click goes to a part that only one line has.

use super::super::{
    dimensions_group::line_tool,
    measure_tool,
    pick::{self, Target},
};
use crate::world::BddWorld;

type Place = [f64; 2];

/// Lines nearer than this are on each other, in centimeters.
const SAME_LINE: f64 = 1e-6;
/// The view around a free part is this many times larger than the part.
const AROUND_PART: f64 = 2.0;

/// Start Measure and select the lines `[1, 0]` of the sketch, each at its own part.
///
/// # Example
/// `overlapped_lines::measure(world)`
pub(super) fn measure(world: &mut BddWorld) {
    pick::look_at_sketch(world);
    measure_tool::open(world);
    let lines = [0, 1].map(|number| line_tool::ends(world, number));
    for (selection, number) in [(1, 1), (2, 0)] {
        match free_part(lines[number], lines[1 - number]) {
            Some(part) => click_close(world, part),
            None => pick::click(world, line_tool::curve(world, number)),
        }
        measure_tool::reports(world, &[&format!("Selection {selection}: Curve")]);
    }
}

fn click_close(world: &mut BddWorld, part: [Place; 2]) {
    let middle = [0, 1].map(|axis| (part[0][axis] + part[1][axis]) / 2.0);
    let size = (part[1][0] - part[0][0]).hypot(part[1][1] - part[0][1]);
    pick::look_at_area(world, middle, size * AROUND_PART);
    pick::click(world, Target::At(middle));
}

/// The longest end part of `line` that `other` does not cover; `None` when they do not lie on each
/// other.
fn free_part(line: [Place; 2], other: [Place; 2]) -> Option<[Place; 2]> {
    let [(a, gap_a), (b, gap_b)] = other.map(|at| on_line(line, at));
    if gap_a.max(gap_b) > SAME_LINE {
        return None;
    }
    let (first, last) = (a.min(b), a.max(b));
    let free = if first > 1.0 - last {
        [0.0, first]
    } else {
        [last, 1.0]
    };
    let [from, to] = line;
    let place = |part: f64| [0, 1].map(|axis| from[axis] + (to[axis] - from[axis]) * part);
    (free[1] > free[0]).then(|| free.map(place))
}

/// The part of `line` that is nearest to `at`, from 0 to 1, and the distance to its direction.
fn on_line([from, to]: [Place; 2], at: Place) -> (f64, f64) {
    let along = [to[0] - from[0], to[1] - from[1]];
    let [x, y] = [at[0] - from[0], at[1] - from[1]];
    let length = along[0].hypot(along[1]);
    let part = (along[0] * x + along[1] * y) / length.powi(2);
    let gap = (along[0] * y - along[1] * x).abs() / length;
    (part.clamp(0.0, 1.0), gap)
}

#[cfg(test)]
mod tests {
    use super::free_part;

    #[test]
    fn the_free_part_is_the_longest_end_beside_the_other_line() {
        let line = [[0.0, 0.0], [10.0, 0.0]];
        assert_eq!(
            free_part(line, [[12.0, 0.0], [2.0, 0.0]]),
            Some([[0.0, 0.0], [2.0, 0.0]])
        );
        assert_eq!(
            free_part(line, [[1.0, 0.0], [7.5, 0.0]]),
            Some([[7.5, 0.0], [10.0, 0.0]])
        );
    }

    #[test]
    fn a_line_beside_or_below_the_other_line_has_no_free_part() {
        let line = [[0.0, 0.0], [10.0, 0.0]];
        assert_eq!(free_part(line, [[0.0, 1.0], [10.0, 0.0]]), None);
        assert_eq!(free_part(line, [[-1.0, 0.0], [11.0, 0.0]]), None);
    }
}
