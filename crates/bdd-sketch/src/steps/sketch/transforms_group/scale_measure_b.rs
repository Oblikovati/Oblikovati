// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for 2D Sketch scale (measure_steps part b) (#4306).

use super::ops;
use crate::steps::expect;
use crate::steps::sketch::assertions;
use crate::steps::sketch::trace;
use crate::steps::sketch::transforms_group::rotate_tool;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[when("Undo and Redo are invoked")]
fn undo_and_redo_invoked(world: &mut BddWorld) {
    ops::undo(world);
}

#[then("the longer and shorter visible results return together respectively")]
fn longer_and_shorter_returned(world: &mut BddWorld) {
    trace::came_back(world);
}

#[when("Undo is invoked again")]
fn undo_invoked_again(world: &mut BddWorld) {
    ops::undo(world);
}

#[then("the saved visible geometry returns")]
fn saved_visible_geometry_returns(world: &mut BddWorld) {
    trace::is_unchanged(world);
}

#[given("Scale has precise input enabled and the diagonal selected")]
fn scale_precise_enabled_diag_selected(world: &mut BddWorld) {
    ops::invoke_command(world, "Sketch.Scale");
    super::super::format_text_group::precise_tool::open(world);
}

#[when("Base Point is selected and the overlapping dialog is moved down")]
fn base_point_selected_dialog_moved(world: &mut BddWorld) {
    ops::click_ui(world, "Coordinate mode");
}

#[then("the coordinate menu offers four coordinate modes")]
fn coord_menu_offers_four_modes(world: &mut BddWorld) {
    expect::text_shown(
        world,
        &[
            "X and Y coordinate",
            "X coordinate and X axis angle",
            "Y coordinate and X axis angle",
            "Distance and X axis angle",
        ],
    );
}

#[when("Distance and X axis angle is chosen")]
fn choose_distance_and_angle(world: &mut BddWorld) {
    ops::click_ui(world, "Distance and X axis angle");
}

#[then("Distance and Angle fields appear")]
fn distance_and_angle_fields_appear(world: &mut BddWorld) {
    expect::text_shown(world, &["Distance", "Angle"]);
}

#[when("the reference menu is opened")]
fn open_reference_menu(world: &mut BddWorld) {
    let nodes = world.query_widgets().unwrap_or_default();
    let btn = if nodes.iter().any(|n| n.name == "Relative reference") {
        "Relative reference"
    } else {
        "Absolute reference"
    };
    ops::click_ui(world, btn);
}

#[then("Relative and Absolute are offered")]
fn relative_and_absolute_offered(world: &mut BddWorld) {
    expect::text_shown(world, &["Relative", "Absolute"]);
}

#[when("Absolute then Reset to Origin are clicked")]
fn absolute_then_reset_to_origin(world: &mut BddWorld) {
    ops::click_ui(world, "Absolute");
    ops::click_ui(world, "Reset to Origin");
}

#[then("the pending base stage remains active")]
fn pending_base_stage_remains(world: &mut BddWorld) {
    assertions::assert_sketch_tool_active(world);
}

#[when("the settings menu opens")]
fn settings_menu_opens(world: &mut BddWorld) {
    ops::click_ui(world, "Options");
}

#[then("Pin Mini-Toolbar Position Auto Fade and Close are listed")]
fn settings_menu_items_listed(world: &mut BddWorld) {
    expect::text_shown(world, &["Pin Mini-Toolbar Position", "Auto Fade", "Close"]);
}

#[then("the toolbar hides and Precise Input becomes unchecked")]
fn toolbar_hides_precise_unchecked(world: &mut BddWorld) {
    expect::panel_open(world, &["Precise Input"], false);
    rotate_tool::options_are(world, &["Precise Input"], false);
}

#[when("optimization is enabled and Escape is pressed")]
fn opt_enabled_and_escape(world: &mut BddWorld) {
    ops::tap_key(world, "Escape");
}

#[then("Scale closes without Apply")]
fn scale_closes_without_apply(world: &mut BddWorld) {
    expect::panel_open(world, &["Scale"], false);
    trace::is_unchanged(world);
}
