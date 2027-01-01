// SPDX-License-Identifier: GPL-2.0-only
//! Scale in the live window (#4430): the pointer selects the geometry and the base point, and the
//! keys go to the field Factor. The checks calculate the wanted sizes from the noted curves.

use super::super::{
    dimensions_group::{annotation, line_tool},
    measure_tool,
    pick::{self, Target},
    shared::{click_ui, redo, undo},
};
use super::{
    done_button, drawn_curves, rotate_picks,
    rotate_state::{self, Curve, Place},
    rotate_tool::{self, OPTIMIZE, PRECISE},
    shift_tool, stretch_shape, stretch_tool,
};
use crate::{steps::expect, world::BddWorld};

pub(super) const SCALE: &str = "Scale";
pub(super) const FACTOR: &str = "Factor";
/// The text of the dimension between the two level lines, whose parameter is d69.
pub(super) const SPACING: &str = "25";
/// The view is this many centimeters wide when an ellipse goes away from the sketch origin.
const WIDE_VIEW: f64 = 13.0;
/// A typed factor gives exact places, and the solver has a residual.
const SOLVED_CM: f64 = 1.0e-6; // tol:test
/// A line that the user sees at another place moved at least this far, in centimeters.
const VISIBLE_CM: f64 = 0.01; // tol:test

/// Start Scale with these states of its check boxes.
///
/// # Example
/// `scale_tool::open(world, false, true)`
pub(super) fn open(world: &mut BddWorld, precise: bool, single: bool) {
    let options = [(OPTIMIZE, single), (PRECISE, precise)];
    shift_tool::open_with(world, SCALE, &options);
}

/// Click the base point at `base`, in centimeters. A question can open.
///
/// # Example
/// `scale_tool::pick_base(world, [0.0; 2])`
pub(super) fn pick_base(world: &mut BddWorld, base: Place) {
    shift_tool::request_base(world, SCALE);
    pick::click(world, Target::At(base));
    rotate_tool::note_center(world, base);
}

/// Click the only circle, and then its center as the base point.
///
/// # Example
/// `scale_tool::pick_circle(world)`
pub(super) fn pick_circle(world: &mut BddWorld) {
    shift_tool::pick_round(world, "circle");
    let center = shift_tool::center_of(world, "circle");
    pick_base(world, center);
}

/// Click the only ellipse, and then its center as the base point.
///
/// # Example
/// `scale_tool::pick_ellipse(world)`
pub(super) fn pick_ellipse(world: &mut BddWorld) {
    rotate_picks::ellipse(world);
    let center = shift_tool::center_of(world, "ellipse");
    pick_base(world, center);
}

/// Click the only ellipse, and look at it together with the sketch origin.
///
/// # Example
/// `scale_tool::pick_ellipse_with_origin(world)`
pub(super) fn pick_ellipse_with_origin(world: &mut BddWorld) {
    rotate_picks::ellipse(world);
    let center = shift_tool::center_of(world, "ellipse");
    pick::look_at_area(world, center, WIDE_VIEW);
}

/// Click the only ellipse, and then the sketch origin as the base point.
///
/// # Example
/// `scale_tool::pick_ellipse_about_origin(world)`
pub(super) fn pick_ellipse_about_origin(world: &mut BddWorld) {
    pick_ellipse_with_origin(world);
    pick_base(world, rotate_picks::ORIGIN);
}

/// Click the line `number`, and then its left or lower end as the base point. A question can open.
///
/// # Example
/// `scale_tool::pick_line_about_left_end(world, 0)`
pub(super) fn pick_line_about_left_end(world: &mut BddWorld, number: usize) {
    rotate_tool::pick_lines(world, &[number]);
    pick_left_end(world, number);
}

/// Click the left or lower end of the line `number` as the base point.
///
/// # Example
/// `scale_tool::pick_left_end(world, 0)`
pub(super) fn pick_left_end(world: &mut BddWorld, number: usize) {
    let [start, _] = stretch_shape::seen_ends(world, number);
    pick_base(world, start);
}

/// Press the keys, and see their text in the field Factor. The first key replaces the zero.
///
/// # Example
/// `scale_tool::enter(world, &["2", "/", "1"])`
pub(super) fn enter(world: &mut BddWorld, keys: &[&str]) {
    rotate_tool::press(world, keys);
    expect::field_value(world, FACTOR, &keys.concat());
}

/// Press one more key, and see the complete text `text` in the field Factor.
///
/// # Example
/// `scale_tool::press_to(world, "1", "2/1")`
pub(super) fn press_to(world: &mut BddWorld, key: &str, text: &str) {
    rotate_tool::press(world, &[key]);
    expect::field_value(world, FACTOR, text);
}

/// Factor is empty and Apply is disabled, while Scale stays open without a question.
///
/// # Example
/// `scale_tool::is_blank(world)`
pub(super) fn is_blank(world: &BddWorld) {
    expect::panel_open(world, &[SCALE], true);
    expect::no_dialog_except(world, &[SCALE, "Precise Input"]);
    expect::field_value(world, FACTOR, "");
    expect::widget_enabled(world, &["Apply"], false);
}

