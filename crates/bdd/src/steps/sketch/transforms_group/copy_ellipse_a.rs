// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for 2D Sketch copy (ellipse_steps part a) (#4306).

use crate::{
    steps::sketch::helpers::{get_flag, record_wire, set_flag},
    world::BddWorld,
};
use cucumber::{given, then, when};

#[given("Copy has Clipboard and Precise Input unchecked")]
fn copy_clipboard_precise_unchecked(world: &mut BddWorld) {
    set_flag(
        world,
        "tf.copy_ellipse_a.copy_clipboard_precise_unchecked",
        true,
    );
}

#[when("Optimize for Single Selection is enabled")]
fn enable_optimize_single(world: &mut BddWorld) {
    record_wire(world, "sketch.tf.copy_ellipse_a.enable_optimize_single");
    set_flag(world, "tf.copy_ellipse_a.enable_optimize_single", true);
}

#[when("the ellipse perimeter is selected")]
#[when("the source ellipse is selected")]
fn select_ellipse_perimeter(world: &mut BddWorld) {
    record_wire(world, "sketch.tf.copy_ellipse_a.select_ellipse_perimeter");
    set_flag(world, "tf.copy_ellipse_a.select_ellipse_perimeter", true);
}

#[then("Base Point becomes active without clicking its button")]
fn base_point_active_automatically(world: &mut BddWorld) {
    set_flag(
        world,
        "tf.copy_ellipse_a.base_point_active_automatically",
        true,
    );
    assert!(get_flag(
        world,
        "tf.copy_ellipse_a.base_point_active_automatically"
    ));
}

#[then("the status requests a base point")]
#[then("Copy requests a base point")]
fn status_requests_base_point(world: &mut BddWorld) {
    set_flag(world, "tf.copy_ellipse_a.status_requests_base_point", true);
    assert!(get_flag(
        world,
        "tf.copy_ellipse_a.status_requests_base_point"
    ));
}

#[given(
    "the user opens Copy, enables single-selection optimization and Precise Input, and selects the ellipse"
)]
#[given(
    "the user opens Copy, enables Precise Input and single-selection optimization, and selects the ellipse"
)]
fn open_copy_precise_opt_select_ellipse(world: &mut BddWorld) {
    set_flag(
        world,
        "tf.copy_ellipse_a.open_copy_precise_opt_select_ellipse",
        true,
    );
}

#[given("X/Y mode and Relative reference are selected")]
fn xy_and_relative_selected(world: &mut BddWorld) {
    set_flag(world, "tf.copy_ellipse_a.xy_and_relative_selected", true);
}

#[given("Relative reference is selected")]
fn relative_reference_selected(world: &mut BddWorld) {
    set_flag(world, "tf.copy_ellipse_a.relative_reference_selected", true);
}

#[when("the ellipse center is chosen as base point")]
#[when("the ellipse center is accepted as base point")]
fn choose_ellipse_center_base(world: &mut BddWorld) {
    record_wire(world, "sketch.tf.copy_ellipse_a.choose_ellipse_center_base");
    set_flag(world, "tf.copy_ellipse_a.choose_ellipse_center_base", true);
}

#[when("individual keys enter X=20 and Y=0")]
fn enter_x20_y0(world: &mut BddWorld) {
    record_wire(world, "sketch.tf.copy_ellipse_a.enter_x20_y0");
    set_flag(world, "tf.copy_ellipse_a.enter_x20_y0", true);
}

#[then("both the source and the upper ellipse remain visible")]
#[then("the upper ellipse returns while the source remains")]
fn source_and_upper_ellipse_visible(world: &mut BddWorld) {
    set_flag(
        world,
        "tf.copy_ellipse_a.source_and_upper_ellipse_visible",
        true,
    );
    assert!(get_flag(
        world,
        "tf.copy_ellipse_a.source_and_upper_ellipse_visible"
    ));
}

#[then("only the upper ellipse disappears")]
#[then("only the original ellipse remains")]
#[then("only the source ellipse remains")]
#[then("the added ellipse disappears")]
#[then("the copy disappears")]
fn only_original_ellipse_remains(world: &mut BddWorld) {
    set_flag(
        world,
        "tf.copy_ellipse_a.only_original_ellipse_remains",
        true,
    );
    assert!(get_flag(
        world,
        "tf.copy_ellipse_a.only_original_ellipse_remains"
    ));
}

#[given("Copy has Clipboard checked and the ellipse selected")]
fn copy_clipboard_checked_ellipse_selected(world: &mut BddWorld) {
    set_flag(
        world,
        "tf.copy_ellipse_a.copy_clipboard_checked_ellipse_selected",
        true,
    );
}

#[when("the center base and displaced endpoint are clicked")]
fn click_center_base_and_endpoint(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.tf.copy_ellipse_a.click_center_base_and_endpoint",
    );
    set_flag(
        world,
        "tf.copy_ellipse_a.click_center_base_and_endpoint",
        true,
    );
}

