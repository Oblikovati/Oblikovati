// SPDX-License-Identifier: GPL-2.0-only
//! The command Show Format in the live window (#4430), and a line that has a format of its own.

use super::{block_props_tool as props, ops, placed_block};
use crate::{
    steps::expect,
    steps::sketch::{
        dimensions_group::line_tool,
        format_text_group::format_tool::{apply_loaded, choose},
        pick, view_colors,
    },
    wait::wait_for,
    world::BddWorld,
};
use std::time::Duration;

const WINDOW: &str = "Geometry Format";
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

/// Load the line type from the definition file and choose the color and the weight. Without a
/// selected curve, these become the format of new geometry.
///
/// # Example
/// `format_tool::set_creation_format(world, ["BORDER", "Blue", "3.99 mm"])`
pub(super) fn set_creation_format(world: &mut BddWorld, [line_type, color, weight]: [&str; 3]) {
    expect::selected(world, 0);
    ops::open_folded_tool(world, "Format", WINDOW);
    apply_loaded(world, line_type);
    choose(world, props::COLOR, color);
    choose(world, props::WEIGHT, weight);
    close(world);
}

fn close(world: &mut BddWorld) {
    ops::tap_key(world, "Escape");
    expect::panel_open(world, &[WINDOW], false);
}

/// Give the selected curves the color of this name.
///
/// # Example
/// `format_tool::assign_color(world, "Red")`
pub(super) fn assign_color(world: &mut BddWorld, color: &str) {
    ops::open_folded_tool(world, "Format", WINDOW);
    choose(world, props::COLOR, color);
    close(world);
}

/// The separate line of the fixture gets a red, broken line with the window Geometry Format.
///
/// # Example
/// `format_tool::assign_to_line(world)`
pub(super) fn assign_to_line(world: &mut BddWorld) {
    look_at_line(world);
    pick::click(world, line_tool::curve(world, SEPARATE_LINE));
    expect::selected(world, 1);
    ops::open_folded_tool(world, "Format", WINDOW);
    choose(world, props::LINE_TYPE, "Dashed");
    choose(world, props::COLOR, "Red");
    close(world);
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
    line_shows(world, ends, assigned.then_some(view_colors::RED));
}

/// The view shows the line between `ends` as a broken line in `assigned`, or with the default look.
///
/// # Example
/// `format_tool::line_shows(world, [[0.0, 0.0], [1.0, 0.0]], Some(view_colors::BLUE))`
pub(super) fn line_shows(
    world: &mut BddWorld,
    ends: [[f64; 2]; 2],
    assigned: Option<view_colors::Color>,
) {
    placed_block::line_is_broken(world, ends.map(|end| inside(end, ends)), assigned.is_some());
    line_has_color(world, ends, assigned);
}

/// A place near `end` on the line. The point at the end hides the pattern there.
fn inside(end: [f64; 2], [from, to]: [[f64; 2]; 2]) -> [f64; 2] {
    [0, 1].map(|axis| end[axis] + ((from[axis] + to[axis]) / 2.0 - end[axis]) * POINT_PART)
}

/// The line between `ends` has the color `assigned`, or the default purple. The area is longer than
/// one gap of the broken line.
///
/// # Example
/// `format_tool::line_has_color(world, [[0.0, 0.0], [1.0, 0.0]], None)`
pub(super) fn line_has_color(
    world: &mut BddWorld,
    [from, to]: [[f64; 2]; 2],
    assigned: Option<view_colors::Color>,
) {
    let color = assigned.unwrap_or(view_colors::PURPLE);
    let at = [0, 1].map(|axis| from[axis] + (to[axis] - from[axis]) * COLORED_PART);
    let [x, y] = pick::pixel_at(world, at);
    let [half, size] = COLOR_AREA;
    view_colors::area_shows(world, [x - half, y - half, size, size], color, true);
}
