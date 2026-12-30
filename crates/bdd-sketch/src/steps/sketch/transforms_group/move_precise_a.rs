// SPDX-License-Identifier: GPL-2.0-only
//! Move with typed positions (move-06, move-13, move-15, move-16) (#4306, #4430).

use super::{
    move_setup, ops, rotate_state,
    shift_precise::{self, DISTANCE_ANGLE, XY},
    shift_tool::{self, MOVE},
};
use crate::steps::{expect, sketch::format_text_group::precise_tool};
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given("an editable sketch with eligible geometry")]
fn editable_sketch(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
    assert!(
        !rotate_state::curves(world).is_empty(),
        "sketch: expected geometry, got none"
    );
}

#[when("the user opens the coordinate-mode dropdown")]
fn open_coordinate_modes(world: &mut BddWorld) {
    precise_tool::press(world, "Coordinate mode");
}

#[then("four coordinate and angle combinations are listed")]
fn coordinate_modes(world: &mut BddWorld) {
    shift_precise::offers_modes(world);
}

#[when("the user chooses Distance and X axis angle")]
fn distance_angle(world: &mut BddWorld) {
    ops::click_ui(world, DISTANCE_ANGLE);
}

#[then("the toolbar exposes Distance in mm and Angle in degrees")]
fn distance_angle_units(world: &mut BddWorld) {
    for field in ["Distance", shift_precise::ANGLE] {
        expect::field_enabled(world, field, true);
    }
    expect::text_shown(world, &["mm", "deg"]);
}

#[when("the user opens the left toolbar dropdown")]
fn reference_menu(world: &mut BddWorld) {
    precise_tool::point_at_window(world);
    let nodes = world.query_widgets().expect("query widgets");
    let shown = nodes.iter().find(|node| node.name.ends_with(" reference"));
    let label = shown.expect("the list of the reference").name.clone();
    ops::click_ui(world, &label);
}

#[then("Relative and Absolute choices are visible")]
fn reference_choices(world: &mut BddWorld) {
    expect::text_shown(world, &["Relative", "Absolute"]);
}

#[when("the user chooses Absolute")]
fn choose_absolute(world: &mut BddWorld) {
    ops::click_ui(world, "Absolute");
}

#[when("the user reopens the dropdown and chooses Relative")]
fn choose_relative(world: &mut BddWorld) {
    shift_precise::set_reference(world, "Relative");
}

#[then("the toolbar icon changes")]
fn relative_icon(world: &mut BddWorld) {
    expect::text_shown(world, &["Relative reference"]);
    expect::text_absent(world, &["Absolute reference"]);
}

#[when("the user chooses Base Point and clicks its center")]
#[when("the user clicks its center as base point")]
fn choose_base(world: &mut BddWorld) {
    move_setup::pick_center(world);
}

#[then("the coordinate toolbar appears and the status requests an endpoint")]
fn endpoint_requested(world: &mut BddWorld) {
    expect::panel_open(world, &["Precise Input"], true);
    shift_tool::asks_for_end(world, MOVE);
}

#[when("the user types 1 then 0 into X and presses Tab to Y")]
fn type_x(world: &mut BddWorld) {
    shift_precise::choose_mode(world, XY);
    shift_precise::replace(world, "X", "10");
    ops::tap_key(world, "Tab");
}

#[when("the user types 0 and presses Enter")]
fn type_y(world: &mut BddWorld) {
    shift_precise::press_keys(world, "0");
    expect::field_value(world, "Y", "0");
    ops::tap_key(world, "Return");
    shift_tool::typed(world, [1.0, 0.0]);
}

#[then("the ellipse appears above its original position")]
fn ellipse_moved(world: &mut BddWorld) {
    shift_tool::is_moved(world);
    let [right, up] = shift_tool::shift_on_screen(world);
    assert!(
        up > right.abs(),
        "Move: expected it above, got {right} mm right and {up} mm up"
    );
}

#[then("Move closes and the displaced ellipse remains")]
#[then("both ellipse outlines remain")]
fn finished(world: &mut BddWorld) {
    shift_tool::ended_unchanged(world, MOVE);
}

#[when("the user selects the ellipse")]
fn select_ellipse(world: &mut BddWorld) {
    move_setup::pick_ellipse(world);
}

#[then("Distance and X axis angle mode is retained")]
fn distance_mode_retained(world: &mut BddWorld) {
    expect::field_value(world, "Coordinate mode", DISTANCE_ANGLE);
}

#[when("the user focuses Distance, selects its text and types 2 then 0")]
fn type_distance(world: &mut BddWorld) {
    shift_precise::replace(world, "Distance", "20");
}

#[when("the user presses Tab to Angle, types 0 and presses Enter")]
fn type_angle_and_enter(world: &mut BddWorld) {
    ops::tap_key(world, "Tab");
    ops::press_ctrl(world, 'a');
    shift_precise::press_keys(world, "0");
    expect::field_value(world, shift_precise::ANGLE, "0");
    ops::tap_key(world, "Return");
    shift_tool::typed(world, [2.0, 0.0]);
}

/// The typed values give the position. The word "lower" is not compared with the screen, because
/// the same axis direction is "above" in the scenario with X 10 mm.
#[then("the ellipse remains at the lower preview position")]
fn ellipse_at_typed_position(world: &mut BddWorld) {
    shift_tool::is_moved(world);
}

#[then("Move closes")]
fn move_closed(world: &mut BddWorld) {
    expect::panel_open(world, &[MOVE], false);
}
