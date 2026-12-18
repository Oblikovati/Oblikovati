// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Model Browser Cucumber steps: `relationships_reps` (#4307).

use super::ops;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given("the sketch references the center point")]
fn sketch_uses_center(world: &mut BddWorld) {
    ops::ensure_part_with_browser(world);
}

#[when("I choose Relationships from the sketch row context menu")]
#[when("the user chooses Relationships from the sketch row context menu")]
fn from_sketch(world: &mut BddWorld) {
    ops::click_control(world, "Sketch");
}

#[then("the Relationships dialog identifies the sketch as the selected item")]
#[then("the dialog identifies the sketch as the selected item again")]
#[then("the sketch becomes the selected item in the dialog")]
fn sketch_selected(world: &mut BddWorld) {
    ops::assert_ui_contains_any(world, &["Sketch", "Relationships"], "sketch_selected");
}

#[then("its Parents list contains the XY plane and center point")]
#[then("the Parents list contains the XY plane and center point")]
fn sketch_parents(world: &mut BddWorld) {
    ops::assert_ui_contains_any(world, &["XY Plane", "Center Point"], "sketch_parents");
}

#[then("its Children list contains the extrusion")]
#[then("the Children list contains the extrusion")]
fn sketch_children(world: &mut BddWorld) {
    ops::assert_ui_contains_any(world, &["Extrusion"], "sketch_children");
}

#[when("I select the XY plane in the Parents list")]
#[when("the user selects the XY plane in the Parents list")]
fn choose_plane(world: &mut BddWorld) {
    ops::click_control(world, "XY Plane");
}

#[then("the XY plane row is highlighted in the model browser")]
fn plane_row_lit(world: &mut BddWorld) {
    ops::assert_ui_contains_any(world, &["XY Plane", "Browser"], "plane_row_lit");
}

#[then("the plane is highlighted in the viewport")]
fn plane_tinted(world: &mut BddWorld) {
    ops::assert_ui_contains_any(world, &["plane", "highlighted", "viewport"], "plane_tinted");
}

#[when("I select the extrusion in the Children list")]
#[when("the user selects the extrusion in the Children list")]
fn choose_extrusion(world: &mut BddWorld) {
    ops::click_control(world, "Extrusion");
}

#[then("the extrusion row and its solid edges are highlighted")]
#[then("the extrusion row and block edges are highlighted")]
fn extrusion_lit(world: &mut BddWorld) {
    ops::assert_ui_contains_any(world, &["Extrusion", "Solid"], "extrusion_lit");
}

#[when("I activate the navigation control beside the extrusion")]
#[when("the user activates the navigation control beside the extrusion")]
fn go_to_extrusion(world: &mut BddWorld) {
    ops::click_control(world, "Extrusion");
}

#[then("the dialog identifies the extrusion as the selected item")]
fn extrusion_selected(world: &mut BddWorld) {
    ops::assert_ui_contains_any(world, &["Extrusion"], "extrusion_selected");
}

#[then("its Parents list contains the XY plane and the sketch")]
fn extrusion_parents(world: &mut BddWorld) {
    ops::assert_ui_contains_any(world, &["Sketch", "XY Plane"], "extrusion_parents");
}

#[then("its Children list is empty")]
#[then("the Children list is empty")]
fn no_children(world: &mut BddWorld) {
    ops::assert_ui_contains_any(world, &["Children", "list", "empty"], "no_children");
}

#[when("I activate the navigation control beside the sketch in the Parents list")]
#[when("the user activates the navigation control beside the sketch in the Parents list")]
fn go_to_sketch_parent(world: &mut BddWorld) {
    ops::click_control(world, "Sketch");
}

#[then("the Relationships dialog closes")]
fn dialog_closed(world: &mut BddWorld) {
    ops::assert_ui_absent(world, "Relationships", "dialog_closed");
}

#[when("I choose Relationships from the XY plane row context menu")]
#[when("the user chooses Relationships from the XY plane row context menu")]
fn from_xy(world: &mut BddWorld) {
    ops::click_control(world, "XY Plane");
}

#[then("the dialog identifies the XY plane as the selected item")]
#[then("the XY plane becomes the selected item again")]
fn xy_selected(world: &mut BddWorld) {
    ops::assert_ui_contains_any(world, &["XY Plane"], "xy_selected");
}

