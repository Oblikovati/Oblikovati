// SPDX-License-Identifier: GPL-2.0-only
//! The Rotate panel in the live window (#4430): the ribbon starts it, the pointer selects the
//! geometry and the center, and the keys go to its Angle field.

use super::super::{
    dimensions_group::line_tool,
    pick::{self, Target},
    shared::{click_ui, open_folded_tool, tap_key, type_value},
    shared_asserts::{active_sketch_entities, distance},
};
use super::{
    drawn_curves::curves_are_drawn,
    rotate_state::{self, Curve, Picks, Place},
};
use crate::{steps::expect, wait::wait_for, world::BddWorld};
use std::time::Duration;

pub(super) const PANEL: &str = "Rotate";
pub(super) const ANGLE: &str = "Angle";
pub(super) const OPTIMIZE: &str = "Optimize for Single Selection";
pub(super) const PRECISE: &str = "Precise Input";
const CHECK_BOX: &str = "check box";
const OPTION_TIME: Duration = Duration::from_secs(3);
/// The question before Rotate removes a relation to other geometry.
const QUESTION: &str = "Remove Constraints";
const POLICY_SECTION: &str = "Constraint Policies";
pub(super) const DIMENSIONS: &str = "Relax Dimensions";
pub(super) const RELATIONS: &str = "Break Constraints";
const CENTER_BUTTON: &str = "Center Point";

/// Space around the circle that the farthest point goes along.
const VIEW_PART: f64 = 2.2;

/// Start Rotate from the ribbon.
///
/// # Example
/// `rotate_tool::open(world)`
pub(super) fn open(world: &mut BddWorld) {
    rotate_state::note_first(world);
    open_folded_tool(world, "Modify", PANEL);
    expect::panel_open(world, &[PANEL], true);
}

/// Give the check box `name` the state `on`.
///
/// # Example
/// `rotate_tool::set_option(world, "Copy", false)`
pub(in crate::steps::sketch) fn set_option(world: &mut BddWorld, name: &str, on: bool) {
    let checked = wait_for(OPTION_TIME, || option_state(world, name));
    let checked = checked.unwrap_or_else(|| {
        panic!("check box {name:?} of the open panel: expected one, found none")
    });
    if checked != on {
        let clicked = world.click_widget_with_role(name, CHECK_BOX);
        clicked.unwrap_or_else(|cause| panic!("click {name:?}: {cause}"));
    }
    options_are(world, &[name], on);
}

/// The state of the check box `name`. A window can have the same name as its check box.
fn option_state(world: &BddWorld, name: &str) -> Option<bool> {
    let nodes = world.query_widgets().ok()?;
    let mut boxes = nodes.iter().filter(|node| node.role == CHECK_BOX);
    boxes
        .find(|node| node.name == name)
        .map(|node| node.checked)
}

/// The check boxes `names` of the open panel have the state `on`.
///
/// # Example
/// `rotate_tool::options_are(world, &["Copy", PRECISE], false)`
pub(super) fn options_are(world: &BddWorld, names: &[&str], on: bool) {
    let states = || names.iter().map(|name| option_state(world, name));
    let settled = wait_for(OPTION_TIME, || {
        states().all(|state| state == Some(on)).then_some(())
    });
    assert!(
        settled.is_some(),
        "check boxes {names:?}: expected {on}, got {:?}",
        states().collect::<Vec<_>>()
    );
}

/// Start Rotate with all its options off.
///
/// # Example
/// `rotate_tool::open_plain(world)`
pub(super) fn open_plain(world: &mut BddWorld) {
    open(world);
    for name in ["Copy", PRECISE, OPTIMIZE] {
        set_option(world, name, false);
    }
}

/// Click the lines `numbers`, and keep them for the checks.
///
/// # Example
/// `rotate_tool::pick_lines(world, &[0])`
pub(super) fn pick_lines(world: &mut BddWorld, numbers: &[usize]) {
    for number in numbers {
        let curve = line_tool::curve(world, *number);
        pick::click(world, curve);
    }
    keep_lines(world, numbers);
}

/// Keep the lines with these numbers as the selected geometry.
///
/// # Example
/// `rotate_tool::keep_lines(world, &[0])`
pub(super) fn keep_lines(world: &mut BddWorld, numbers: &[usize]) {
    let lines = ids_of(world, "line");
    let sources = numbers.iter().map(|number| lines[*number]).collect();
    keep_sources(world, sources);
}

/// Keep the first curve of the wire kind `kind` as the selected geometry.
///
/// # Example
/// `rotate_tool::keep_kind(world, "circle")`
pub(super) fn keep_kind(world: &mut BddWorld, kind: &str) {
    keep_nth(world, kind, 0);
}

