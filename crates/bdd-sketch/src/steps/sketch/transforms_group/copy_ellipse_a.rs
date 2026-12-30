// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for 2D Sketch copy (ellipse_steps part a) (#4306, #4430).

use super::{
    ops, rotate_state,
    rotate_tool::{self, OPTIMIZE, PRECISE},
    shift_precise::{self, XY},
    shift_tool::{self, CLIPBOARD, COPY},
};
use crate::steps::expect;
use crate::world::BddWorld;
use cucumber::{given, then, when};

const ELLIPSE: &str = "ellipse";
/// The displacement of a copy that the pointer places, in centimeters.
const CLICKED: [f64; 2] = [0.0, 1.5];

/// Open Copy, select the ellipse, and show the fields for X and Y at the base point.
fn open_at_base(world: &mut BddWorld) {
    shift_tool::open(world, COPY);
    shift_tool::pick_round(world, ELLIPSE);
    shift_tool::request_base(world, COPY);
    shift_precise::switch_on(world, COPY);
    shift_precise::choose_mode(world, XY);
}

/// Click the center of the ellipse as the base point.
fn pick_center(world: &mut BddWorld) {
    let center = shift_tool::center_of(world, ELLIPSE);
    shift_tool::pick_base(world, COPY, center);
}

#[given("Copy has Clipboard and Precise Input unchecked")]
fn copy_clipboard_precise_unchecked(world: &mut BddWorld) {
    shift_tool::open_with(world, COPY, &[(CLIPBOARD, false), (PRECISE, false)]);
}

#[when("Optimize for Single Selection is enabled")]
fn enable_optimize_single(world: &mut BddWorld) {
    rotate_tool::set_option(world, OPTIMIZE, true);
}

#[when("the ellipse perimeter is selected")]
#[when("the source ellipse is selected")]
fn select_ellipse_perimeter(world: &mut BddWorld) {
    shift_tool::pick_round(world, ELLIPSE);
}

#[then("Base Point becomes active without clicking its button")]
#[then("the status requests a base point")]
#[then("Copy requests a base point")]
fn status_requests_base_point(world: &mut BddWorld) {
    shift_tool::asks_for_base(world, COPY);
}

#[given(
    "the user opens Copy, enables single-selection optimization and Precise Input, and selects the ellipse"
)]
#[given(
    "the user opens Copy, enables Precise Input and single-selection optimization, and selects the ellipse"
)]
fn open_copy_precise_opt_select_ellipse(world: &mut BddWorld) {
    shift_tool::open_with(world, COPY, &[(OPTIMIZE, true)]);
    shift_precise::switch_on(world, COPY);
    shift_tool::pick_round(world, ELLIPSE);
    shift_tool::asks_for_base(world, COPY);
}

#[given("X/Y mode and Relative reference are selected")]
fn xy_and_relative_selected(world: &mut BddWorld) {
    shift_precise::choose_mode(world, XY);
    shift_precise::set_reference(world, "Relative");
}

#[given("Relative reference is selected")]
fn relative_reference_selected(world: &mut BddWorld) {
    shift_precise::set_reference(world, "Relative");
}

#[when("the ellipse center is chosen as base point")]
#[when("the ellipse center is accepted as base point")]
fn choose_ellipse_center_base(world: &mut BddWorld) {
    pick_center(world);
}

#[when("individual keys enter X=20 and Y=0")]
fn enter_x20_y0(world: &mut BddWorld) {
    shift_precise::type_pair(world, XY, ["20", "0"]);
    shift_tool::typed(world, [2.0, 0.0]);
}

#[then("both the source and the upper ellipse remain visible")]
fn source_and_upper_ellipse_visible(world: &mut BddWorld) {
    shift_tool::is_copied(world);
    let [right, up] = shift_tool::shift_on_screen(world);
    assert!(
        up > right.abs(),
        "copy: expected it above, got {right} mm right and {up} mm up"
    );
}

#[then("the upper ellipse returns while the source remains")]
fn upper_ellipse_returns(world: &mut BddWorld) {
    rotate_state::is_at(world, 0);
}

#[then("only the upper ellipse disappears")]
#[then("only the original ellipse remains")]
#[then("only the source ellipse remains")]
#[then("the added ellipse disappears")]
#[then("the copy disappears")]
fn only_original_ellipse_remains(world: &mut BddWorld) {
    rotate_state::is_at(world, 1);
}

#[given("Copy has Clipboard checked and the ellipse selected")]
fn copy_clipboard_checked_ellipse_selected(world: &mut BddWorld) {
    shift_tool::open_with(world, COPY, &[(CLIPBOARD, true)]);
    shift_tool::pick_round(world, ELLIPSE);
}

