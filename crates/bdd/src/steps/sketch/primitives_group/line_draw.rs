// SPDX-License-Identifier: GPL-2.0-only
//! The Line command in the live window (#4430). Each step uses the ribbon, the mouse, and the
//! keys, and then compares the lines of the sketch and the texts of the view.

use super::super::{
    dimensions_group::{annotation, line_tool},
    pick::{self, Target},
    shared::{open_ribbon_tool, tap_key},
};
use super::{
    rect_shape::{CHANGE_TIME, Ends, ends_of, gap_mm, lines, lines_before, note_lines, note_shape},
    rect_tool::{EMPTY_VIEW, FIRST, OBLIQUE, keys, leave},
};
use crate::{steps::expect, wait::wait_for, world::BddWorld};

type Place = [f64; 2];

const TOOL: &str = "Line";
const ASKS_START: &str = "Select start of line or enter coordinates";
const ASKS_END: &str = "Select end of line";
const ASKS_NEXT: &str = "Select end of line, or press Enter to finish";
/// The place after [`FIRST`] and [`OBLIQUE`] in a chain, in centimeters.
const THIRD: Place = [0.4, 0.9];
/// A click is at a whole pixel, and the sketch can put the pick on a grid line near it.
const CLICKED_MM: f64 = 0.5; // tol:test
/// Two lines that share an end have the same place there.
pub(super) const SHARED_MM: f64 = 0.0006; // tol:test
/// The scenario state has the pixel of the end from which the chain starts.
const SOURCE_PIXEL: &str = "source_pixel";
/// The width of the near view, in centimeters for each millimeter of the line.
const NEAR_VIEW: f64 = 0.3;
/// A drag has this number of pointer positions.
const DRAG_STEPS: usize = 8;

/// Start Line from the ribbon, and remember the lines that are there.
///
/// # Example
/// `line_draw::start(world)`
pub(in crate::steps::sketch) fn start(world: &mut BddWorld) {
    if lines(world).is_empty() {
        pick::look_at_area(world, [0.0; 2], EMPTY_VIEW);
    }
    note_lines(world);
    note_shape(world);
    // A command that waits for its first pick is started already, and "Line" is also the title of
    // its panel: a second click would fold that panel.
    if !waits_for_start(world) {
        open_ribbon_tool(world, "Sketch", TOOL);
    }
    expect::status(world, &[ASKS_START]);
}

fn waits_for_start(world: &BddWorld) -> bool {
    let status = world.client().expect("wire client").status().text();
    status.expect("status.text").text == ASKS_START
}

/// Start Line and click the start of the first segment.
///
/// # Example
/// `line_draw::start_at_first(world)`
pub(in crate::steps::sketch) fn start_at_first(world: &mut BddWorld) {
    start(world);
    let is_empty = lines(world).is_empty();
    let first = if is_empty {
        Target::At(FIRST)
    } else {
        Target::Empty
    };
    pick::click(world, first);
    expect::status(world, &[ASKS_END]);
}

/// Click the end of the first segment.
///
/// # Example
/// `line_draw::click_end(world)`
pub(in crate::steps::sketch) fn click_end(world: &mut BddWorld) {
    pick::click(world, Target::At(OBLIQUE));
}

/// Double-click the end of the first segment.
///
/// # Example
/// `line_draw::double_click_end(world)`
pub(in crate::steps::sketch) fn double_click_end(world: &mut BddWorld) {
    pick::double_click(world, Target::At(OBLIQUE));
}

/// Draw `count` connected segments (one or two) with the mouse. Line stays active.
///
/// # Example
/// `line_draw::chain(world, 2)`
pub(in crate::steps::sketch) fn chain(world: &mut BddWorld, count: usize) {
    start_at_first(world);
    for corner in [OBLIQUE, THIRD].into_iter().take(count) {
        pick::click(world, Target::At(corner));
    }
    added(world, count);
}

/// Move the pointer away from the last corner, so that the next segment has a size.
///
/// # Example
/// `line_draw::point_away(world)`
pub(in crate::steps::sketch) fn point_away(world: &mut BddWorld) {
    pick::hover(world, Target::Empty);
    pending(world);
}

/// Give the next segment the typed `length` and `angle`.
///
/// # Example
/// `line_draw::typed(world, "10", "30")`
pub(in crate::steps::sketch) fn typed(world: &mut BddWorld, length: &str, angle: &str) {
    keys(world, &[length, "Tab", angle, "Return"]);
}

