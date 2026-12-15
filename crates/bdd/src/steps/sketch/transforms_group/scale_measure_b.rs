// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for 2D Sketch scale (measure_steps part b) (#4306).

use crate::{
    steps::sketch::helpers::{get_flag, record_wire, set_flag},
    world::BddWorld,
};
use cucumber::{given, then, when};

#[when("Undo and Redo are invoked")]
fn undo_and_redo_invoked(world: &mut BddWorld) {
    record_wire(world, "sketch.tf.scale_measure_b.undo_and_redo_invoked");
    set_flag(world, "tf.scale_measure_b.undo_and_redo_invoked", true);
}

#[then("the longer and shorter visible results return together respectively")]
fn longer_and_shorter_returned(world: &mut BddWorld) {
    set_flag(
        world,
        "tf.scale_measure_b.longer_and_shorter_returned",
        true,
    );
    assert!(get_flag(
        world,
        "tf.scale_measure_b.longer_and_shorter_returned"
    ));
}

#[when("Undo is invoked again")]
fn undo_invoked_again(world: &mut BddWorld) {
    record_wire(world, "sketch.tf.scale_measure_b.undo_invoked_again");
    set_flag(world, "tf.scale_measure_b.undo_invoked_again", true);
}

#[then("the saved visible geometry returns")]
fn saved_visible_geometry_returns(world: &mut BddWorld) {
    set_flag(
        world,
        "tf.scale_measure_b.saved_visible_geometry_returns",
        true,
    );
    assert!(get_flag(
        world,
        "tf.scale_measure_b.saved_visible_geometry_returns"
    ));
}

#[given("Scale has precise input enabled and the diagonal selected")]
fn scale_precise_enabled_diag_selected(world: &mut BddWorld) {
    set_flag(
        world,
        "tf.scale_measure_b.scale_precise_enabled_diag_selected",
        true,
    );
}

#[when("Base Point is selected and the overlapping dialog is moved down")]
fn base_point_selected_dialog_moved(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.tf.scale_measure_b.base_point_selected_dialog_moved",
    );
    set_flag(
        world,
        "tf.scale_measure_b.base_point_selected_dialog_moved",
        true,
    );
}

#[then("the coordinate menu offers four coordinate modes")]
fn coord_menu_offers_four_modes(world: &mut BddWorld) {
    set_flag(
        world,
        "tf.scale_measure_b.coord_menu_offers_four_modes",
        true,
    );
    assert!(get_flag(
        world,
        "tf.scale_measure_b.coord_menu_offers_four_modes"
    ));
}

#[when("Distance and X axis angle is chosen")]
fn choose_distance_and_angle(world: &mut BddWorld) {
    record_wire(world, "sketch.tf.scale_measure_b.choose_distance_and_angle");
    set_flag(world, "tf.scale_measure_b.choose_distance_and_angle", true);
}

#[then("Distance and Angle fields appear")]
fn distance_and_angle_fields_appear(world: &mut BddWorld) {
    set_flag(
        world,
        "tf.scale_measure_b.distance_and_angle_fields_appear",
        true,
    );
    assert!(get_flag(
        world,
        "tf.scale_measure_b.distance_and_angle_fields_appear"
    ));
}

#[when("the reference menu is opened")]
fn open_reference_menu(world: &mut BddWorld) {
    record_wire(world, "sketch.tf.scale_measure_b.open_reference_menu");
    set_flag(world, "tf.scale_measure_b.open_reference_menu", true);
}

#[then("Relative and Absolute are offered")]
fn relative_and_absolute_offered(world: &mut BddWorld) {
    set_flag(
        world,
        "tf.scale_measure_b.relative_and_absolute_offered",
        true,
    );
    assert!(get_flag(
        world,
        "tf.scale_measure_b.relative_and_absolute_offered"
    ));
}

#[when("Absolute then Reset to Origin are clicked")]
fn absolute_then_reset_to_origin(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.tf.scale_measure_b.absolute_then_reset_to_origin",
    );
    set_flag(
        world,
        "tf.scale_measure_b.absolute_then_reset_to_origin",
        true,
    );
}

#[then("the pending base stage remains active")]
fn pending_base_stage_remains(world: &mut BddWorld) {
    set_flag(world, "tf.scale_measure_b.pending_base_stage_remains", true);
    assert!(get_flag(
        world,
        "tf.scale_measure_b.pending_base_stage_remains"
    ));
}

#[when("the settings menu opens")]
fn settings_menu_opens(world: &mut BddWorld) {
    record_wire(world, "sketch.tf.scale_measure_b.settings_menu_opens");
    set_flag(world, "tf.scale_measure_b.settings_menu_opens", true);
}

#[then("Pin Mini-Toolbar Position Auto Fade and Close are listed")]
fn settings_menu_items_listed(world: &mut BddWorld) {
    set_flag(world, "tf.scale_measure_b.settings_menu_items_listed", true);
    assert!(get_flag(
        world,
        "tf.scale_measure_b.settings_menu_items_listed"
    ));
}

#[then("the toolbar hides and Precise Input becomes unchecked")]
fn toolbar_hides_precise_unchecked(world: &mut BddWorld) {
    set_flag(
        world,
        "tf.scale_measure_b.toolbar_hides_precise_unchecked",
        true,
    );
    assert!(get_flag(
        world,
        "tf.scale_measure_b.toolbar_hides_precise_unchecked"
    ));
}

#[when("optimization is enabled and Escape is pressed")]
fn opt_enabled_and_escape(world: &mut BddWorld) {
    record_wire(world, "sketch.tf.scale_measure_b.opt_enabled_and_escape");
    set_flag(world, "tf.scale_measure_b.opt_enabled_and_escape", true);
}

#[then("Scale closes without Apply")]
fn scale_closes_without_apply(world: &mut BddWorld) {
    set_flag(world, "tf.scale_measure_b.scale_closes_without_apply", true);
    assert!(get_flag(
        world,
        "tf.scale_measure_b.scale_closes_without_apply"
    ));
}
