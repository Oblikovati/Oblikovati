// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for 2D Sketch scale (measure_steps part b) (#4306).

use super::{
    ops, rotate_state, rotate_tool, scale_tool, shift_precise, shift_tool, stretch_window,
};
use crate::steps::{
    expect,
    sketch::{format_text_group::precise_tool, trace},
};
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[when("Undo and Redo are invoked")]
fn undo_and_redo_invoked(world: &mut BddWorld) {
    scale_tool::undo_and_redo(world);
}

#[then("the longer and shorter visible results return together respectively")]
fn longer_and_shorter_returned(world: &mut BddWorld) {
    rotate_state::is_at(world, 0);
}

#[when("Undo is invoked again")]
fn undo_invoked_again(world: &mut BddWorld) {
    ops::undo(world);
}

#[then("the saved visible geometry returns")]
fn saved_visible_geometry_returns(world: &mut BddWorld) {
    rotate_state::is_at(world, 1);
    trace::is_unchanged(world);
}

#[given("Scale has precise input enabled and the diagonal selected")]
fn scale_precise_enabled_diag_selected(world: &mut BddWorld) {
    scale_tool::open(world, true, false);
    rotate_tool::pick_lines(world, &[0]);
}

#[when("Base Point is selected and the overlapping dialog is moved down")]
fn base_point_selected_dialog_moved(world: &mut BddWorld) {
    shift_tool::request_base(world, scale_tool::SCALE);
    stretch_window::drag_window(world);
    precise_tool::press(world, "Coordinate mode");
}

#[then("the coordinate menu offers four coordinate modes")]
fn coord_menu_offers_four_modes(world: &mut BddWorld) {
    shift_precise::offers_modes(world);
}

#[when("Distance and X axis angle is chosen")]
fn choose_distance_and_angle(world: &mut BddWorld) {
    ops::click_ui(world, "Distance and X axis angle");
}

#[then("Distance and Angle fields appear")]
fn distance_and_angle_fields_appear(world: &mut BddWorld) {
    for field in ["Distance", shift_precise::ANGLE] {
        expect::field_enabled(world, field, true);
    }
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
    shift_tool::asks_for_base(world, scale_tool::SCALE);
    rotate_state::is_at(world, 0);
}

#[when("the settings menu opens")]
fn settings_menu_opens(world: &mut BddWorld) {
    shift_precise::open_settings(world);
}

#[then("Pin Mini-Toolbar Position Auto Fade and Close are listed")]
fn settings_menu_items_listed(world: &mut BddWorld) {
    expect::text_shown(world, &["Pin Mini-Toolbar Position", "Auto Fade", "Close"]);
}

#[then("the toolbar hides and Precise Input becomes unchecked")]
fn toolbar_hides_precise_unchecked(world: &mut BddWorld) {
    shift_precise::is_closed(world);
    rotate_tool::options_are(world, &[rotate_tool::PRECISE], false);
}

#[when("optimization is enabled and Escape is pressed")]
fn opt_enabled_and_escape(world: &mut BddWorld) {
    rotate_tool::set_option(world, rotate_tool::OPTIMIZE, true);
    ops::tap_key(world, "Escape");
}

#[then("Scale closes without Apply")]
fn scale_closes_without_apply(world: &mut BddWorld) {
    shift_tool::ended_unchanged(world, scale_tool::SCALE);
}
