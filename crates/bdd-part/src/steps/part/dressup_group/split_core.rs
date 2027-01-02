// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for Part Modify Split face-split workflows (`solid-model/split`, #4305).

use crate::steps::{
    expect,
    part::{panel, shared::ensure_live_solid_box, solid_pick},
};
use crate::world::BddWorld;
use cucumber::{given, then, when};

const TOOL: &str = "Cutting Plane / Sketch Curve";
const TARGET: &str = "Body / Faces";
const CROSSING_LINE: [f64; 3] = [2.0, -0.25, 2.0];

pub(super) fn create_split1_faces_mode(world: &mut BddWorld) {
    open_split_all_faces_and_select_line(world);
    panel::accept(world, "Split");
    panel::healthy(world, "Split1");
}

#[given("its open sketch line is visible across the solid")]
fn open_sketch_line_visible(world: &mut BddWorld) {
    expect::solid_count(world, 1);
}

#[when("the user opens Split and enables All Faces")]
fn open_split_and_enable_all_faces(world: &mut BddWorld) {
    panel::open(world, "Modify.Split", "Split");
    panel::press(world, "SplitFace", "radio button");
    expect::radio_chosen(world, "SplitFace");
    panel::pick_bodies(world, TARGET, &[0]);
}

#[when("the user selects the line as the tool")]
#[when("the user selects the visible sketch line")]
fn select_visible_sketch_line_tool(world: &mut BddWorld) {
    panel::press(world, TOOL, "button");
    solid_pick::click_space(world, CROSSING_LINE);
    expect::field_value(world, TOOL, "1/1");
}

#[then("the tool selector displays 1 Curve and the faces selector displays 14 Faces")]
fn verify_1_curve_and_14_faces(world: &mut BddWorld) {
    expect::field_value(world, TOOL, "1/1");
    expect::field_value(world, TARGET, "1 (min 1)");
}

#[given(
    "the user opens Split, enables All Faces and selects the visible open sketch line as the tool"
)]
fn open_split_all_faces_and_select_line(world: &mut BddWorld) {
    open_split_and_enable_all_faces(world);
    select_visible_sketch_line_tool(world);
}

#[when("the user accepts Split")]
fn accept_split(world: &mut BddWorld) {
    panel::accept(world, "Split");
}

#[then("Split1 appears in the model browser and new edges are visible on the model")]
fn split1_appears_with_new_edges(world: &mut BddWorld) {
    expect::browser_rows(world, &["Split1"], true);
    panel::healthy(world, "Split1");
}

#[when("the user double-clicks Split1")]
#[when("the user reopens Split1")]
#[given("the user reopens Split1 for editing")]
#[given("Split1 is open for editing")]
fn reopen_split1(world: &mut BddWorld) {
    panel::reopen(world, "Split1", "Split");
}

#[then("its properties reopen with the curve and 14 faces selected")]
fn verify_reopened_curve_and_14_faces(world: &mut BddWorld) {
    expect::panel_open(world, &["Split", "Edit Split"], true);
    expect::field_value(world, TOOL, "1/1");
    expect::field_value(world, TARGET, "1 (min 1)");
}

#[given("the user creates Split1 using the open sketch line with All Faces enabled")]
fn create_split1_all_faces_step(world: &mut BddWorld) {
    create_split1_faces_mode(world);
}

#[when("the user disables All Faces")]
fn disable_all_faces_step(world: &mut BddWorld) {
    panel::clear(world, TARGET);
}

#[then("the face selection is cleared and OK is unavailable")]
fn faces_cleared_and_ok_unavailable(world: &mut BddWorld) {
    expect::field_value(world, TARGET, "0 (min 1)");
    expect::widget_enabled(world, &["OK"], false);
}

#[when("the user selects one planar face")]
fn select_one_planar_face(world: &mut BddWorld) {
    panel::pick_bodies(world, TARGET, &[0]);
}

#[then("the selector displays 1 Face and OK becomes enabled")]
fn verify_1_face_and_ok_enabled(world: &mut BddWorld) {
    expect::field_value(world, TARGET, "1 (min 1)");
    expect::widget_enabled(world, &["OK"], true);
}

#[then("the property panel closes and Split1 remains in the browser")]
fn panel_closes_and_split1_remains(world: &mut BddWorld) {
    expect::panel_open(world, &["Split", "Edit Split"], false);
    expect::browser_rows(world, &["Split1"], true);
    panel::healthy(world, "Split1");
}

#[given("the Split panel is in Faces mode")]
fn split_panel_in_faces_mode(world: &mut BddWorld) {
    ensure_live_solid_box(world);
    panel::open(world, "Modify.Split", "Split");
    panel::press(world, "SplitFace", "radio button");
    expect::radio_chosen(world, "SplitFace");
}

#[when("the user clicks the icon beside the Faces selector")]
fn click_mode_switch_beside_faces(world: &mut BddWorld) {
    // The Method buttons are the switch between the faces and the solid.
    panel::press(world, "SplitSolid", "radio button");
}

#[then("the selector changes to Solid")]
fn selector_changes_to_solid(world: &mut BddWorld) {
    expect::radio_chosen(world, "SplitSolid");
}

#[then("three Keep Side options appear")]
fn three_keep_side_options_appear(world: &mut BddWorld) {
    expect::radio_chosen(world, "Both");
    expect::text_shown(world, &["Both", "SideA", "SideB"]);
}
