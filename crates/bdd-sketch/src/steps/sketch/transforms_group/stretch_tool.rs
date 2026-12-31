// SPDX-License-Identifier: GPL-2.0-only
//! Stretch in the live window (#4430): the clicks on the lines of its fixtures, its questions, and
//! the places of the geometry that follows the selected geometry.

use super::super::{
    pick::{self, Target},
    shared_asserts::distance,
};
use super::{
    done_button, drawn_curves, rotate_picks,
    rotate_state::{self, Curve, Picks, Place},
    rotate_tool::{self, OPTIMIZE, PRECISE},
    shift_precise, shift_tool,
    stretch_shape::{
        JOINED_CM, box_around, far_edge, lower_right_corner, marked_target, right_end, seen_ends,
    },
};
use crate::{a11y::A11yNode, steps::expect, world::BddWorld};

pub(super) const STRETCH: &str = "Stretch";
/// Upward by the 5 mm of the scenarios, in centimeters. The Y axis of these fixtures goes up.
pub(super) const UPWARD: Place = [0.0, 0.5];
/// The question about the dimensions has this title.
const DIMENSION_QUESTION: &str = "Relax Dimensions";
const WINDOW: &str = "Precise Input";
/// A line shorter than this, in pixels, has no place that is clearly away from its ends.
const CLEAR_PIXELS: f64 = 60.0;
/// The view is this many times larger than a short line.
const CLEAR_VIEW: f64 = 6.0;
/// The click is at this part of a line, because a different curve can cross its middle.
const CURVE_PART: f64 = 0.4;

/// Start Stretch with these states of its check boxes, and without a copy.
///
/// # Example
/// `stretch_tool::open(world, true, false)`
pub(super) fn open(world: &mut BddWorld, precise: bool, single: bool) {
    let options = [("Copy", false), (OPTIMIZE, single), (PRECISE, precise)];
    shift_tool::open_with(world, STRETCH, &options);
}

/// Click the line `number`, and then its left or lower end as the base point. A question can open.
///
/// # Example
/// `stretch_tool::pick_line_and_start(world, 1)`
pub(super) fn pick_line_and_start(world: &mut BddWorld, number: usize) {
    pick_curves(world, &[number]);
    let [start, _] = seen_ends(world, number);
    pick_base(world, start);
}

/// Click the lines away from their ends, because an end alone is also geometry for Stretch. The user
/// first turns the mouse wheel when a line is short in the view.
///
/// # Example
/// `stretch_tool::pick_curves(world, &[1])`
pub(super) fn pick_curves(world: &mut BddWorld, numbers: &[usize]) {
    for number in numbers {
        let [start, end] = seen_ends(world, *number);
        let place = |part: f64| [0, 1].map(|axis| start[axis] + (end[axis] - start[axis]) * part);
        if shift_tool::pixels_between(world, start, end) < CLEAR_PIXELS {
            pick::look_at_area(world, place(0.5), distance(start, end) * CLEAR_VIEW);
        }
        pick::click(world, Target::At(place(CURVE_PART)));
    }
    rotate_tool::keep_lines(world, numbers);
}

/// Click the base point, without a check of the next step.
///
/// # Example
/// `stretch_tool::pick_base(world, [0.0; 2])`
pub(super) fn pick_base(world: &mut BddWorld, base: Place) {
    shift_tool::request_base(world, STRETCH);
    pick::click(world, Target::At(base));
    rotate_tool::note_center(world, base);
}

/// Click the upper edge of the rectangle, and its left end as the base point.
///
/// # Example
/// `stretch_tool::pick_upper_edge(world)`
pub(super) fn pick_upper_edge(world: &mut BddWorld) {
    let edge = far_edge(world, 1);
    pick_line_and_start(world, edge);
}

/// Click only the upper edge of the rectangle.
///
/// # Example
/// `stretch_tool::pick_only_upper_edge(world)`
pub(super) fn pick_only_upper_edge(world: &mut BddWorld) {
    let edge = far_edge(world, 1);
    pick_curves(world, &[edge]);
}

/// Click the left end of the selected upper edge as the base point.
///
/// # Example
/// `stretch_tool::pick_corner_of_upper_edge(world)`
pub(super) fn pick_corner_of_upper_edge(world: &mut BddWorld) {
    let [corner, _] = seen_ends(world, far_edge(world, 1));
    pick_base(world, corner);
}

