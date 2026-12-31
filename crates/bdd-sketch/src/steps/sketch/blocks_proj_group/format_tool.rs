// SPDX-License-Identifier: GPL-2.0-only
//! The command Show Format in the live window (#4430), and a line that has a format of its own.

use super::{block_props_tool as props, ops, placed_block};
use crate::{
    steps::expect,
    steps::sketch::{dimensions_group::line_tool, pick, view_colors},
    wait::wait_for,
    world::BddWorld,
};
use std::time::Duration;

const SHOW_TIME: Duration = Duration::from_millis(3000);
/// The line that the fixture has beside its rectangle: the first one in the sketch.
const SEPARATE_LINE: usize = 0;
/// The view around the line is this many times longer than the line.
const LINE_VIEW: f64 = 3.0;
/// The place on the line where the step looks for its color, away from its middle and its ends.
const COLORED_PART: f64 = 0.4;
/// The part of each half of the line that its point can cover.
const POINT_PART: f64 = 0.15;
/// Half of the side of the picture there, and its side, in pixels.
const COLOR_AREA: [i16; 2] = [15, 31];

/// Press Show Format in the ribbon.
///
/// # Example
/// `format_tool::toggle(world)`
pub(super) fn toggle(world: &mut BddWorld) {
    ops::open_folded_tool(world, "Format", "Show Format");
}

/// The application tells that it shows the assigned formats, or that it hides them.
///
/// # Example
/// `format_tool::formats_shown(world, true)`
pub(super) fn formats_shown(world: &BddWorld, shown: bool) {
    let seen = wait_for(SHOW_TIME, || (are_shown(world) == shown).then_some(()));
    assert!(seen.is_some(), "formats: expected shown = {shown}");
}

fn are_shown(world: &BddWorld) -> bool {
    let client = world.client().expect("wire client");
    let modes = client.sketch().format_modes().expect("sketch.formatModes");
    !modes.modes.suppress_format_overrides
}

/// Switch the formats on by the command. The document can show them already, and then the command
/// first hides them.
///
/// # Example
/// `format_tool::activate(world)`
pub(super) fn activate(world: &mut BddWorld) {
    if are_shown(world) {
        toggle(world);
        formats_shown(world, false);
    }
    toggle(world);
    formats_shown(world, true);
}

/// Choose the line type, the color, and the weight that new geometry gets.
///
/// # Example
/// `format_tool::set_creation_format(world, ["BORDER", "Blue", "3.99 mm"])`
pub(super) fn set_creation_format(world: &mut BddWorld, choices: [&str; 3]) {
    ops::open_folded_tool(world, "Format", "Geometry Format");
    for (list, choice) in [props::LINE_TYPE, props::COLOR, props::WEIGHT]
        .iter()
        .zip(choices)
    {
        choose(world, list, choice);
    }
}

fn choose(world: &mut BddWorld, list: &str, choice: &str) {
    props::choose(world, list, choice);
    expect::field_value(world, list, choice);
}

/// The separate line of the fixture gets a red, broken line with the window Geometry Format.
///
/// # Example
/// `format_tool::assign_to_line(world)`
pub(super) fn assign_to_line(world: &mut BddWorld) {
    look_at_line(world);
    pick::click(world, line_tool::curve(world, SEPARATE_LINE));
    expect::selected(world, 1);
    ops::open_folded_tool(world, "Format", "Geometry Format");
    choose(world, props::LINE_TYPE, "Dashed");
    choose(world, props::COLOR, "Red");
    ops::tap_key(world, "Escape");
    expect::panel_open(world, &["Geometry Format"], false);
}

fn look_at_line(world: &BddWorld) {
    let [from, to] = line_tool::ends(world, SEPARATE_LINE);
    let middle = [0, 1].map(|axis| (from[axis] + to[axis]) / 2.0);
    let length = (to[0] - from[0]).hypot(to[1] - from[1]);
    pick::look_at_area(world, middle, length * LINE_VIEW);
}

/// The separate line is red and broken, or it has the default look: a continuous purple line.
///
/// # Example
/// `format_tool::line_has_format(world, false)`
pub(super) fn line_has_format(world: &mut BddWorld, assigned: bool) {
    look_at_line(world);
    pick::click(world, pick::Target::Empty);
    expect::selected(world, 0);
    let ends = line_tool::ends(world, SEPARATE_LINE);
    placed_block::line_is_broken(world, ends.map(|end| inside(end, ends)), assigned);
    let color = if assigned {
        view_colors::RED
    } else {
        view_colors::PURPLE
    };
    line_is_colored(world, color);
}

/// A place near `end` on the line. The point at the end hides the pattern there.
fn inside(end: [f64; 2], [from, to]: [[f64; 2]; 2]) -> [f64; 2] {
    [0, 1].map(|axis| end[axis] + ((from[axis] + to[axis]) / 2.0 - end[axis]) * POINT_PART)
}

/// The area is longer than one gap of the broken line.
fn line_is_colored(world: &mut BddWorld, color: view_colors::Color) {
    let [from, to] = line_tool::ends(world, SEPARATE_LINE);
    let at = [0, 1].map(|axis| from[axis] + (to[axis] - from[axis]) * COLORED_PART);
    let [x, y] = pick::pixel_at(world, at);
    let [half, size] = COLOR_AREA;
    view_colors::area_shows(world, [x - half, y - half, size, size], color, true);
}
