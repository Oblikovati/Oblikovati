// SPDX-License-Identifier: GPL-2.0-only
//! The Point command with Precise Input in the live window (#4430). Each step uses the mouse and
//! the keys, and then compares the points of the sketch and the texts of the view.

use super::super::{
    measure_tool,
    pick::{self, Target},
    primitives_group::rect_tool,
    shared::{click_ui, open_ribbon_tool, press_ctrl, tap_key, type_value},
    shared_asserts::active_sketch_entities,
};
use crate::{steps::expect, wait::wait_for, world::BddWorld};
use oblikovati_api::wire::SketchEntityInfo;
use std::time::Duration;

type Place = [f64; 2];

pub(in crate::steps::sketch) const WINDOW: &str = "Precise Input";
pub(in crate::steps::sketch) const MODE_LIST: &str = "Coordinate mode";
const FIRST_MODE: &str = "X and Y coordinate";
const TOOL: &str = "Point";
/// The place of the scenarios, in millimeters.
pub(super) const TYPED: Place = [5.0, 6.0];
const TRIAD: &str = "Coordinate triad";
/// The window tells the triad to screen readers this far to the right of and below its center.
const TRIAD_OFFSET: i16 = 10;
const PROMPT: &str = "Select center point";
const CHANGE_TIME: Duration = Duration::from_millis(3000);
/// The scenario state has the pixel of the triad under this name.
const TRIAD_NOTE: &str = "triad_pixel";
// tol:spatial a typed position goes through no solver; this is far below the shown digits, in cm.
const SAME_CM: f64 = 1e-6;
const MM_PER_CM: f64 = 10.0;

/// The defining points of an entity, in centimeters.
fn ends_of(entity: &SketchEntityInfo) -> Vec<Place> {
    let points = entity.points.iter().flatten().flatten();
    points
        .filter_map(|at| Some([*at.first()?, *at.get(1)?]))
        .collect()
}

/// The places of all points of the sketch, in millimeters.
pub(super) fn points(world: &BddWorld) -> Vec<Place> {
    let entities = active_sketch_entities(world).into_iter();
    let points = entities.filter(|entity| entity.kind == "point");
    let place = |entity: SketchEntityInfo| {
        let ends = ends_of(&entity);
        Some(ends.first()?.map(|part| part * MM_PER_CM))
    };
    points.filter_map(place).collect()
}

/// Two places in millimeters are the same point.
pub(super) fn is_same(first: Place, second: Place) -> bool {
    (first[0] - second[0]).hypot(first[1] - second[1]) < SAME_CM * MM_PER_CM
}

fn has_point(world: &BddWorld, place: Place) -> bool {
    points(world).iter().any(|at| is_same(*at, place))
}

/// The sketch gets, or loses, its point at `at`, in millimeters.
pub(super) fn point_is_there(world: &BddWorld, at: Place, there: bool) {
    let done = wait_for(CHANGE_TIME, || {
        (has_point(world, at) == there).then_some(())
    });
    let found = || points(world);
    done.unwrap_or_else(|| {
        panic!(
            "point at {at:?}: expected there = {there}, got {:?}",
            found()
        )
    });
}

/// Start Point from the ribbon.
pub(super) fn start(world: &mut BddWorld) {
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

/// The window opens or is open. Choose its first mode, and remember the place of the triad.
pub(in crate::steps::sketch) fn choose_first_mode(world: &mut BddWorld) {
    expect::panel_open(world, &[WINDOW], true);
    // The window keeps the mode of the user, thus an earlier scenario can leave another one.
    click_ui(world, MODE_LIST);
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
    click_ui(world, &format!("{from} reference"));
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
    click_ui(world, "Options");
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

/// Check the point of an earlier Precise Input step; false in a scenario without that window.
///
/// # Example
/// `sketch::typed_point_returned(world)`
pub(crate) fn typed_point_returned(world: &BddWorld) -> bool {
    let is_typed = world.sketch.kv.contains_key(TRIAD_NOTE);
    if is_typed {
        point_is_there(world, TYPED, true);
    }
    is_typed
}
