// SPDX-License-Identifier: GPL-2.0-only
//! The Point command with Precise Input in the live window (#4430). Each step uses the mouse and
//! the keys, and then compares the points of the sketch and the texts of the view.

use super::super::{
    measure_tool,
    pick::{self, Target},
    primitives_group::{point_tool, rect_tool},
    shared::{click_ui, open_ribbon_tool, press_ctrl, tap_key, type_value},
    shared_asserts::active_sketch_entities,
};
use crate::{a11y::A11yNode, steps::expect, wait::wait_for, world::BddWorld};
pub(crate) use oblikovati_bdd_core::steps::sketch::format_text_group::precise_tool::{
    CHANGE_TIME, MM_PER_CM, Place, SAME_CM, TRIAD_NOTE, TYPED, ends_of, is_same, point_is_there,
    points,
};

pub(in crate::steps::sketch) const WINDOW: &str = "Precise Input";
pub(in crate::steps::sketch) const MODE_LIST: &str = "Coordinate mode";
const FIRST_MODE: &str = "X and Y coordinate";
const TOOL: &str = "Point";

const TRIAD: &str = "Coordinate triad";
/// The window tells the triad to screen readers this far to the right of and below its center.
const TRIAD_OFFSET: i16 = 10;
/// From the top of a window to the middle of its title, in pixels.
const TITLE_MIDDLE: i16 = 10;
const PROMPT: &str = "Select center point";

/// Start Point from the ribbon. Its prompt in the scenarios is that of the Center Point format.
pub(super) fn start(world: &mut BddWorld) {
    point_tool::set_format(world, true);
    if active_sketch_entities(world).len() <= 1 {
        pick::look_at_area(world, [0.0; 2], rect_tool::EMPTY_VIEW);
    }
    world.sketch.entity_count = points(world).len();
    open_ribbon_tool(world, "Sketch", TOOL);
    expect::status(world, &[PROMPT]);
}

/// Ask for Precise Input in the additional commands of the Create panel. The window shows when a
/// tool can take a position.
pub(in crate::steps::sketch) fn ask(world: &mut BddWorld) {
    click_ui(world, "More Create commands");
    expect::text_shown(world, &[WINDOW]);
    click_ui(world, WINDOW);
}

/// Open Precise Input in its first mode, and remember the place of the triad.
pub(in crate::steps::sketch) fn open(world: &mut BddWorld) {
    ask(world);
    choose_first_mode(world);
}

/// Put the pointer on the window and see all its rows. Auto Fade is a choice of the user that an
/// earlier scenario can leave on, and then the window shows only its values without the pointer.
///
/// # Example
/// `precise_tool::point_at_window(world)`
pub(in crate::steps::sketch) fn point_at_window(world: &mut BddWorld) {
    expect::panel_open(world, &[WINDOW], true);
    let nodes = world.query_widgets().expect("query widgets");
    let is_window = |node: &&A11yNode| node.role == "dialog" && node.name == WINDOW;
    let bounds = nodes.iter().find(is_window).and_then(|node| node.bounds);
    let [left, top, width, _] = bounds.expect("the place of Precise Input");
    // The title is visible in each state of the window, and it takes no click of a tool.
    let title = [left + width / 2, top + TITLE_MIDDLE];
    world.hover_at(title).expect("pointer over Precise Input");
    expect::text_shown(world, &[MODE_LIST]);
}

/// Click the control `label` of the window, also when the window hides it without the pointer.
///
/// # Example
/// `precise_tool::press(world, "Reset to Origin")`
pub(in crate::steps::sketch) fn press(world: &mut BddWorld, label: &str) {
    point_at_window(world);
    click_ui(world, label);
}

/// The window opens or is open. Choose its first mode, and remember the place of the triad.
pub(in crate::steps::sketch) fn choose_first_mode(world: &mut BddWorld) {
    // The window keeps the mode of the user, thus an earlier scenario can leave another one.
    press(world, MODE_LIST);
    click_ui(world, FIRST_MODE);
    let [x, y] = triad(world);
    world
        .sketch
        .kv
        .insert(TRIAD_NOTE.into(), format!("{x},{y}"));
}

/// The window is on the screen now.
pub(super) fn is_open(world: &BddWorld) -> bool {
    let nodes = world.query_widgets().expect("query widgets");
    nodes.iter().any(|node| node.name == "Reposition Triad")
}

