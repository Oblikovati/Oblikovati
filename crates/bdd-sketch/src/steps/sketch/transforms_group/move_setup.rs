// SPDX-License-Identifier: GPL-2.0-only
//! The start of the Move scenarios with one ellipse in the live window (#4306, #4430).

use super::{
    ops, rotate_tool,
    shift_precise::{self, DISTANCE_ANGLE, FADE, PIN, X_ANGLE, XY},
    shift_tool::{self, MOVE, MoveOptions},
};
use crate::world::BddWorld;
use cucumber::given;

const ELLIPSE: &str = "ellipse";
/// The displacement of an ellipse that the pointer places, in centimeters.
const CLICKED: [f64; 2] = [1.2, 0.0];
/// One selection, without a copy and without typed positions.
pub(super) const PLAIN: MoveOptions = MoveOptions {
    copy: false,
    precise: false,
    single: true,
};
/// One selection with typed positions.
pub(super) const PRECISE: MoveOptions = MoveOptions {
    precise: true,
    ..PLAIN
};

/// Start Move with the states of its check boxes.
///
/// # Example
/// `move_setup::open(world, move_setup::PLAIN)`
pub(super) fn open(world: &mut BddWorld, options: MoveOptions) {
    shift_tool::open(world, MOVE);
    shift_tool::set_move(world, options);
}

/// Click the outline of the ellipse.
///
/// # Example
/// `move_setup::pick_ellipse(world)`
pub(super) fn pick_ellipse(world: &mut BddWorld) {
    shift_tool::pick_round(world, ELLIPSE);
}

/// Click the center of the ellipse as the base point.
///
/// # Example
/// `move_setup::pick_center(world)`
pub(super) fn pick_center(world: &mut BddWorld) {
    let center = shift_tool::center_of(world, ELLIPSE);
    shift_tool::pick_base(world, MOVE, center);
}

/// Click an end point above the ellipse.
///
/// # Example
/// `move_setup::pick_displaced_end(world)`
pub(super) fn pick_displaced_end(world: &mut BddWorld) {
    shift_tool::pick_end(world, CLICKED);
}

/// Start Move, select the ellipse, and show the coordinate fields at the base point.
fn open_at_precise_base(world: &mut BddWorld) {
    open(world, PRECISE);
    pick_ellipse(world);
    shift_tool::asks_for_base(world, MOVE);
}

/// Start Move with typed positions in `mode`, close it, and start it again.
fn reopen_with_mode(world: &mut BddWorld, mode: &str) {
    open_at_precise_base(world);
    shift_precise::choose_mode(world, mode);
    shift_tool::finish(world);
    shift_tool::open(world, MOVE);
}

#[given(
    "a copy of `fixtures/cad/sketch-move/ellipse.opd` is open with Sketch1 being edited in RIGHT view"
)]
fn open_ellipse_fixture(world: &mut BddWorld) {
    ops::open_fixture(world, "fixtures/cad/sketch-move/ellipse.opd");
}

#[given("the user opens Move, enables Precise Input, disables Copy, and selects the ellipse")]
#[given("the user opens Move, enables Precise Input and selects the ellipse")]
#[given(
    "the user opens Move, enables Precise Input and selects the ellipse to show the Base Point toolbar"
)]
fn setup_precise_selection(world: &mut BddWorld) {
    open_at_precise_base(world);
}

#[given(
    "the user moves the ellipse using Precise Input with X 10 mm and Y 0 mm, accepts the endpoint and closes Move in this session"
)]
fn setup_accepted_precise_move(world: &mut BddWorld) {
    open_at_precise_base(world);
    pick_center(world);
    shift_precise::choose_mode(world, XY);
    shift_precise::accept_pair(world, XY, ["10", "0"]);
    shift_tool::typed(world, [1.0, 0.0]);
    shift_tool::is_moved(world);
    shift_tool::finish(world);
}

#[given("the user opens Move, enables Precise Input, disables Copy, closes Move and reopens it")]
fn setup_reopened_precise(world: &mut BddWorld) {
    open(world, PRECISE);
    shift_tool::finish(world);
    shift_tool::open(world, MOVE);
}

#[given(
    "the user opens Move, enables Copy, selects the ellipse and creates a displaced copy, then closes Move in this session"
)]
fn setup_displaced_copy(world: &mut BddWorld) {
    let options = MoveOptions {
        copy: true,
        ..PLAIN
    };
    open(world, options);
    pick_ellipse(world);
    pick_center(world);
    pick_displaced_end(world);
    shift_tool::is_copied(world);
    shift_tool::finish(world);
}

#[given("the user opens Move and disables Copy and Precise Input")]
fn setup_plain_multi(world: &mut BddWorld) {
    let options = MoveOptions {
        single: false,
        ..PLAIN
    };
    open(world, options);
}

#[given(
    "the user opens Move, enables Optimize for Single Selection, disables Copy and Precise Input, closes Move and reopens it"
)]
fn setup_reopened_plain(world: &mut BddWorld) {
    open(world, PLAIN);
    shift_tool::finish(world);
    shift_tool::open(world, MOVE);
}

#[given(
    "the user opens Move, enables Optimize for Single Selection, disables Copy and Precise Input, and selects the ellipse"
)]
fn setup_plain_selection(world: &mut BddWorld) {
    open(world, PLAIN);
    pick_ellipse(world);
}

#[given(
    "the user opens Move, enables Precise Input and single-selection optimization, disables Copy, selects Distance and X axis angle, closes Move and reopens it"
)]
fn setup_reopened_distance(world: &mut BddWorld) {
    reopen_with_mode(world, DISTANCE_ANGLE);
}

#[given(
    "the user opens Move, enables Precise Input and single-selection optimization, disables Copy, selects X coordinate and X axis angle, closes Move and reopens it"
)]
fn setup_reopened_x_angle(world: &mut BddWorld) {
    reopen_with_mode(world, X_ANGLE);
}

#[given(
    "the user opens Move, disables Copy, enables Precise Input and single-selection optimization, selects the ellipse and chooses X coordinate and X axis angle"
)]
fn setup_x_angle(world: &mut BddWorld) {
    open_at_precise_base(world);
    shift_precise::choose_mode(world, X_ANGLE);
}

#[given(
    "the user opens Move, enables Precise Input, selects the ellipse, and unchecks Pin Mini-Toolbar Position"
)]
fn setup_unpinned(world: &mut BddWorld) {
    open_at_precise_base(world);
    shift_precise::set_row(world, PIN, false);
}

#[given(
    "the user opens Move, enables Precise Input, selects the ellipse, checks Pin Mini-Toolbar Position, and unchecks Auto Fade"
)]
fn setup_pinned_without_fade(world: &mut BddWorld) {
    open_at_precise_base(world);
    // The window keeps the mode of an earlier use, and the scenario looks at X and Y.
    shift_precise::choose_mode(world, shift_precise::XY);
    shift_precise::set_row(world, PIN, true);
    shift_precise::set_row(world, FADE, false);
}

/// Move has Copy off, and it offers the ellipse a copy later.
#[given("Move has reopened with Precise Input checked and Copy unchecked")]
fn reopened_precise_move(world: &mut BddWorld) {
    rotate_tool::options_are(world, &[rotate_tool::PRECISE], true);
    crate::steps::expect::widget_checked(world, &["Copy"], false);
}
