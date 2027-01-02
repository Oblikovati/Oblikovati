// SPDX-License-Identifier: GPL-2.0-only
//! The Precise Input window of Move and Copy in the live window (#4430).

use super::super::{
    format_text_group::precise_tool::{self, MODE_LIST, WINDOW},
    pick::{self, Target},
    shared::{click_ui, press_ctrl, tap_key, type_value},
};
use super::{
    rotate_state::Place,
    rotate_tool::{self, PRECISE},
    shift_tool::MOVE,
};
use crate::{steps::expect, wait::wait_for, world::BddWorld};
use std::time::Duration;

pub(super) const XY: &str = "X and Y coordinate";
pub(super) const X_ANGLE: &str = "X coordinate and X axis angle";
pub(super) const Y_ANGLE: &str = "Y coordinate and X axis angle";
pub(super) const DISTANCE_ANGLE: &str = "Distance and X axis angle";
pub(super) const PIN: &str = "Pin Mini-Toolbar Position";
pub(super) const FADE: &str = "Auto Fade";
pub(super) const ANGLE: &str = "Angle (deg)";
const SETTINGS: &str = "Options";
const REPOSITION: &str = "Reposition Triad";
const TRIAD_TIME: Duration = Duration::from_millis(3000);
/// The window rounds the place of the triad two times.
const TRIAD_PIXELS: f64 = 3.0;
/// The distance of the pointer from the window that must fade, in pixels.
const AWAY: i16 = 40;

/// Switch Precise Input on. Move has a check box for it, and Copy uses the command of the ribbon.
///
/// # Example
/// `shift_precise::switch_on(world, shift_tool::COPY)`
pub(super) fn switch_on(world: &mut BddWorld, panel: &str) {
    if panel == MOVE {
        rotate_tool::set_option(world, PRECISE, true);
    } else {
        precise_tool::ask(world);
    }
}

/// Switch Precise Input off: with its check box, or with the command of the ribbon.
///
/// # Example
/// `shift_precise::switch_off(world)`
pub(super) fn switch_off(world: &mut BddWorld) {
    let nodes = world.query_widgets().expect("query widgets");
    let has_box = |node: &crate::a11y::A11yNode| node.name == PRECISE && node.role == "check box";
    match nodes.iter().any(has_box) {
        true => rotate_tool::set_option(world, PRECISE, false),
        false => precise_tool::ask(world),
    }
    is_closed(world);
}

/// The window is open. Choose `mode` in its list.
///
/// # Example
/// `shift_precise::choose_mode(world, shift_precise::XY)`
pub(super) fn choose_mode(world: &mut BddWorld, mode: &str) {
    precise_tool::press(world, MODE_LIST);
    expect::text_shown(world, &[mode]);
    click_ui(world, mode);
    let [first, second] = fields_of(mode);
    for field in [first, second] {
        expect::field_enabled(world, field, true);
    }
}

/// The open list offers the four modes.
///
/// # Example
/// `shift_precise::offers_modes(world)`
pub(super) fn offers_modes(world: &BddWorld) {
    expect::text_shown(world, &[XY, X_ANGLE, Y_ANGLE, DISTANCE_ANGLE]);
}

/// The names of the two fields of `mode`.
fn fields_of(mode: &str) -> [&'static str; 2] {
    match mode {
        XY => ["X", "Y"],
        X_ANGLE => ["X", ANGLE],
        Y_ANGLE => ["Y", ANGLE],
        DISTANCE_ANGLE => ["Distance", ANGLE],
        other => panic!("coordinate mode {other:?}: expected one of the four modes"),
    }
}

/// Type the two values of `mode` with one key after the other, without Enter.
///
/// # Example
/// `shift_precise::type_pair(world, shift_precise::XY, ["20", "0"])`
pub(super) fn type_pair(world: &mut BddWorld, mode: &str, values: [&str; 2]) {
    for (field, value) in fields_of(mode).into_iter().zip(values) {
        replace(world, field, value);
    }
}