/// The pixel of the center of the triad.
pub(in crate::steps::sketch) fn triad(world: &BddWorld) -> [i16; 2] {
    let node = world.find_widget(TRIAD).expect("the coordinate triad");
    let [x, y, ..] = node.bounds.expect("the place of the coordinate triad");
    [x - TRIAD_OFFSET, y - TRIAD_OFFSET]
}

/// The triad is, or is not, at the place where it was when the window opened.
pub(super) fn triad_is_at_start(world: &BddWorld, at_start: bool) {
    let noted = world
        .sketch
        .kv
        .get(TRIAD_NOTE)
        .expect("an earlier triad")
        .clone();
    let is_right = || {
        let [x, y] = triad(world);
        ((format!("{x},{y}") == noted) == at_start).then_some(())
    };
    let done = wait_for(CHANGE_TIME, is_right);
    done.unwrap_or_else(|| {
        let now = triad(world);
        panic!("triad: expected at {noted} = {at_start}, got {now:?}")
    });
}

/// Select a row of the reference list or of the options list.
pub(in crate::steps::sketch) fn choose_reference(world: &mut BddWorld, from: &str, to: &str) {
    press(world, &format!("{from} reference"));
    expect::text_shown(world, &[to]);
    click_ui(world, to);
    expect::text_shown(world, &[&format!("{to} reference")]);
}

/// Type the two values and press Enter. The field `first` gets the click.
pub(in crate::steps::sketch) fn enter(world: &mut BddWorld, first: &str, values: [&str; 2]) {
    click_ui(world, first);
    press_ctrl(world, 'a');
    type_value(world, values[0]);
    tap_key(world, "Tab");
    // The window takes the first value when its field loses the focus.
    expect::field_value(world, first, values[0]);
    type_value(world, values[1]);
    tap_key(world, "Return");
}

/// Both fields are empty, and the command waits for the next point.
pub(super) fn fields_are_empty(world: &BddWorld) {
    expect::field_value(world, "X", "");
    expect::field_value(world, "Y", "");
    expect::status(world, &[PROMPT]);
}

/// The sketch has `count` points more than at the start of the command.
pub(super) fn has_new_points(world: &BddWorld, count: usize) {
    let wanted = world.sketch.entity_count + count;
    let done = wait_for(CHANGE_TIME, || {
        (points(world).len() == wanted).then_some(())
    });
    done.unwrap_or_else(|| {
        let found = points(world);
        panic!("points: expected {wanted}, got {found:?}")
    });
}

/// End the command with Escape. Its window and its panel close.
pub(super) fn leave(world: &mut BddWorld) {
    tap_key(world, "Escape");
    is_closed(world);
}

/// Close the window with the row of its options list.
///
/// # Example
/// `precise_tool::close(world)`
pub(in crate::steps::sketch) fn close(world: &mut BddWorld) {
    press(world, "Options");
    expect::text_shown(world, &["Pin Mini-Toolbar Position"]);
    click_ui(world, "Close");
    expect::panel_open(world, &[WINDOW], false);
}

/// The panel of Point and the window are away, and the status is Ready.
pub(super) fn is_closed(world: &BddWorld) {
    expect::panel_open(world, &[TOOL, WINDOW], false);
    expect::text_absent(world, &[TRIAD]);
    expect::status(world, &["Ready"]);
}

/// Point still asks for a place, while the window and the triad are away.
pub(super) fn only_tool_is_open(world: &BddWorld) {
    expect::panel_open(world, &[WINDOW], false);
    expect::text_absent(world, &[TRIAD]);
    expect::panel_open(world, &[TOOL], true);
    expect::status(world, &[PROMPT]);
}

/// Click the point at `at` with Measure and compare the global position in millimeters.
pub(super) fn measured_at(world: &mut BddWorld, at: Place, global: &str) {
    let place = at.map(|part| part / MM_PER_CM);
    measure_tool::select(world, &[Target::At(place)]);
    measure_tool::reports(world, &[&format!("Point ({global}) mm")]);
}

/// The end of the only line that is farther from the origin, in centimeters.
pub(super) fn line_end(world: &BddWorld) -> Place {
    let entities = active_sketch_entities(world);
    let mut lines = entities.iter().filter(|entity| entity.kind == "line");
    let line = lines.next().expect("one line in the sketch");
    assert!(
        lines.next().is_none(),
        "expected one line, got {entities:?}"
    );
    let ends = ends_of(line);
    let far = |at: &Place| at[0].hypot(at[1]);
    let end = ends.into_iter().max_by(|a, b| far(a).total_cmp(&far(b)));
    let end = end.expect("the ends of the line");
    assert!(far(&end) > SAME_CM, "expected an end away from the origin");
    end
}