/// Factor holds zero and Apply is enabled. The first key replaces the zero, see [`enter`].
///
/// # Example
/// `scale_tool::is_at_zero(world)`
pub(super) fn is_at_zero(world: &BddWorld) {
    expect::field_value(world, FACTOR, "0");
    expect::widget_enabled(world, &["Apply"], true);
}

/// The text `text` in Factor is red, and Apply is disabled.
///
/// # Example
/// `scale_tool::refuses(world, "-1")`
pub(super) fn refuses(world: &mut BddWorld, text: &str) {
    expect::field_value(world, FACTOR, text);
    expect::widget_enabled(world, &["Apply"], false);
    expect::red_text(world, FACTOR);
}

/// Click Apply; the selected curves are then `factor` times larger, and nothing else changed.
///
/// # Example
/// `scale_tool::apply_exact(world, 2.0)`
pub(super) fn apply_exact(world: &mut BddWorld, factor: f64) {
    rotate_tool::apply(world);
    is_scaled(world, factor);
}

/// The selected curves are `factor` times larger than before, and nothing else changed.
///
/// # Example
/// `scale_tool::is_scaled(world, 2.0)`
pub(super) fn is_scaled(world: &mut BddWorld, factor: f64) {
    let scaled = scaled_sources(world, factor);
    rotate_state::are_replaced(world, &scaled, SOLVED_CM);
}

/// Each selected line is clearly shorter than it was when the user selected it. The sketch becomes
/// the newest state.
///
/// # Example
/// `scale_tool::are_visibly_shorter(world)`
pub(super) fn are_visibly_shorter(world: &mut BddWorld) {
    const CLEARLY: f64 = 0.8;
    for before in rotate_state::sources(world) {
        let now = rotate_state::now_of(world, &before);
        assert!(
            now.length() < CLEARLY * before.length(),
            "line {before:?}: expected a clearly shorter line, got {now:?} (cm)"
        );
    }
    rotate_state::note(world);
}

/// The selected curves in the newest state, after a scale by `factor`.
pub(super) fn scaled_sources(world: &BddWorld, factor: f64) -> Vec<Curve> {
    let base = rotate_state::picks(world).center;
    let sources = rotate_state::sources(world);
    sources
        .iter()
        .map(|curve| curve.scaled(base, factor))
        .collect()
}

/// The part of the ray of the selected line between two multiples of its length from the base.
pub(super) fn part_beyond_base(world: &BddWorld, parts: [f64; 2]) -> Curve {
    let base = rotate_state::picks(world).center;
    let mut line = rotate_state::sources(world).remove(0);
    let length = |at: &[f64; 2]| (at[0] - base[0]).hypot(at[1] - base[1]);
    let farther = |a: &[f64; 2], b: &[f64; 2]| length(a).total_cmp(&length(b));
    let end = line.points.iter().copied().max_by(farther);
    let end = end.expect("the ends of the line");
    let place = |part: f64| [0, 1].map(|axis| base[axis] + part * (end[axis] - base[axis]));
    line.points = parts.map(place).to_vec();
    line
}

/// The view shows the selected lines and circles `factor` times larger, or not. The sketch does
/// not have a change.
///
/// # Example
/// `scale_tool::preview_is_drawn(world, 2.0, true)`
pub(super) fn preview_is_drawn(world: &mut BddWorld, factor: f64, drawn: bool) {
    let curves = scaled_sources(world, factor);
    drawn_curves::curves_are_drawn(world, &curves, drawn);
    rotate_state::is_at(world, 0);
}

/// The view shows the selected ellipse `factor` times larger, or not. The sketch does not have a
/// change.
///
/// # Example
/// `scale_tool::ellipse_preview_is_drawn(world, 2.0, true)`
pub(super) fn ellipse_preview_is_drawn(world: &mut BddWorld, factor: f64, drawn: bool) {
    let center = scaled_sources(world, factor)[0].points[0];
    let radii = rotate_picks::saved_radii(world).map(|radius| radius * factor);
    drawn_curves::ellipse_is_drawn(world, center, radii, drawn);
    rotate_state::is_at(world, 0);
}

/// The ellipse of the sketch is `factor` times larger than in the file.
///
/// # Example
/// `scale_tool::ellipse_has_size(world, 1.0)`
pub(super) fn ellipse_has_size(world: &mut BddWorld, factor: f64) {
    let center = shift_tool::center_of(world, "ellipse");
    let radii = rotate_picks::saved_radii(world).map(|radius| radius * factor);
    drawn_curves::ellipse_is_drawn(world, center, radii, true);
}

/// Click Done, and see that Scale is closed.
///
/// # Example
/// `scale_tool::finish(world)`
pub(super) fn finish(world: &mut BddWorld) {
    done_button::click(world);
    is_closed(world);
}

/// Scale and its Precise Input window are closed, and no command is active.
///
/// # Example
/// `scale_tool::is_closed(world)`
pub(super) fn is_closed(world: &BddWorld) {
    expect::panel_open(world, &[SCALE, "Precise Input"], false);
    expect::status(world, &["Ready"]);
}