/// Click `field`, select its text and type `value` with one key after the other.
///
/// # Example
/// `shift_precise::replace(world, "X", "-5")`
pub(super) fn replace(world: &mut BddWorld, field: &str, value: &str) {
    click_ui(world, field);
    press_ctrl(world, 'a');
    press_keys(world, value);
    expect::field_value(world, field, value);
}

/// Press the key of each character of `text`.
///
/// # Example
/// `shift_precise::press_keys(world, "20")`
pub(super) fn press_keys(world: &mut BddWorld, text: &str) {
    for key in text.chars() {
        type_value(world, &key.to_string());
    }
}

/// Type the two values, and accept them with Enter.
///
/// # Example
/// `shift_precise::accept_pair(world, shift_precise::X_ANGLE, ["5", "45"])`
pub(super) fn accept_pair(world: &mut BddWorld, mode: &str, values: [&str; 2]) {
    type_pair(world, mode, values);
    tap_key(world, "Return");
}

/// Give the reference of the coordinates the value `name`, when it has the other one.
///
/// # Example
/// `shift_precise::set_reference(world, "Relative")`
pub(super) fn set_reference(world: &mut BddWorld, name: &str) {
    let other = if name == "Relative" {
        "Absolute"
    } else {
        "Relative"
    };
    let wanted = format!("{name} reference");
    precise_tool::point_at_window(world);
    let nodes = world.query_widgets().expect("query widgets");
    if !nodes.iter().any(|node| node.name == wanted) {
        precise_tool::choose_reference(world, other, name);
    }
    expect::text_shown(world, &[&wanted]);
}

/// The triad is at `place` of the sketch, in centimeters.
///
/// # Example
/// `shift_precise::triad_is_at(world, [0.0; 2])`
pub(super) fn triad_is_at(world: &BddWorld, place: Place) {
    let wanted = pick::pixel_at(world, place);
    let gap = || {
        let shown = precise_tool::triad(world);
        f64::from(wanted[0] - shown[0]).hypot(f64::from(wanted[1] - shown[1]))
    };
    let settled = wait_for(TRIAD_TIME, || (gap() < TRIAD_PIXELS).then_some(()));
    assert!(
        settled.is_some(),
        "triad: expected it at the pixel {wanted:?} of {place:?}, got {:?}",
        precise_tool::triad(world)
    );
}

/// Move the triad from `from` to `to` with the button and two clicks.
///
/// # Example
/// `shift_precise::reposition(world, [0.0; 2], [1.0, 1.0])`
pub(super) fn reposition(world: &mut BddWorld, from: Place, to: Place) {
    precise_tool::press(world, REPOSITION);
    click_triad_then(world, from, to);
}

/// Click the center of the triad at `from`, and then the place `to`.
///
/// # Example
/// `shift_precise::click_triad_then(world, [0.0; 2], [1.0, 1.0])`
pub(super) fn click_triad_then(world: &mut BddWorld, from: Place, to: Place) {
    for place in [from, to] {
        pick::click(world, Target::At(place));
    }
}

/// Open the settings of the window, when they are closed.
///
/// # Example
/// `shift_precise::open_settings(world)`
pub(super) fn open_settings(world: &mut BddWorld) {
    let nodes = world.query_widgets().expect("query widgets");
    if !nodes.iter().any(|node| node.name == PIN) {
        click_settings(world);
    }
    expect::text_shown(world, &[PIN, FADE, "Close"]);
}

/// The ribbon has a control with a similar name, thus the name and the role must be exact.
fn click_settings(world: &mut BddWorld) {
    precise_tool::point_at_window(world);
    let clicked = world.click_widget_with_role(SETTINGS, "button");
    clicked.unwrap_or_else(|cause| panic!("settings of Precise Input: {cause}"));
}

