// SPDX-License-Identifier: GPL-2.0-only
//! The Split command in the live window (#4430). The pointer selects the part to divide, and the
//! Measure panel gives the size of each part.

use super::common;
use crate::{
    steps::{
        expect,
        sketch::{
            dimensions_group::{line_tool, round_tool},
            measure_tool,
            pick::{self, Target},
        },
    },
    wait::wait_for,
    world::BddWorld,
};
use std::time::Duration;

const TITLE: &str = "Split";
const EDIT_TIME: Duration = Duration::from_secs(2);

/// Start Split and wait for its panel.
///
/// # Example
/// `split_tool::open(world)`
pub(super) fn open(world: &mut BddWorld) {
    pick::look_at_sketch(world);
    common::invoke_tool(world, "Sketch.Split");
    expect::panel_open(world, &[TITLE], true);
}

/// Start Split and click `target`.
///
/// # Example
/// `split_tool::select(world, split_tool::round_side(world, 1.0))`
pub(super) fn select(world: &mut BddWorld, target: Target) {
    open(world);
    pick::click(world, target);
}

/// A place on the upper side (`up` = 1.0) or the lower side (`up` = -1.0) of the first circle or
/// arc. It is not the top, because Measure takes the middle point of an arc there.
///
/// # Example
/// `split_tool::round_side(world, -1.0)`
pub(super) fn round_side(world: &BddWorld, up: f64) -> Target {
    let rows = common::active_sketch_entities(world);
    let mut round = rows
        .iter()
        .filter(|row| ["circle", "arc"].contains(&row.kind.as_str()));
    let round = round
        .next()
        .unwrap_or_else(|| panic!("sketch: expected a circle or an arc, got {rows:?}"));
    let [x, y] = common::entity_points_cm(round)[0];
    Target::At([x + 0.6 * round.radius, y + 0.8 * up * round.radius])
}

/// The center of the first circle, in centimeters.
///
/// # Example
/// `split_tool::circle_center(world)`
pub(super) fn circle_center(world: &BddWorld) -> [f64; 2] {
    let rows = common::active_sketch_entities(world);
    let circle = rows.iter().find(|row| row.kind == "circle");
    let circle = circle.unwrap_or_else(|| panic!("sketch: expected a circle, got {rows:?}"));
    common::entity_points_cm(circle)[0]
}

/// End Split, and measure only `target`.
///
/// # Example
/// `split_tool::leave_and_measure(world, split_tool::round_side(world, 1.0))`
pub(super) fn leave_and_measure(world: &mut BddWorld, target: Target) {
    round_tool::leave(world);
    measure_tool::select(world, &[target]);
}

/// Close Measure, and take back the last edit (`redo` = false) or do it again.
///
/// # Example
/// `split_tool::step_history(world, true)`
pub(super) fn step_history(world: &mut BddWorld, redo: bool) {
    if !measure_tool::rows(world).is_empty() {
        measure_tool::close(world);
    }
    let before = curve_count(world);
    if redo {
        common::redo_step(world);
    } else {
        common::undo_step(world);
    }
    // The checks that follow compare the curves, thus a missing change is not hidden here.
    let _ = wait_for(EDIT_TIME, || (curve_count(world) != before).then_some(()));
}

/// How many curves the sketch has.
///
/// # Example
/// `split_tool::curve_count(world)`
pub(super) fn curve_count(world: &BddWorld) -> usize {
    let rows = common::active_sketch_entities(world);
    rows.iter().filter(|row| row.kind != "point").count()
}

/// The middle of the left one of the lines.
///
/// # Example
/// `split_tool::left_line(world)`
pub(super) fn left_line(world: &BddWorld) -> Target {
    let rows = common::active_sketch_entities(world);
    let count = rows.iter().filter(|row| row.kind == "line").count();
    let start = |number: usize| {
        let ends = line_tool::ends(world, number);
        ends[0][0].min(ends[1][0])
    };
    let left = (0..count).min_by(|a, b| start(*a).total_cmp(&start(*b)));
    let ends = line_tool::ends(world, left.expect("sketch: expected a line"));
    Target::At([0, 1].map(|axis| (ends[0][axis] + ends[1][axis]) / 2.0))
}
