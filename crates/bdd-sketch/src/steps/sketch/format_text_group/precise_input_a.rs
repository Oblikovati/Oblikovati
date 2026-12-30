// SPDX-License-Identifier: GPL-2.0-only
//! Precise Input: the reference modes, typed positions, and refused text (#4306, #4430).

use super::super::{
    pick,
    primitives_group::rect_tool,
    shared::{click_ui, press_ctrl, type_value},
};
use super::{ops, precise_tool as tool};
use crate::{steps::expect, world::BddWorld};
use cucumber::{gherkin::Step, given, then, when};

const PAIR: [&str; 2] = ["5", "6"];

#[given("`fixtures/cad/empty-planar-sketch-right.opd` is open with Sketch1 active and Ready")]
#[given(
    "`fixtures/cad/precise-input/triad-endpoint.opd` is open with Sketch1 active in RIGHT view"
)]
fn open_fixture(world: &mut BddWorld, step: &Step) {
    rect_tool::open_step_fixture(world, step);
    expect::status(world, &["Ready"]);
}

#[given("Point is active in an editable sketch")]
fn point_active(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
    tool::start(world);
}

#[given("Point is active in the empty editable sketch")]
fn point_active_in_empty_sketch(world: &mut BddWorld) {
    tool::start(world);
    let points = tool::points(world);
    assert!(
        points.len() <= 1,
        "expected an empty sketch, got {points:?}"
    );
}

#[given("the reference triad is at the origin")]
fn triad_at_origin(world: &mut BddWorld) {
    tool::open(world);
    let [x, y] = tool::triad(world);
    let origin = pick::pixel_at(world, [0.0; 2]);
    let gap = f64::from(x - origin[0]).hypot(f64::from(y - origin[1]));
    // tol:pixel the window rounds the place two times.
    assert!(gap < 3.0, "triad: expected {origin:?}, got {:?}", [x, y]);
}

#[when("I open Precise Input and its reference-mode dropdown")]
#[when("the user open Precise Input and its reference-mode dropdown")]
fn open_reference(world: &mut BddWorld) {
    if !tool::is_open(world) {
        tool::open(world);
    }
    tool::press(world, "Relative reference");
}

#[then("Relative and Absolute are listed")]
fn modes_listed(world: &mut BddWorld) {
    expect::label_shown(world, "Relative");
    expect::label_shown(world, "Absolute");
}

#[when("the user select Absolute")]
fn select_absolute(world: &mut BddWorld) {
    click_ui(world, "Absolute");
}

#[then("its icon is displayed in the toolbar")]
fn icon_shown(world: &mut BddWorld) {
    expect::label_shown(world, "Absolute reference");
}

#[when("the user enter X 5 and Y 6 and press Return")]
fn enter_pair(world: &mut BddWorld) {
    tool::enter(world, "X", PAIR);
}

#[then("a point marker appears and the coordinate fields reset for repeat entry")]
fn marker_and_reset(world: &mut BddWorld) {
    tool::point_is_there(world, tool::TYPED, true);
    tool::fields_are_empty(world);
}

#[when("the user select Relative and enter the same pair and press Return")]
fn relative_pair(world: &mut BddWorld) {
    tool::choose_reference(world, "Absolute", "Relative");
    tool::enter(world, "X", PAIR);
}

/// The triad is at the origin, thus both reference modes give the same place.
#[then("no validation dialog appears and no distinct offset marker is visible")]
fn no_offset_marker(world: &mut BddWorld) {
    expect::no_dialog_except(world, &["Point", tool::WINDOW]);
    tool::fields_are_empty(world);
    let points = tool::points(world);
    let beside = |at: &&[f64; 2]| at[0].hypot(at[1]) > 0.0 && !tool::is_same(**at, tool::TYPED);
    let other = points.iter().find(beside);
    assert!(other.is_none(), "expected no other marker, got {other:?}");
}

#[then("the origin triad remains at its prior visible position")]
fn triad_stays(world: &mut BddWorld) {
    tool::triad_is_at_start(world, true);
}

#[when("the user restore Absolute and press Escape")]
fn restore_absolute(world: &mut BddWorld) {
    tool::choose_reference(world, "Relative", "Absolute");
    ops::tap_key(world, "Escape");
}

#[then("Point and Precise Input close and Ready is displayed")]
fn closed_and_ready(world: &mut BddWorld) {
    tool::is_closed(world);
}

#[when("I open Precise Input in X and Y coordinate mode")]
#[when("the user open Precise Input in X and Y coordinate mode")]
fn open_toolbar(world: &mut BddWorld) {
    tool::open(world);
    expect::text_shown(world, &["X and Y coordinate"]);
}

#[when("the user focus X, press 5, press Tab, press 6, and press Return")]
fn typed_with_tab(world: &mut BddWorld) {
    tool::enter(world, "X", PAIR);
    tool::point_is_there(world, tool::TYPED, true);
}

#[when("the user press Escape and measure the created point")]
fn escape_and_measure(world: &mut BddWorld) {
    tool::leave(world);
}

#[then(
    "its global position is X=0.000 mm, Y=5.000 mm, Z=6.000 mm in the specified sketch-plane fixture"
)]
fn position_on_yz(world: &mut BddWorld) {
    tool::measured_at(world, tool::TYPED, "0.000, 5.000, 6.000");
}

#[given("Point is active with Precise Input in X and Y coordinate mode")]
#[given("Point is active with Precise Input open and the triad at the sketch origin")]
#[given("Point and Precise Input are active in the editable sketch")]
fn point_with_window(world: &mut BddWorld) {
    tool::start(world);
    tool::open(world);
    expect::text_shown(world, &["X and Y coordinate"]);
}

#[when("I focus X, select its value, and enter the single character a")]
#[when("the user focus X, select its value, and enter the single character a")]
fn enter_a(world: &mut BddWorld) {
    click_ui(world, "X");
    press_ctrl(world, 'a');
    type_value(world, "a");
}

#[then("a is displayed in Red")]
fn a_red(world: &mut BddWorld) {
    expect::field_value(world, "X", "a");
    expect::red_text(world, "X");
}

#[when("the user starts Point and enters X 5 and Y 6 in Precise Input")]
fn start_and_type(world: &mut BddWorld) {
    point_with_window(world);
    click_ui(world, "X");
    rect_tool::keys(world, &["5", "Tab", "6"]);
    expect::field_value(world, "X", "5");
    expect::field_value(world, "Y", "6");
}

#[when("the user commits the point and exits Point")]
fn commit_and_exit(world: &mut BddWorld) {
    ops::tap_key(world, "Return");
    tool::point_is_there(world, tool::TYPED, true);
    tool::leave(world);
}

#[then("the point marker remains visible")]
fn marker_stays(world: &mut BddWorld) {
    tool::point_is_there(world, tool::TYPED, true);
}

#[then("the point marker disappears")]
fn marker_gone(world: &mut BddWorld) {
    tool::point_is_there(world, tool::TYPED, false);
}
