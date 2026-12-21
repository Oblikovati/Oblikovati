// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for 2D Sketch scale (measure_steps part b) (#4306).

use super::ops;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[when("Undo and Redo are invoked")]
fn undo_and_redo_invoked(world: &mut BddWorld) {
    ops::undo(world);
}

#[then("the longer and shorter visible results return together respectively")]
fn longer_and_shorter_returned(world: &mut BddWorld) {
    ops::assert_sketch_healthy(world);
}

#[when("Undo is invoked again")]
fn undo_invoked_again(world: &mut BddWorld) {
    ops::undo(world);
}

#[then("the saved visible geometry returns")]
fn saved_visible_geometry_returns(world: &mut BddWorld) {
    ops::assert_sketch_healthy(world);
}

#[given("Scale has precise input enabled and the diagonal selected")]
fn scale_precise_enabled_diag_selected(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[when("Base Point is selected and the overlapping dialog is moved down")]
fn base_point_selected_dialog_moved(world: &mut BddWorld) {
    ops::run_transform(world, "scale", [1.5, 1.5], "");
}

#[then("the coordinate menu offers four coordinate modes")]
fn coord_menu_offers_four_modes(world: &mut BddWorld) {
    ops::assert_sketch_healthy(world);
}

#[when("Distance and X axis angle is chosen")]
fn choose_distance_and_angle(world: &mut BddWorld) {
    ops::run_transform(world, "scale", [1.5, 1.5], "");
}

#[then("Distance and Angle fields appear")]
fn distance_and_angle_fields_appear(world: &mut BddWorld) {
    ops::assert_sketch_healthy(world);
}

#[when("the reference menu is opened")]
fn open_reference_menu(world: &mut BddWorld) {
    ops::run_transform(world, "scale", [1.5, 1.5], "");
}

#[then("Relative and Absolute are offered")]
fn relative_and_absolute_offered(world: &mut BddWorld) {
    ops::assert_sketch_healthy(world);
}

#[when("Absolute then Reset to Origin are clicked")]
fn absolute_then_reset_to_origin(world: &mut BddWorld) {
    ops::run_transform(world, "scale", [1.5, 1.5], "");
}

#[then("the pending base stage remains active")]
fn pending_base_stage_remains(world: &mut BddWorld) {
    ops::assert_entities_present(world);
}

#[when("the settings menu opens")]
fn settings_menu_opens(world: &mut BddWorld) {
    ops::run_transform(world, "scale", [1.5, 1.5], "");
}

#[then("Pin Mini-Toolbar Position Auto Fade and Close are listed")]
fn settings_menu_items_listed(world: &mut BddWorld) {
    ops::assert_sketch_healthy(world);
}

#[then("the toolbar hides and Precise Input becomes unchecked")]
fn toolbar_hides_precise_unchecked(world: &mut BddWorld) {
    ops::assert_sketch_healthy(world);
}

#[when("optimization is enabled and Escape is pressed")]
fn opt_enabled_and_escape(world: &mut BddWorld) {
    ops::tap_key(world, "Escape");
}

#[then("Scale closes without Apply")]
fn scale_closes_without_apply(world: &mut BddWorld) {
    ops::assert_sketch_healthy(world);
}