/// Click the right edge of the rectangle, and its lower end as the base point.
///
/// # Example
/// `stretch_tool::pick_right_edge(world)`
pub(super) fn pick_right_edge(world: &mut BddWorld) {
    let edge = far_edge(world, 0);
    pick_line_and_start(world, edge);
}

/// Click the upper line of the pair, and its left end as the base point.
///
/// # Example
/// `stretch_tool::pick_upper_line(world)`
pub(super) fn pick_upper_line(world: &mut BddWorld) {
    rotate_picks::only_upper_line(world);
    pick_start_of_upper_line(world);
}

/// Click the left end of the upper line of the pair as the base point.
///
/// # Example
/// `stretch_tool::pick_start_of_upper_line(world)`
pub(super) fn pick_start_of_upper_line(world: &mut BddWorld) {
    let base = rotate_picks::upper_left_end(world);
    pick_base(world, base);
}

/// Click the lower or the upper end of the diagonal as the base point.
///
/// # Example
/// `stretch_tool::pick_end_of_diagonal(world, false)`
pub(super) fn pick_end_of_diagonal(world: &mut BddWorld, upper: bool) {
    let ends = rotate_picks::diagonal_ends(world);
    pick_base(world, ends[usize::from(upper)]);
}

/// Start Stretch with typed positions, and select the diagonal.
///
/// # Example
/// `stretch_tool::open_with_diagonal(world)`
pub(super) fn open_with_diagonal(world: &mut BddWorld) {
    open(world, true, true);
    let diagonal = rotate_picks::diagonal_number(world);
    // The diagonal is short in the first view, and a click near its end selects only this end
    // (stretch-44).
    pick_curves(world, &[diagonal]);
    shift_tool::asks_for_base(world, STRETCH);
}

/// Click the single point of the sketch that marks the end point.
///
/// # Example
/// `stretch_tool::pick_marked_target(world)`
pub(super) fn pick_marked_target(world: &mut BddWorld) {
    let base = rotate_state::picks(world).center;
    let target = marked_target(world);
    shift_tool::pick_end(world, [0, 1].map(|axis| target[axis] - base[axis]));
}

/// Select only the end `at` of a line, and give it as the base point.
///
/// # Example
/// `stretch_tool::pick_only_end(world, [0.0, -11.6])`
pub(super) fn pick_only_end(world: &mut BddWorld, at: Place) {
    pick::click(world, Target::At(at));
    let picks = Picks {
        center: at,
        ..Picks::default()
    };
    rotate_state::keep_picks(world, &picks);
}

/// The selected geometry moved by the last displacement, and each end that was joined to it moved
/// also. All other ends are where they were.
///
/// # Example
/// `stretch_tool::moved_with_joints(world)`
pub(super) fn moved_with_joints(world: &mut BddWorld) {
    let sources = rotate_state::sources(world);
    let mut joints: Vec<Place> = sources
        .iter()
        .flat_map(|curve| curve.points.clone())
        .collect();
    if joints.is_empty() {
        joints.push(rotate_state::picks(world).center);
    }
    let is_joint = |at: &Place| joints.iter().any(|joint| distance(*joint, *at) < JOINED_CM);
    moved_where(world, |_, at| is_joint(at));
}

/// Click only the lower right corner of the rectangle, and give it as the base point.
///
/// # Example
/// `stretch_tool::pick_lower_right_corner(world)`
pub(super) fn pick_lower_right_corner(world: &mut BddWorld) {
    let corner = lower_right_corner(world);
    pick_only_end(world, corner);
    pick_base(world, corner);
}

/// The two lines that have a common dimension moved together.
///
/// # Example
/// `stretch_tool::pair_moved(world)`
pub(super) fn pair_moved(world: &mut BddWorld) {
    moved_where(world, |line, _| line < 2);
}

/// Each place with a `true` from `follows` moved by the last displacement, and no other place did.
fn moved_where(world: &mut BddWorld, follows: impl Fn(usize, &Place) -> bool) {
    let (by, near) = shift_tool::last_shift(world);
    let mut wanted: Vec<Curve> = rotate_state::noted_curves(world);
    for (line, curve) in wanted.iter_mut().enumerate() {
        let places = curve.points.iter_mut().filter(|at| follows(line, at));
        places.for_each(|at| *at = [at[0] + by[0], at[1] + by[1]]);
    }
    rotate_state::are_replaced(world, &wanted, near);
}

/// The last displacement goes up on the screen, and not to a side.
///
/// # Example
/// `stretch_tool::went_up(world)`
pub(super) fn went_up(world: &BddWorld) {
    let [right, up] = shift_tool::shift_on_screen(world);
    assert!(
        up > right.abs(),
        "Stretch: expected it above, got {right} mm right and {up} mm up"
    );
}