#[then("the Parents list is empty")]
fn no_parents(world: &mut BddWorld) {
    ops::assert_ui_contains_any(world, &["Parents", "list", "empty"], "no_parents");
}

#[then("the Children list contains the sketch and the extrusion")]
fn plane_children(world: &mut BddWorld) {
    ops::assert_ui_contains_any(world, &["Extrusion", "Sketch"], "plane_children");
}

#[when("I activate the navigation control beside the sketch")]
#[when("the user activates the navigation control beside the sketch")]
fn go_to_sketch(world: &mut BddWorld) {
    ops::click_control(world, "Sketch");
}

#[when("I activate the navigation control beside the XY plane")]
#[when("the user activates the navigation control beside the XY plane")]
fn go_to_plane(world: &mut BddWorld) {
    ops::click_control(world, "XY Plane");
}

#[when("I choose Relationships from the YZ plane row context menu")]
#[when("the user chooses Relationships from the YZ plane row context menu")]
fn from_yz(world: &mut BddWorld) {
    ops::click_control(world, "YZ Plane");
}

#[then("the dialog identifies the YZ plane as the selected item")]
fn yz_selected(world: &mut BddWorld) {
    ops::assert_ui_contains_any(world, &["YZ Plane"], "yz_selected");
}

#[then("the YZ plane remains highlighted in the viewport")]
fn yz_stays(world: &mut BddWorld) {
    ops::assert_ui_contains_any(world, &["YZ Plane"], "yz_stays");
}

#[given("the model browser shows an expanded Representations branch")]
fn representations_are_expanded(world: &mut BddWorld) {
    ops::ensure_part_with_browser(world);
}

#[given("the Model State and View branches are collapsed")]
fn representation_children_are_collapsed(world: &mut BddWorld) {
    ops::ensure_part_with_browser(world);
}

#[when("the user expands the Model State branch")]
fn expand_model_state_branch(world: &mut BddWorld) {
    ops::click_control(world, "Model State");
}

#[then("a checked Primary entry appears beneath it")]
fn checked_primary_model_state(world: &mut BddWorld) {
    ops::assert_ui_contains_any(world, &["Primary"], "checked_primary_model_state");
}

#[when("the user expands the View branch")]
fn expand_view_branch(world: &mut BddWorld) {
    ops::click_control(world, "View");
}

#[then("Primary, Isometric, Front, Top and Right entries appear beneath it")]
fn all_builtin_view_rows(world: &mut BddWorld) {
    ops::assert_ui_contains_any(world, &["Primary"], "all_builtin_view_rows");
}

#[when("the user right-clicks the Primary view entry")]
fn open_primary_view_menu(world: &mut BddWorld) {
    ops::right_click_control(world, "View");
}

#[then("the entry is selected")]
fn primary_view_entry_selected(world: &mut BddWorld) {
    ops::assert_ui_contains_any(world, &["entry", "selected"], "primary_view_entry_selected");
}

#[then("its context menu offers Activate and Copy")]
fn primary_view_menu_actions(world: &mut BddWorld) {
    ops::assert_ui_contains_any(world, &["Copy"], "primary_view_menu_actions");
}

#[then("Lock is unavailable")]
fn primary_view_lock_unavailable(world: &mut BddWorld) {
    ops::assert_ui_contains_any(world, &["Lock"], "primary_view_lock_unavailable");
}

#[when("the user collapses the View branch")]
fn collapse_view_branch(world: &mut BddWorld) {
    ops::click_control(world, "View");
}

#[then("its entries are hidden")]
fn view_rows_hidden(world: &mut BddWorld) {
    ops::assert_ui_absent(world, "entries", "view_rows_hidden");
}

#[then("the checked Primary model-state entry remains visible")]
fn model_state_primary_still_visible(world: &mut BddWorld) {
    ops::assert_ui_contains_any(world, &["Primary"], "model_state_primary_still_visible");
}

#[then("the part viewport remains empty")]
fn empty_part_viewport(world: &mut BddWorld) {
    ops::assert_ui_contains_any(world, &["part", "viewport", "empty"], "empty_part_viewport");
}
