// SPDX-License-Identifier: GPL-2.0-only
//! A source line, its tangent arc and the line after it, made in one session (#4430).

use super::super::{
    dimensions_group::line_tool,
    format_text_group::precise_tool,
    pick::{self, Target},
    shared::open_ribbon_tool,
    shared_asserts::{active_sketch_entities, entity_points_cm},
};
use super::{line_draw, rect_shape::gap_mm, rect_tool};
use crate::{steps::expect, wait::wait_for, world::BddWorld};
use std::time::Duration;

type Place = [f64; 2];

const TOOL: &str = "Tangent Arc";
/// The arc of the scenario: its radius and center in centimeters, and its sweep in degrees.
const RADIUS: f64 = 0.258;
const CENTER: Place = [0.1203, 3.8923];
const SWEEP: f64 = 93.27;
/// The length of the line after the arc, in centimeters. The scenario does not give it.
const FOLLOWING: f64 = 0.3;
const MM_PER_CM: f64 = 10.0;
/// The width of the view, in centimeters, that shows the chain.
const VIEW: f64 = 2.0;
/// A label can start this many pixels beside the text of the first row.
const COLUMN: i16 = 8;
const MENU_TIME: Duration = Duration::from_secs(3);
/// The name of the check box of the heads-up display, and the page that has it.
const HUD: &str = "HUD";
const PAGE: &str = "Sketch";

/// The end of the arc that starts at `start` in the direction `along`, and its direction there.
/// The arc turns to the side where its center is nearest to `center`.
fn arc_end(start: Place, along: Place, center: Place) -> (Place, Place) {
    let middle = |side: f64| {
        [
            start[0] - side * along[1] * RADIUS,
            start[1] + side * along[0] * RADIUS,
        ]
    };
    let is_left = gap_mm(middle(1.0), center) < gap_mm(middle(-1.0), center);
    let side = if is_left { 1.0 } else { -1.0 };
    let (sin, cos) = (side * SWEEP.to_radians()).sin_cos();
    let turn = |[x, y]: Place| [x * cos - y * sin, x * sin + y * cos];
    let hub = middle(side);
    let spoke = turn([start[0] - hub[0], start[1] - hub[1]]);
    ([hub[0] + spoke[0], hub[1] + spoke[1]], turn(along))
}

/// The end of the source line nearest to the arc, and the direction of the line there.
fn source_end(world: &BddWorld) -> (Place, Place) {
    let ends = line_tool::ends(world, 0);
    let is_first = gap_mm(ends[0], CENTER) < gap_mm(ends[1], CENTER);
    let [far, near] = if is_first { [ends[1], ends[0]] } else { ends };
    let length = gap_mm(far, near) / MM_PER_CM;
    (near, [0, 1].map(|axis| (near[axis] - far[axis]) / length))
}

fn type_place(world: &mut BddWorld, at: Place) {
    precise_tool::open(world);
    // Four places are more exact than Measure shows, and no longer than its field.
    let [x, y] = at.map(|part| format!("{:.4}", part * MM_PER_CM));
    precise_tool::enter(world, "X", [&x, &y]);
}

fn draw_arc(world: &mut BddWorld, start: Place, end: Place) {
    rect_tool::choose_beside(world, "Center Arc", TOOL);
    pick::click(world, Target::At(start));
    expect::status(world, &["Select end of arc"]);
    type_place(world, end);
    expect::sketch_has(world, "arc", 1);
    rect_tool::leave(world);
}

/// Add the arc and the line after it to the source line, each with its own command.
///
/// # Example
/// `line_arc_history::add_chain(world)`
pub(super) fn add_chain(world: &mut BddWorld) {
    let (start, along) = source_end(world);
    let (end, onward) = arc_end(start, along, CENTER);
    pick::look_at_area(world, end, VIEW);
    draw_arc(world, start, end);
    line_draw::start(world);
    pick::click(world, Target::At(end));
    let last = [0, 1].map(|axis| end[axis] + onward[axis] * FOLLOWING);
    pick::click(world, Target::At(last));
    line_draw::added(world, 1);
    rect_tool::leave(world);
    expect::dimensions_needed(world, 28);
}