/// Scale the circle about its center by two, and leave Scale.
///
/// # Example
/// `scale_tool::double_circle(world)`
pub(super) fn double_circle(world: &mut BddWorld) {
    open(world, false, false);
    pick_circle(world);
    enter(world, &["2"]);
    apply_exact(world, 2.0);
    finish(world);
}

/// Undo and redo the last scale, and compare the curves after each of them.
///
/// # Example
/// `scale_tool::undo_and_redo(world)`
pub(super) fn undo_and_redo(world: &mut BddWorld) {
    undo(world);
    rotate_state::is_at(world, 1);
    redo(world);
    rotate_state::is_at(world, 0);
}

/// Undo the last scale, and make the result the start of the next one.
///
/// # Example
/// `scale_tool::undo_trial(world)`
pub(super) fn undo_trial(world: &mut BddWorld) {
    undo(world);
    rotate_state::is_at(world, 1);
    rotate_state::note(world);
}

/// Open the menu of the field Factor.
///
/// # Example
/// `scale_tool::open_menu(world)`
pub(super) fn open_menu(world: &mut BddWorld) {
    click_ui(world, "Factor menu");
    expect::menu_open(world, true);
}

/// Choose Select Feature Dimension in the menu of Factor.
///
/// # Example
/// `scale_tool::choose_feature_dimension(world)`
pub(super) fn choose_feature_dimension(world: &mut BddWorld) {
    open_menu(world);
    click_ui(world, "Select Feature Dimension");
}

/// Click the dimension between the two level lines.
///
/// # Example
/// `scale_tool::click_spacing(world)`
pub(super) fn click_spacing(world: &mut BddWorld) {
    pick::look_at_sketch(world);
    annotation::click(world, SPACING);
}

/// Scale tells that it cannot scale the geometry, and names the settings that can help.
///
/// # Example
/// `scale_tool::tells_failure(world)`
pub(super) fn tells_failure(world: &BddWorld) {
    let parts = [
        "could not be scaled",
        "Constraint Settings for Sketch Edit Tools",
    ];
    expect::text_shown(world, &parts);
}

/// Close the message about the failure.
///
/// # Example
/// `scale_tool::dismiss_failure(world)`
pub(super) fn dismiss_failure(world: &mut BddWorld) {
    click_ui(world, "Cancel");
    expect::text_absent(world, &["could not be scaled"]);
}

/// Scale the ellipse and undo that, thus the menu of Factor has a recent value and the sketch has
/// no change.
///
/// # Example
/// `scale_tool::leave_recent_factor(world)`
pub(super) fn leave_recent_factor(world: &mut BddWorld) {
    open(world, false, true);
    pick_ellipse(world);
    enter(world, &["3"]);
    apply_exact(world, 3.0);
    finish(world);
    undo_trial(world);
}

/// Measure the first two lines together.
///
/// # Example
/// `scale_tool::measure_two_lines(world)`
pub(super) fn measure_two_lines(world: &mut BddWorld) {
    pick::look_at_sketch(world);
    let lines = [0, 1].map(|number| line_tool::curve(world, number));
    measure_tool::select(world, &lines);
}

/// The selected line is at another place, and its length did not change. The sketch becomes the
/// newest state.
///
/// # Example
/// `scale_tool::line_is_displaced(world)`
pub(super) fn line_is_displaced(world: &mut BddWorld) {
    is_blank(world);
    let before = rotate_state::sources(world).remove(0);
    let now = rotate_state::now_of(world, &before);
    let [from, to] = [&before, &now].map(|curve| curve.points[0]);
    let moved = [to[0] - from[0], to[1] - from[1]];
    let distance = moved[0].hypot(moved[1]);
    assert!(
        distance > VISIBLE_CM && (now.length() - before.length()).abs() < VISIBLE_CM,
        "line: expected {before:?} at another place, got {now:?}"
    );
    rotate_state::note(world);
}

/// The dimensions of the oblique line show the values of the file.
///
/// # Example
/// `scale_tool::shows_first_dimensions(world)`
pub(super) fn shows_first_dimensions(world: &BddWorld) {
    annotation::shown(world, &["30", "fx:60", "(67.082)"]);
}

/// The dimensions of the oblique line show the doubled values, and none has an equation.
///
/// # Example
/// `scale_tool::shows_doubled_dimensions(world)`
pub(super) fn shows_doubled_dimensions(world: &BddWorld) {
    annotation::shown(world, &["60", "120", "(134.164)"]);
    annotation::absent(world, "fx:120");
}

/// Answer the question about the dimensions, and then the one about the relations.
///
/// # Example
/// `scale_tool::answer_both(world, ["Yes", "No"])`
pub(super) fn answer_both(world: &mut BddWorld, [dimensions, relations]: [&str; 2]) {
    stretch_tool::answer_relax(world, dimensions);
    rotate_tool::answer(world, relations);
    is_at_zero(world);
}
