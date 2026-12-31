// SPDX-License-Identifier: GPL-2.0-only
//! The lines of the hourglass fixture of Copy and Move (#4430): one line above four connected ones.

use super::super::{
    dimensions_group::line_tool,
    pick::{self, Target},
    shared_asserts::active_sketch_entities,
};
use super::{
    rotate_state::Place,
    rotate_tool,
    shift_tool::{self, COPY},
};
use crate::world::BddWorld;

/// The displacement of the pair in the scenarios of Copy, in centimeters.
pub(super) const PAIR_SHIFT: Place = [0.0, 1.0];
/// Two ends of lines nearer than this, in centimeters, are one corner.
const SAME_CM: f64 = 1.0e-6; // tol:test

/// The numbers of the highest line without a neighbour, and of the lowest line of the hourglass.
///
/// # Example
/// `let [upper, lower] = hourglass::pair(world);`
pub(super) fn pair(world: &BddWorld) -> [usize; 2] {
    let rows = active_sketch_entities(world);
    let count = rows.iter().filter(|row| row.kind == "line").count();
    let lines: Vec<[Place; 2]> = (0..count)
        .map(|line| line_tool::ends(world, line))
        .collect();
    pair_of(&lines)
}

fn pair_of(lines: &[[Place; 2]]) -> [usize; 2] {
    let height = |number: &usize| lines[*number][0][1] + lines[*number][1][1];
    let by_height = |a: &usize, b: &usize| height(a).total_cmp(&height(b));
    let (joined, alone): (Vec<usize>, Vec<usize>) =
        (0..lines.len()).partition(|number| has_neighbour(lines, *number));
    let upper = alone.into_iter().max_by(by_height);
    let lower = joined.into_iter().min_by(by_height);
    let missing = || format!("hourglass: expected a separate and a connected line in {lines:?}");
    [upper, lower].map(|line| line.unwrap_or_else(|| panic!("{}", missing())))
}

fn has_neighbour(lines: &[[Place; 2]], number: usize) -> bool {
    let near = |a: &Place, b: &Place| (a[0] - b[0]).hypot(a[1] - b[1]) < SAME_CM;
    let mut others = lines
        .iter()
        .enumerate()
        .filter(|(other, _)| *other != number);
    others.any(|(_, line)| {
        line.iter()
            .any(|a| lines[number].iter().any(|b| near(a, b)))
    })
}

/// Click the separate line and the lower edge, one after the other.
///
/// # Example
/// `hourglass::pick_pair(world)`
pub(super) fn pick_pair(world: &mut BddWorld) {
    let pair = pair(world);
    rotate_tool::pick_lines(world, &pair);
}

/// Click the separate line and its left end as the base point.
///
/// # Example
/// `hourglass::pick_upper_and_base(world, shift_tool::MOVE)`
pub(super) fn pick_upper_and_base(world: &mut BddWorld, panel: &str) {
    let [upper, _] = pair(world);
    rotate_tool::pick_lines(world, &[upper]);
    let [base, _] = line_tool::ends(world, upper);
    shift_tool::pick_base(world, panel, base);
}

/// Click the base point at the left end of the separate line, and the end point `by` centimeters
/// away.
///
/// # Example
/// `hourglass::place(world, shift_tool::COPY, [0.0, 1.0])`
pub(super) fn place(world: &mut BddWorld, panel: &str, by: Place) {
    let [upper, _] = pair(world);
    let [base, _] = line_tool::ends(world, upper);
    shift_tool::pick_base(world, panel, base);
    shift_tool::pick_end(world, by);
}

/// Copy the pair with Copy, see the copies, and end the command.
///
/// # Example
/// `hourglass::copy_pair(world)`
pub(super) fn copy_pair(world: &mut BddWorld) {
    shift_tool::open(world, COPY);
    pick_pair(world);
    place(world, COPY, PAIR_SHIFT);
    shift_tool::is_copied(world);
    shift_tool::finish(world);
}

/// Both lines of the pair have the color of the selection.
///
/// # Example
/// `hourglass::pair_is_selected(world)`
pub(super) fn pair_is_selected(world: &mut BddWorld) {
    // A line below the pointer is green, also when it is selected.
    pick::hover(world, Target::Empty);
    for number in pair(world) {
        let [from, to] = line_tool::ends(world, number);
        let place = [0, 1].map(|axis| from[axis] + (to[axis] - from[axis]) * 0.35);
        pick::has_selection_color(world, place, true);
    }
}

#[cfg(test)]
mod tests {
    use super::pair_of;

    #[test]
    fn the_separate_line_and_the_lower_edge_are_the_pair() {
        let corners = [[-1.0, 1.0], [1.0, 1.0], [-1.0, -1.0], [1.0, -1.0]];
        let edge = |from: usize, to: usize| [corners[from], corners[to]];
        let upper = [[-1.0, 3.0], [1.0, 3.0]];
        let lines = [upper, edge(0, 1), edge(1, 2), edge(2, 3), edge(3, 0)];
        assert_eq!(pair_of(&lines), [0, 3]);
    }
}