/// The sketch has `arcs` arcs and `lines` lines, and each one has its points.
///
/// # Example
/// `line_arc_history::has(world, 1, 2)`
pub(super) fn has(world: &BddWorld, arcs: usize, lines: usize) {
    let count = || {
        let rows = active_sketch_entities(world);
        let drawn = rows.iter().filter(|row| !entity_points_cm(row).is_empty());
        let kinds: Vec<_> = drawn.map(|row| row.kind.as_str()).collect();
        ["arc", "line"].map(|kind| kinds.iter().filter(|it| **it == kind).count())
    };
    wait_for(MENU_TIME, || (count() == [arcs, lines]).then_some(()));
    assert_eq!(count(), [arcs, lines], "arcs and lines of the sketch");
}

/// Right-click Undo, which lists what it can take back.
///
/// # Example
/// `line_arc_history::open_history(world)`
pub(in crate::steps::sketch) fn open_history(world: &mut BddWorld) {
    let undo = world.find_widget("Undo").expect("the Undo command");
    let [left, top, width, height] = undo.bounds.expect("the place of Undo");
    let at = [left + width / 2, top + height / 2];
    world.right_click_at(at).expect("right-click Undo");
    expect::text_shown(world, &["History Browser"]);
}

/// The open history starts with `labels`, from the top to the bottom.
///
/// # Example
/// `line_arc_history::lists(world, &["Create Line", "Create Tangent Arc"])`
pub(in crate::steps::sketch) fn lists(world: &BddWorld, labels: &[&str]) {
    let nodes = world.query_widgets().expect("query widgets");
    let mut rows: Vec<_> = nodes
        .iter()
        // The tabs of the ribbon are below Undo too.
        .filter(|node| !node.role.contains("tab"))
        .filter_map(|node| Some((node.bounds?, node.name.as_str())))
        .collect();
    let browser = rows
        .iter()
        .find(|(_, name)| name.starts_with("History Browser"));
    let [left, top, ..] = browser.expect("the history of Undo").0;
    // The labels start below the first row of the list, in one column with it.
    rows.retain(|([x, y, ..], _)| *y > top && (x - left).abs() <= COLUMN);
    rows.sort_by_key(|([_, y, ..], _)| *y);
    let found: Vec<_> = rows.iter().map(|(_, name)| *name).collect();
    assert!(
        found.starts_with(labels),
        "history of Undo: expected {labels:?} first, got {found:?}"
    );
}

/// Open the page of Application Options that has the heads-up display.
///
/// # Example
/// `line_arc_history::open_hud_page(world)`
pub(super) fn open_hud_page(world: &mut BddWorld) {
    open_ribbon_tool(world, "Tools", "Application Options");
    super::common::click_ui(world, PAGE);
    expect::text_shown(world, &[HUD]);
}

/// Switch the heads-up display on or off, and accept.
///
/// # Example
/// `line_arc_history::set_hud(world, false)`
pub(super) fn set_hud(world: &mut BddWorld, is_on: bool) {
    open_hud_page(world);
    expect::widget_checked(world, &[HUD], !is_on);
    super::common::click_ui(world, HUD);
    expect::widget_checked(world, &[HUD], is_on);
    super::common::click_ui(world, "OK");
}

#[cfg(test)]
mod tests {
    use super::{RADIUS, SWEEP, arc_end};
    use crate::steps::sketch::primitives_group::rect_shape::gap_mm;

    #[test]
    fn arc_turns_to_the_side_of_its_center() {
        for center in [[0.0, RADIUS], [0.0, -RADIUS]] {
            let (end, along) = arc_end([0.0, 0.0], [1.0, 0.0], center);
            assert!((gap_mm(end, center) - RADIUS * 10.0).abs() < 1e-9);
            assert!((along[0] - SWEEP.to_radians().cos()).abs() < 1e-9);
            assert_eq!(along[1] > 0.0, center[1] > 0.0);
        }
    }
}