/// Keep the curve `number` of the wire kind `kind` as the selection. The first one is 0.
///
/// # Example
/// `rotate_tool::keep_nth(world, "line", 1)`
pub(super) fn keep_nth(world: &mut BddWorld, kind: &str, number: usize) {
    let found = ids_of(world, kind).into_iter().nth(number);
    let found =
        found.unwrap_or_else(|| panic!("sketch: expected the curve {number} of the kind {kind:?}"));
    keep_sources(world, vec![found]);
}

fn keep_sources(world: &mut BddWorld, sources: Vec<u64>) {
    let picks = Picks {
        sources,
        ..Picks::default()
    };
    rotate_state::keep_picks(world, &picks);
}

fn ids_of(world: &BddWorld, kind: &str) -> Vec<u64> {
    let rows = active_sketch_entities(world).into_iter();
    rows.filter(|row| row.kind == kind)
        .map(|row| row.id)
        .collect()
}

/// Rotate waits for the center: its panel is open and the status bar asks for the center.
///
/// # Example
/// `rotate_tool::asks_for_center(world)`
pub(super) fn asks_for_center(world: &BddWorld) {
    expect::panel_open(world, &[PANEL], true);
    expect::status(world, &["center"]);
}

/// End the selection of the geometry with the button of the center. With the optimization, the
/// command does this without the user.
///
/// # Example
/// `rotate_tool::request_center(world)`
pub(super) fn request_center(world: &mut BddWorld) {
    start_center(world);
    asks_for_center(world);
}

fn start_center(world: &mut BddWorld) {
    let nodes = world.query_widgets().expect("query widgets");
    if nodes.iter().any(|node| node.name == CENTER_BUTTON) {
        click_ui(world, CENTER_BUTTON);
    }
}

/// Click the center at `center`, in centimeters.
///
/// # Example
/// `rotate_tool::pick_center(world, [0.0; 2])`
pub(super) fn pick_center(world: &mut BddWorld, center: Place) {
    start_center(world);
    note_center(world, center);
    look_at_turn(world);
    pick::click(world, Target::At(center));
}

/// Keep the center that a step gives with typed values.
///
/// # Example
/// `rotate_tool::note_center(world, [0.0; 2])`
pub(super) fn note_center(world: &mut BddWorld, center: Place) {
    let mut picks = rotate_state::picks(world);
    picks.center = center;
    rotate_state::keep_picks(world, &picks);
}

/// Look at the full circle that the selected geometry goes along, for the checks of the preview.
fn look_at_turn(world: &BddWorld) {
    let center = rotate_state::picks(world).center;
    let reach = |curve: &Curve| {
        let ends = curve.points.iter().map(|at| distance(*at, center));
        ends.fold(0.0, f64::max) + curve.radius
    };
    let sources = rotate_state::turned_sources(world, 0.0);
    let reach = sources.iter().map(reach).fold(0.0, f64::max);
    pick::look_at_area(world, center, VIEW_PART * reach);
}

/// Press the keys one after the other. The Angle field must have the keyboard.
///
/// # Example
/// `rotate_tool::press(world, &["9", "0"])`
pub(super) fn press(world: &mut BddWorld, keys: &[&str]) {
    for key in keys {
        type_value(world, key);
    }
}

/// Press the keys, and see their text in the Angle field.
///
/// # Example
/// `rotate_tool::enter_angle(world, &["9", "0"])`
pub(super) fn enter_angle(world: &mut BddWorld, keys: &[&str]) {
    press(world, keys);
    expect::field_value(world, ANGLE, &keys.concat());
}

/// Click the field Angle, and replace all its text.
///
/// # Example
/// `rotate_tool::replace_angle(world, "0")`
pub(super) fn replace_angle(world: &mut BddWorld, value: &str) {
    click_ui(world, ANGLE);
    super::super::shared::press_ctrl(world, 'a');
    enter_angle(world, &[value]);
}

/// Put a minus before the text of Angle, as the keys Home and minus do.
///
/// # Example
/// `rotate_tool::make_negative(world)`
pub(super) fn make_negative(world: &mut BddWorld) {
    let before = expect::number_in_field(world, ANGLE);
    tap_key(world, "Home");
    press(world, &["-"]);
    angle_is(world, -before);
}

/// The number in Angle is `degrees`, with its sign.
///
/// # Example
/// `rotate_tool::angle_is(world, 0.0)`
pub(super) fn angle_is(world: &BddWorld, degrees: f64) {
    let shown = expect::number_in_field(world, ANGLE);
    assert_eq!(shown, degrees, "number in the field {ANGLE:?}");
}

/// Open the menu of the Angle field.
///
/// # Example
/// `rotate_tool::open_angle_menu(world)`
pub(super) fn open_angle_menu(world: &mut BddWorld) {
    click_ui(world, "Angle menu");
    expect::menu_open(world, true);
}

/// Angle is empty and Apply is disabled, while the panel stays open.
///
/// # Example
/// `rotate_tool::is_blank(world)`
pub(super) fn is_blank(world: &BddWorld) {
    expect::panel_open(world, &[PANEL], true);
    expect::field_value(world, ANGLE, "");
    expect::widget_enabled(world, &["Apply"], false);
}