/// Draw one segment with a typed length and a typed angle of 30 degrees, and end Line.
///
/// # Example
/// `line_draw::draw_at_thirty(world, "10")`
pub(in crate::steps::sketch) fn draw_at_thirty(world: &mut BddWorld, length: &str) {
    start_at_first(world);
    typed(world, length, "30");
    added(world, 1);
    leave(world);
    annotation::shown(world, &[length, "30.00"]);
}

/// The sketch has `count` more lines than before the command.
///
/// # Example
/// `line_draw::added(world, 2)`
pub(in crate::steps::sketch) fn added(world: &BddWorld, count: usize) {
    let wanted = lines_before(world) + count;
    let settled = wait_for(CHANGE_TIME, || (lines(world).len() == wanted).then_some(()));
    let found = lines(world).len();
    assert!(
        settled.is_some(),
        "lines of the sketch: expected {wanted}, got {found}"
    );
}

/// The number of the newest line, for the helpers of [`line_tool`].
///
/// # Example
/// `line_tool::is_long(world, line_draw::newest(world), 4.0)`
pub(in crate::steps::sketch) fn newest(world: &BddWorld) -> usize {
    let count = lines(world).len();
    count
        .checked_sub(1)
        .expect("a line in the sketch, got none")
}

/// The curve of the newest line, as a place to click.
///
/// # Example
/// `measure_tool::select(world, &[line_draw::newest_curve(world)])`
pub(in crate::steps::sketch) fn newest_curve(world: &BddWorld) -> Target {
    line_tool::curve(world, newest(world))
}

fn new_ends(world: &BddWorld) -> Vec<Ends> {
    let rows = lines(world);
    rows.iter().skip(lines_before(world)).map(ends_of).collect()
}

/// One new segment goes from the first click to the second click.
///
/// # Example
/// `line_draw::joins_the_clicks(world)`
pub(in crate::steps::sketch) fn joins_the_clicks(world: &BddWorld) {
    added(world, 1);
    let [from, to] = new_ends(world)[0];
    let gaps = [gap_mm(from, FIRST), gap_mm(to, OBLIQUE)];
    assert!(
        gaps.iter().all(|gap| *gap < CLICKED_MM),
        "segment {from:?} to {to:?}: expected {FIRST:?} to {OBLIQUE:?}"
    );
}

/// Each new segment starts at the end of the one before it.
///
/// # Example
/// `line_draw::is_connected(world)`
pub(in crate::steps::sketch) fn is_connected(world: &BddWorld) {
    let ends = new_ends(world);
    for pair in ends.windows(2) {
        let gap = gap_mm(pair[0][1], pair[1][0]);
        assert!(gap < SHARED_MM, "segments {pair:?}: expected one corner");
    }
}

/// The last of three new segments goes back to the start of the first one.
///
/// # Example
/// `line_draw::is_triangle(world)`
pub(in crate::steps::sketch) fn is_triangle(world: &BddWorld) {
    added(world, 3);
    is_connected(world);
    let ends = new_ends(world);
    let gap = gap_mm(ends[2][1], ends[0][0]);
    assert!(gap < SHARED_MM, "triangle {ends:?}: expected a closed one");
}

/// The middle of the triangle, as a place to click.
///
/// # Example
/// `pick::click(world, line_draw::inside_triangle(world))`
pub(in crate::steps::sketch) fn inside_triangle(world: &BddWorld) -> Target {
    let ends = new_ends(world);
    Target::At([0, 1].map(|axis| ends.iter().map(|line| line[0][axis]).sum::<f64>() / 3.0))
}

/// Line waits for the start of a new chain, and no segment follows the pointer.
///
/// # Example
/// `line_draw::asks_for_start(world)`
pub(in crate::steps::sketch) fn asks_for_start(world: &BddWorld) {
    expect::status(world, &[ASKS_START]);
}

/// Line waits for the end of the segment that follows the accepted one.
///
/// # Example
/// `line_draw::asks_for_next(world)`
pub(in crate::steps::sketch) fn asks_for_next(world: &BddWorld) {
    expect::status(world, &[ASKS_NEXT]);
}

/// A straight segment follows the pointer: the panel shows its length and its angle.
///
/// # Example
/// `line_draw::pending(world)`
pub(in crate::steps::sketch) fn pending(world: &BddWorld) {
    expect::text_shown(world, &[ASKS_END, "Angle"]);
    expect::text_absent(world, &["Radius"]);
    let has_length = || (expect::number_in_field(world, "Length") > 0.0).then_some(());
    let settled = wait_for(CHANGE_TIME, has_length);
    settled.expect("field \"Length\": expected a size above zero");
}