/// The view shows the selected lines `by` centimeters away, and the sketch does not have them there.
///
/// # Example
/// `stretch_tool::preview_is_at(world, [0.5, 0.0])`
pub(super) fn preview_is_at(world: &mut BddWorld, by: Place) {
    let sources = rotate_state::sources(world);
    let curves: Vec<Curve> = sources.iter().map(|curve| curve.shifted(by)).collect();
    drawn_curves::curves_are_drawn(world, &curves, true);
    rotate_state::is_at(world, 0);
}

/// The pointer takes the selected end point away, and the view shows the lines at this point from
/// their other ends to the pointer. The sketch does not change.
///
/// # Example
/// `stretch_tool::lines_follow_end_point(world)`
pub(super) fn lines_follow_end_point(world: &mut BddWorld) {
    // Farther than the reach of an alignment with the other points, also in a small view.
    const BY: Place = [6.0, -4.0];
    let end = rotate_state::picks(world).center;
    let new_end = [end[0] + BY[0], end[1] + BY[1]];
    let mut lines = rotate_state::curves(world);
    lines.retain(|line| line.points.len() == 2 && line.points.contains(&end));
    assert!(lines.len() > 1, "expected a corner at {end:?}: {lines:?}");
    for at in lines.iter_mut().flat_map(|line| &mut line.points) {
        *at = if *at == end { new_end } else { *at };
    }
    pick::hover(world, Target::At(new_end));
    drawn_curves::curves_are_drawn(world, &lines, true);
    rotate_state::is_at(world, 0);
}

/// The typed displacement is in the sketch, and it goes up on the screen. The view of a scenario can
/// show the X axis in the other direction, thus the side is not compared.
///
/// # Example
/// `stretch_tool::is_displaced(world)`
pub(super) fn is_displaced(world: &mut BddWorld) {
    shift_tool::is_moved(world);
    let [_, up] = shift_tool::shift_on_screen(world);
    assert!(up > 0.0, "Stretch: expected it above, got {up} mm");
}

/// Go to the next field with Tab, and type `value` in place of its text.
///
/// # Example
/// `stretch_tool::tab_to(world, "Y", "-5")`
pub(super) fn tab_to(world: &mut BddWorld, field: &str, value: &str) {
    super::super::shared::tap_key(world, "Tab");
    super::super::shared::press_ctrl(world, 'a');
    shift_precise::press_keys(world, value);
    expect::field_value(world, field, value);
}

/// Click the end point `pixels` to the right of the base point and up from it.
///
/// # Example
/// `stretch_tool::pick_end_pixels(world, [50.0, 0.0])`
pub(super) fn pick_end_pixels(world: &mut BddWorld, pixels: Place) {
    let base = rotate_state::picks(world).center;
    let far = [base[0] + 1.0, base[1]];
    let [from, to] = pick::pixels_at(world, &[base, far])[..] else {
        panic!("base point: expected two pixels");
    };
    let scale = f64::from(to[0] - from[0]).hypot(f64::from(to[1] - from[1]));
    // The view shows a millimeter along both axes with the same length.
    let axes = [[1.0, 0.0], [0.0, 1.0]].map(|axis| pick::to_view(world, axis));
    let by = axes.map(|[right, up]| {
        let length = right.hypot(up);
        (pixels[0] * right + pixels[1] * up) / (length * scale)
    });
    shift_tool::pick_end(world, by);
}

/// Drag a box from the right to the left around only the right end of the first line.
///
/// # Example
/// `stretch_tool::drag_box_around_end(world)`
pub(super) fn drag_box_around_end(world: &mut BddWorld) {
    let end = right_end(world);
    drag_box_over(world, end, end);
}

/// Drag a box from the right to the left over `upper` and `lower`. The drag goes from the lower
/// right corner to the upper left one, because the lines of the fixtures go up to the right, and a
/// press on a line selects it.
///
/// # Example
/// `stretch_tool::drag_box_over(world, upper, lower)`
pub(super) fn drag_box_over(world: &mut BddWorld, upper: Place, lower: Place) {
    let [[right, top], [left, bottom]] = box_around(world, [upper, lower]);
    let drag = world.drag_between([right, bottom], [left, top], 10);
    drag.expect("drag a box");
}