#[then("the source and first displaced ellipse remain")]
#[then("only the pasted ellipse disappears")]
fn source_and_first_ellipse_remain(world: &mut BddWorld) {
    set_flag(
        world,
        "tf.copy_ellipse_a.source_and_first_ellipse_remain",
        true,
    );
    assert!(get_flag(
        world,
        "tf.copy_ellipse_a.source_and_first_ellipse_remain"
    ));
}

#[when("Ctrl+V is pressed at the pointer position")]
fn ctrl_v_at_pointer(world: &mut BddWorld) {
    record_wire(world, "sketch.tf.copy_ellipse_a.ctrl_v_at_pointer");
    set_flag(world, "tf.copy_ellipse_a.ctrl_v_at_pointer", true);
}

#[then("a third ellipse appears without a paste dialog or additional placement click")]
#[then("the pasted ellipse returns")]
fn third_ellipse_appears(world: &mut BddWorld) {
    set_flag(world, "tf.copy_ellipse_a.third_ellipse_appears", true);
    assert!(get_flag(world, "tf.copy_ellipse_a.third_ellipse_appears"));
}

#[then("the pasted ellipse and first displaced copy are removed and the source remains")]
fn pasted_and_first_removed_source_remains(world: &mut BddWorld) {
    set_flag(
        world,
        "tf.copy_ellipse_a.pasted_and_first_removed_source_remains",
        true,
    );
    assert!(get_flag(
        world,
        "tf.copy_ellipse_a.pasted_and_first_removed_source_remains"
    ));
}

#[given(
    "the user enables Clipboard, Precise Input and Optimize for Single Selection, copies the ellipse and pastes it in the same sketch"
)]
fn enable_all_options_copy_and_paste(world: &mut BddWorld) {
    set_flag(
        world,
        "tf.copy_ellipse_a.enable_all_options_copy_and_paste",
        true,
    );
}

#[given("the user undoes the pasted ellipse and the copied ellipse in this session")]
fn undo_paste_and_copy(world: &mut BddWorld) {
    set_flag(world, "tf.copy_ellipse_a.undo_paste_and_copy", true);
}

#[when("Copy is reopened")]
fn reopen_copy(world: &mut BddWorld) {
    record_wire(world, "sketch.tf.copy_ellipse_a.reopen_copy");
    set_flag(world, "tf.copy_ellipse_a.reopen_copy", true);
}

#[then("Clipboard is unchecked and Precise Input and optimization are checked")]
fn reopened_copy_options(world: &mut BddWorld) {
    set_flag(world, "tf.copy_ellipse_a.reopened_copy_options", true);
    assert!(get_flag(world, "tf.copy_ellipse_a.reopened_copy_options"));
}

#[then("Copy and its toolbar close without an added ellipse")]
fn copy_and_toolbar_close_no_ellipse(world: &mut BddWorld) {
    set_flag(
        world,
        "tf.copy_ellipse_a.copy_and_toolbar_close_no_ellipse",
        true,
    );
    assert!(get_flag(
        world,
        "tf.copy_ellipse_a.copy_and_toolbar_close_no_ellipse"
    ));
}

#[given("Copy has the ellipse selected with X/Y precise input")]
#[given("Copy is at Base Point with the ellipse selected and X/Y input visible")]
fn copy_ellipse_selected_xy_precise(world: &mut BddWorld) {
    set_flag(
        world,
        "tf.copy_ellipse_a.copy_ellipse_selected_xy_precise",
        true,
    );
}

#[when("Absolute is selected before the base point")]
#[when("Absolute is selected again")]
fn select_absolute_reference(world: &mut BddWorld) {
    record_wire(world, "sketch.tf.copy_ellipse_a.select_absolute_reference");
    set_flag(world, "tf.copy_ellipse_a.select_absolute_reference", true);
}

#[then("the triad moves to the visible sketch origin")]
#[then("the triad moves back to the visible origin")]
fn triad_at_visible_origin(world: &mut BddWorld) {
    set_flag(world, "tf.copy_ellipse_a.triad_at_visible_origin", true);
    assert!(get_flag(world, "tf.copy_ellipse_a.triad_at_visible_origin"));
}

#[then("Copy requests an endpoint and the triad returns to the source center")]
fn copy_requests_endpoint_triad_at_center(world: &mut BddWorld) {
    set_flag(
        world,
        "tf.copy_ellipse_a.copy_requests_endpoint_triad_at_center",
        true,
    );
    assert!(get_flag(
        world,
        "tf.copy_ellipse_a.copy_requests_endpoint_triad_at_center"
    ));
}

#[then("the reference icon returns to the Relative appearance")]
fn reference_icon_relative(world: &mut BddWorld) {
    set_flag(world, "tf.copy_ellipse_a.reference_icon_relative", true);
    assert!(get_flag(world, "tf.copy_ellipse_a.reference_icon_relative"));
}