/// Line ended: its panel is closed, and Ready is in the status bar.
///
/// # Example
/// `line_draw::ended(world)`
pub(in crate::steps::sketch) fn ended(world: &BddWorld) {
    expect::status(world, &["Ready"]);
    expect::panel_open(world, &[TOOL], false);
}

/// Open the menu of the active command at a free place.
///
/// # Example
/// `line_draw::open_menu(world)`
pub(in crate::steps::sketch) fn open_menu(world: &mut BddWorld) {
    pick::right_click(world, Target::Empty);
    expect::text_shown(world, &["Restart"]);
}

/// Open the menu of the active command and choose `row`.
///
/// # Example
/// `line_draw::choose(world, "OK")`
pub(in crate::steps::sketch) fn choose(world: &mut BddWorld, row: &str) {
    open_menu(world);
    expect::widget_enabled(world, &[row], true);
    annotation::choose_row(world, row);
}

/// Open the menu of the active command, and close it with the Escape key.
///
/// # Example
/// `line_draw::open_and_leave_menu(world)`
pub(in crate::steps::sketch) fn open_and_leave_menu(world: &mut BddWorld) {
    open_menu(world);
    tap_key(world, "Escape");
    expect::text_absent(world, &["Restart"]);
}

/// Start Line at the right end of the line `number` of the fixture.
///
/// # Example
/// `line_draw::start_at_line(world, 0)`
pub(in crate::steps::sketch) fn start_at_line(world: &mut BddWorld, number: usize) {
    start(world);
    let ends = line_tool::ends(world, number).map(|end| pick::pixel_at(world, end));
    let [x, y] = if ends[0][0] > ends[1][0] {
        ends[0]
    } else {
        ends[1]
    };
    let pixel = format!("{x} {y}");
    world.sketch.kv.insert(SOURCE_PIXEL.into(), pixel);
    world.click_at([x, y]).expect("click the end of the line");
    expect::status(world, &[ASKS_END]);
}

/// The pixel at `offset` from the end where the chain started.
fn beside_source(world: &BddWorld, offset: [i16; 2]) -> [i16; 2] {
    let noted = world.sketch.kv.get(SOURCE_PIXEL);
    let noted = noted.expect("the source end: expected an earlier step that starts Line there");
    let mut parts = noted.split(' ').map(|part| part.parse::<i16>());
    let mut next = || parts.next().and_then(Result::ok).expect("a pixel");
    [next() + offset[0], next() + offset[1]]
}

/// Line has its start at the noted end. Its place in this window is the origin of the recorded
/// places of the later steps.
///
/// # Example
/// `line_draw::starts_at_source(world)`
pub(in crate::steps::sketch) fn starts_at_source(world: &BddWorld) {
    expect::status(world, &[ASKS_END]);
    beside_source(world, [0, 0]);
}

/// Look at the newest line from near, so that its texts do not cover it.
///
/// # Example
/// `line_draw::look_at_newest(world)`
pub(in crate::steps::sketch) fn look_at_newest(world: &BddWorld) {
    let [from, to] = line_tool::ends(world, newest(world));
    let middle = [0, 1].map(|axis| (from[axis] + to[axis]) / 2.0);
    pick::look_at_area(world, middle, gap_mm(from, to) * NEAR_VIEW);
}

/// Drag with the left button. The places are pixels to the right of and below the source end.
///
/// # Example
/// `line_draw::drag(world, [0, 0], [40, 70])`
pub(in crate::steps::sketch) fn drag(world: &mut BddWorld, from: [i16; 2], to: [i16; 2]) {
    let [from, to] = [from, to].map(|offset| beside_source(world, offset));
    let dragged = world.drag_between(from, to, DRAG_STEPS);
    dragged.expect("drag from the end of the line");
}

/// Click a place in pixels to the right of and below the source end.
///
/// # Example
/// `line_draw::click_beside(world, [40, 110])`
pub(in crate::steps::sketch) fn click_beside(world: &mut BddWorld, offset: [i16; 2]) {
    let at = beside_source(world, offset);
    world.click_at(at).expect("click beside the line");
}

/// Right-click a place in pixels to the right of and below the source end.
///
/// # Example
/// `line_draw::right_click_beside(world, [-80, 75])`
pub(in crate::steps::sketch) fn right_click_beside(world: &mut BddWorld, offset: [i16; 2]) {
    let at = beside_source(world, offset);
    world
        .right_click_at(at)
        .expect("right-click beside the line");
}

/// Start Line at the place where a line of the fixture starts on another line.
///
/// # Example
/// `start_line_at_junction(world)`
pub(crate) fn start_line_at_junction(world: &mut BddWorld) {
    start(world);
    pick::click(world, Target::Junction);
    expect::status(world, &[ASKS_END]);
}