/// Click the two corners of a box around the right end of the first line.
///
/// # Example
/// `stretch_tool::click_corners_around_end(world)`
pub(super) fn click_corners_around_end(world: &mut BddWorld) {
    let end = right_end(world);
    for corner in box_around(world, [end; 2]) {
        world.click_at(corner).expect("click a free place");
    }
}

/// Click the lower right and the upper left corner of a box around `end`. A line that goes up to
/// the right is in neither of them.
///
/// # Example
/// `stretch_tool::click_free_corners(world, [4.0, 3.0])`
pub(super) fn click_free_corners(world: &mut BddWorld, end: Place) {
    let [[right, top], [left, bottom]] = box_around(world, [end; 2]);
    for corner in [[right, bottom], [left, top]] {
        world.click_at(corner).expect("click a free place");
    }
}

/// The view shows the selected lines at the typed displacement.
///
/// # Example
/// `stretch_tool::preview_is_drawn(world)`
pub(super) fn preview_is_drawn(world: &mut BddWorld) {
    let (by, _) = shift_tool::last_shift(world);
    preview_is_at(world, by);
}

/// Turn the view so that the first selected line at the typed displacement is to the right of the
/// panels, which are to the left of the middle.
///
/// # Example
/// `stretch_tool::look_beside_panels(world)`
pub(super) fn look_beside_panels(world: &BddWorld) {
    const VIEW_LENGTHS: f64 = 3.0;
    let (by, _) = shift_tool::last_shift(world);
    let line = rotate_state::sources(world).remove(0).shifted(by);
    let size = VIEW_LENGTHS * line.length();
    let [from, to] = [line.points[0], line.points[1]];
    let middle = [0, 1].map(|axis| (from[axis] + to[axis]) / 2.0);
    pick::look_at_area(world, [middle[0] - size / 4.0, middle[1]], size);
}

/// Move the pointer 5 mm to the right of the base point, and see the selected lines there.
///
/// # Example
/// `stretch_tool::preview_follows_pointer(world)`
pub(super) fn preview_follows_pointer(world: &mut BddWorld) {
    let base = rotate_state::picks(world).center;
    pick::hover(world, Target::At([base[0] + 0.5, base[1]]));
    preview_is_at(world, [0.5, 0.0]);
}

/// Answer No to the open question: it is about the dimensions or about the relations.
///
/// # Example
/// `stretch_tool::decline(world)`
pub(super) fn decline(world: &mut BddWorld) {
    let nodes = world.query_widgets().expect("query widgets");
    let is_dimension = |node: &A11yNode| node.role == "dialog" && node.name == DIMENSION_QUESTION;
    match nodes.iter().any(is_dimension) {
        true => answer_relax(world, "No"),
        false => rotate_tool::answer(world, "No"),
    }
    is_at_end_point(world);
}

/// The question about the dimensions is open, or it is not.
///
/// # Example
/// `stretch_tool::asks_to_relax(world, true)`
pub(super) fn asks_to_relax(world: &BddWorld, open: bool) {
    expect::panel_open(world, &[DIMENSION_QUESTION], open);
    if open {
        expect::widget_enabled(world, &["Yes", "No"], true);
    }
}

/// Answer the question about the dimensions.
///
/// # Example
/// `stretch_tool::answer_relax(world, "No")`
pub(super) fn answer_relax(world: &mut BddWorld, answer: &str) {
    asks_to_relax(world, true);
    super::super::shared::click_ui(world, answer);
    asks_to_relax(world, false);
}

/// No question is open, and Stretch waits for the end point.
///
/// # Example
/// `stretch_tool::is_at_end_point(world)`
pub(super) fn is_at_end_point(world: &BddWorld) {
    asks_to_relax(world, false);
    rotate_tool::asks_to_remove_relations(world, false);
    shift_tool::asks_for_end(world, STRETCH);
}

/// Click Done, and see that Stretch is closed.
///
/// # Example
/// `stretch_tool::finish(world)`
pub(super) fn finish(world: &mut BddWorld) {
    done_button::click(world);
    is_closed(world);
}

/// Stretch and its Precise Input window are closed, and no command is active.
///
/// # Example
/// `stretch_tool::is_closed(world)`
pub(super) fn is_closed(world: &BddWorld) {
    expect::panel_open(world, &[STRETCH, WINDOW], false);
    expect::status(world, &["Ready"]);
}

/// Undo the last stretch, and make the result the start of the next one.
///
/// # Example
/// `stretch_tool::undo_trial(world)`
pub(super) fn undo_trial(world: &mut BddWorld) {
    super::super::shared::undo(world);
    rotate_state::is_at(world, 1);
    rotate_state::note(world);
}