/// Angle holds zero and Apply is enabled.
///
/// # Example
/// `rotate_tool::is_at_zero(world)`
pub(super) fn is_at_zero(world: &BddWorld) {
    expect::field_value(world, ANGLE, "0");
    expect::widget_enabled(world, &["Apply"], true);
}

/// The text `text` in Angle is red, and Apply is disabled.
///
/// # Example
/// `rotate_tool::refuses(world, "360")`
pub(super) fn refuses(world: &mut BddWorld, text: &str) {
    expect::field_value(world, ANGLE, text);
    expect::widget_enabled(world, &["Apply"], false);
    expect::red_text(world, ANGLE);
}

/// After a click on the disabled Apply, the panel and its red text stay, and no message opens.
///
/// # Example
/// `rotate_tool::stays_without_message(world, "360")`
pub(super) fn stays_without_message(world: &mut BddWorld, text: &str) {
    expect::panel_open(world, &[PANEL], true);
    expect::no_dialog_except(world, &[PANEL]);
    refuses(world, text);
}

/// Click Apply, which must be enabled.
///
/// # Example
/// `rotate_tool::apply(world)`
pub(super) fn apply(world: &mut BddWorld) {
    expect::widget_enabled(world, &["Apply"], true);
    click_ui(world, "Apply");
}

/// Click Done, and see that the panel closes.
///
/// # Example
/// `rotate_tool::finish(world)`
pub(super) fn finish(world: &mut BddWorld) {
    click_ui(world, "Done");
    is_closed(world);
}

/// The panel is closed and no command is active.
///
/// # Example
/// `rotate_tool::is_closed(world)`
pub(super) fn is_closed(world: &BddWorld) {
    expect::dialog_absent(world, PANEL);
    expect::status(world, &["Ready"]);
}

/// The view shows the selected curves at `degrees`, and the sketch does not have them there yet.
///
/// # Example
/// `rotate_tool::preview_is_at(world, 90.0)`
pub(super) fn preview_is_at(world: &mut BddWorld, degrees: f64) {
    preview_is_drawn(world, degrees, true);
    rotate_state::is_at(world, 0);
}

/// With `drawn` false, the view does not show the selected curves at `degrees`.
///
/// # Example
/// `rotate_tool::preview_is_drawn(world, 45.0, false)`
pub(super) fn preview_is_drawn(world: &mut BddWorld, degrees: f64, drawn: bool) {
    let curves = rotate_state::turned_sources(world, degrees);
    curves_are_drawn(world, &curves, drawn);
}

/// The question about the relations to other geometry is open, or it is not.
///
/// # Example
/// `rotate_tool::asks_to_remove_relations(world, true)`
pub(super) fn asks_to_remove_relations(world: &BddWorld, open: bool) {
    expect::panel_open(world, &[QUESTION], open);
    if open {
        expect::widget_enabled(world, &["Yes", "No"], true);
    }
}

/// Answer the open question with the button `answer`.
///
/// # Example
/// `rotate_tool::answer(world, "Yes")`
pub(super) fn answer(world: &mut BddWorld, answer: &str) {
    asks_to_remove_relations(world, true);
    click_ui(world, answer);
    asks_to_remove_relations(world, false);
}

/// Rotate tells that it cannot rotate the selected geometry.
///
/// # Example
/// `rotate_tool::tells_failure(world)`
pub(super) fn tells_failure(world: &BddWorld) {
    expect::text_shown(world, &["The selected geometry could not be rotated"]);
}

/// Show the lists of the two policies.
///
/// # Example
/// `rotate_tool::show_policies(world)`
pub(super) fn show_policies(world: &mut BddWorld) {
    let nodes = world.query_widgets().expect("query widgets");
    if !nodes.iter().any(|node| node.name == DIMENSIONS) {
        click_ui(world, POLICY_SECTION);
    }
    expect::text_shown(world, &[DIMENSIONS, RELATIONS]);
}

/// Choose `value` in the list of the policy `policy`.
///
/// # Example
/// `rotate_tool::set_policy(world, rotate_tool::DIMENSIONS, "If No Equation")`
pub(super) fn set_policy(world: &mut BddWorld, policy: &str, value: &str) {
    show_policies(world);
    click_ui(world, policy);
    click_ui(world, value);
    expect::field_value(world, policy, value);
}

/// Give both policies the value `value`.
///
/// # Example
/// `rotate_tool::set_policies(world, "Never")`
pub(super) fn set_policies(world: &mut BddWorld, value: &str) {
    for policy in [DIMENSIONS, RELATIONS] {
        set_policy(world, policy, value);
    }
}

/// Press Escape one time.
///
/// # Example
/// `rotate_tool::escape(world)`
pub(super) fn escape(world: &mut BddWorld) {
    tap_key(world, "Escape");
}