/// Close the open settings, and keep the window.
///
/// # Example
/// `shift_precise::close_settings(world)`
pub(super) fn close_settings(world: &mut BddWorld) {
    let nodes = world.query_widgets().expect("query widgets");
    if nodes.iter().any(|node| node.name == PIN) {
        click_settings(world);
    }
    expect::text_absent(world, &[PIN]);
}

/// Click `row` in the open settings, and see that the click closes them.
///
/// # Example
/// `shift_precise::click_row(world, shift_precise::PIN)`
pub(super) fn click_row(world: &mut BddWorld, row: &str) {
    click_ui(world, row);
    expect::text_absent(world, &[PIN]);
}

/// Give the setting `row` the state `on`, and leave the settings closed.
///
/// # Example
/// `shift_precise::set_row(world, shift_precise::PIN, true)`
pub(super) fn set_row(world: &mut BddWorld, row: &str, on: bool) {
    open_settings(world);
    if world
        .find_widget(row)
        .expect("a row of the settings")
        .checked
        != on
    {
        click_row(world, row);
    }
    row_is(world, row, on);
    close_settings(world);
}

/// Switch Auto Fade on, and move the pointer away from the window.
///
/// # Example
/// `shift_precise::fade_out(world)`
pub(super) fn fade_out(world: &mut BddWorld) {
    set_row(world, FADE, true);
    point_away(world);
}

/// Move the pointer away from the window.
///
/// # Example
/// `shift_precise::point_away(world)`
pub(super) fn point_away(world: &mut BddWorld) {
    let nodes = world.query_widgets().expect("query widgets");
    let is_window = |node: &&crate::a11y::A11yNode| node.role == "dialog" && node.name == WINDOW;
    let bounds = nodes.iter().find(is_window).and_then(|node| node.bounds);
    let away = beside(bounds.expect("the place of Precise Input"));
    world.hover_at(away).expect("move the pointer away");
}

/// A place that is not on the window with these bounds. The free place of the sketch can be below
/// the window, because the user can pin the window where it covers the sketch (move-22).
fn beside([left, top, width, height]: [i16; 4]) -> [i16; 2] {
    [left + width + AWAY, top + height / 2]
}

/// The setting `row` has the state `on` in the open settings.
///
/// # Example
/// `shift_precise::row_is(world, shift_precise::FADE, true)`
pub(super) fn row_is(world: &mut BddWorld, row: &str, on: bool) {
    open_settings(world);
    expect::widget_checked(world, &[row], on);
}

/// Without the pointer, only the number fields stay visible; with it, all controls are back.
///
/// # Example
/// `shift_precise::is_faded(world, true)`
pub(super) fn is_faded(world: &BddWorld, faded: bool) {
    // Each mode of the scenarios that fade the window has this field.
    expect::field_enabled(world, "Y", true);
    match faded {
        true => expect::text_absent(world, &[MODE_LIST, REPOSITION]),
        false => expect::text_shown(world, &[MODE_LIST, REPOSITION]),
    }
}

/// The window and its triad are away.
///
/// # Example
/// `shift_precise::is_closed(world)`
pub(super) fn is_closed(world: &BddWorld) {
    expect::panel_open(world, &[WINDOW], false);
    expect::text_absent(world, &["Coordinate triad"]);
}

/// The two fields of X and Y are empty.
///
/// # Example
/// `shift_precise::is_blank(world, shift_precise::XY)`
pub(super) fn is_blank(world: &BddWorld, mode: &str) {
    for field in fields_of(mode) {
        expect::field_value(world, field, "");
    }
}

#[cfg(test)]
mod tests {
    use super::{ANGLE, DISTANCE_ANGLE, XY, beside, fields_of};

    #[test]
    fn the_pointer_goes_to_the_right_of_the_window() {
        assert_eq!(beside([120, 50, 330, 190]), [490, 145]);
    }

    #[test]
    fn each_mode_has_its_two_fields() {
        assert_eq!(fields_of(XY), ["X", "Y"]);
        assert_eq!(fields_of(DISTANCE_ANGLE), ["Distance", ANGLE]);
    }
}