#[when("the center base and displaced endpoint are clicked")]
fn click_center_base_and_endpoint(world: &mut BddWorld) {
    pick_center(world);
    shift_tool::pick_end(world, CLICKED);
    shift_tool::is_copied(world);
}

#[then("the source and first displaced ellipse remain")]
fn source_and_first_ellipse_remain(world: &mut BddWorld) {
    rotate_state::is_at(world, 0);
}

#[when("Ctrl+V is pressed at the pointer position")]
fn ctrl_v_at_pointer(world: &mut BddWorld) {
    ops::press_ctrl(world, 'v');
}

#[then("a third ellipse appears without a paste dialog or additional placement click")]
fn third_ellipse_appears(world: &mut BddWorld) {
    expect::dialog_open(world, false);
    rotate_state::has_more(world, ELLIPSE, 1);
}

#[then("only the pasted ellipse disappears")]
fn only_pasted_ellipse_disappears(world: &mut BddWorld) {
    rotate_state::is_at(world, 1);
}

#[then("the pasted ellipse returns")]
fn pasted_ellipse_returns(world: &mut BddWorld) {
    rotate_state::is_at(world, 0);
}

#[then("the pasted ellipse and first displaced copy are removed and the source remains")]
fn pasted_and_first_removed_source_remains(world: &mut BddWorld) {
    rotate_state::is_at(world, 2);
}

#[given(
    "the user enables Clipboard, Precise Input and Optimize for Single Selection, copies the ellipse and pastes it in the same sketch"
)]
fn enable_all_options_copy_and_paste(world: &mut BddWorld) {
    shift_tool::open_with(world, COPY, &[(CLIPBOARD, true), (OPTIMIZE, true)]);
    shift_precise::switch_on(world, COPY);
    shift_tool::pick_round(world, ELLIPSE);
    click_center_base_and_endpoint(world);
    shift_tool::finish(world);
    ctrl_v_at_pointer(world);
    rotate_state::has_more(world, ELLIPSE, 1);
}

#[given("the user undoes the pasted ellipse and the copied ellipse in this session")]
fn undo_paste_and_copy(world: &mut BddWorld) {
    for back in [1, 2] {
        ops::undo(world);
        rotate_state::is_at(world, back);
    }
    rotate_state::note(world);
}

#[when("Copy is reopened")]
fn reopen_copy(world: &mut BddWorld) {
    shift_tool::open(world, COPY);
}

#[then("Clipboard is unchecked and Precise Input and optimization are checked")]
fn reopened_copy_options(world: &mut BddWorld) {
    expect::widget_checked(world, &[CLIPBOARD], false);
    rotate_tool::options_are(world, &[PRECISE, OPTIMIZE], true);
}

#[then("Copy and its toolbar close without an added ellipse")]
fn copy_and_toolbar_close_no_ellipse(world: &mut BddWorld) {
    shift_tool::ended_unchanged(world, COPY);
}

#[given("Copy has the ellipse selected with X/Y precise input")]
#[given("Copy is at Base Point with the ellipse selected and X/Y input visible")]
fn copy_ellipse_selected_xy_precise(world: &mut BddWorld) {
    open_at_base(world);
}

#[when("Absolute is selected before the base point")]
#[when("Absolute is selected again")]
fn select_absolute_reference(world: &mut BddWorld) {
    shift_precise::set_reference(world, "Absolute");
}

#[then("the triad moves to the visible sketch origin")]
#[then("the triad moves back to the visible origin")]
fn triad_at_visible_origin(world: &mut BddWorld) {
    shift_precise::triad_is_at(world, [0.0; 2]);
}

#[then("Copy requests an endpoint and the triad returns to the source center")]
fn copy_requests_endpoint_triad_at_center(world: &mut BddWorld) {
    shift_tool::asks_for_end(world, COPY);
    let center = shift_tool::center_of(world, ELLIPSE);
    shift_precise::triad_is_at(world, center);
}

#[then("the reference icon returns to the Relative appearance")]
fn reference_icon_relative(world: &mut BddWorld) {
    expect::text_shown(world, &["Relative reference"]);
}

#[given(
    "the user opens Copy, selects the ellipse, enables X/Y precise input, accepts its center as base and selects Absolute at endpoint entry"
)]
fn setup_absolute_endpoint_entry(world: &mut BddWorld) {
    open_at_base(world);
    pick_center(world);
    shift_precise::set_reference(world, "Absolute");
}
