// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Model Browser Cucumber steps: `relationships_reps` (#4307).

use super::ops;
use crate::steps::expect;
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
fn sketch_selected(_world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    expect::not_implemented(&step.value);
}

#[then("its Parents list contains the XY plane and center point")]
#[then("the Parents list contains the XY plane and center point")]
fn sketch_parents(_world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    expect::not_implemented(&step.value);
}

#[then("its Children list contains the extrusion")]
#[then("the Children list contains the extrusion")]
fn sketch_children(_world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    expect::not_implemented(&step.value);
}

#[when("I select the XY plane in the Parents list")]
#[when("the user selects the XY plane in the Parents list")]
fn choose_plane(world: &mut BddWorld) {
    ops::click_control(world, "XY Plane");
}

#[then("the XY plane row is highlighted in the model browser")]
fn plane_row_lit(_world: &mut BddWorld) {
    expect::not_implemented("the XY plane row is highlighted in the model browser");
}

#[then("the plane is highlighted in the viewport")]
fn plane_tinted(_world: &mut BddWorld) {
    expect::not_implemented("the plane is highlighted in the viewport");
}

#[when("I select the extrusion in the Children list")]
#[when("the user selects the extrusion in the Children list")]
fn choose_extrusion(world: &mut BddWorld) {
    ops::click_control(world, "Extrusion");
}

#[then("the extrusion row and its solid edges are highlighted")]
#[then("the extrusion row and block edges are highlighted")]
fn extrusion_lit(_world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    expect::not_implemented(&step.value);
}

#[when("I activate the navigation control beside the extrusion")]
#[when("the user activates the navigation control beside the extrusion")]
fn go_to_extrusion(world: &mut BddWorld) {
    ops::click_control(world, "Extrusion");
}

#[then("the dialog identifies the extrusion as the selected item")]
fn extrusion_selected(_world: &mut BddWorld) {
    expect::not_implemented("the dialog identifies the extrusion as the selected item");
}

#[then("its Parents list contains the XY plane and the sketch")]
fn extrusion_parents(_world: &mut BddWorld) {
    expect::not_implemented("its Parents list contains the XY plane and the sketch");
}

#[then("its Children list is empty")]
fn no_children(_world: &mut BddWorld) {
    expect::not_implemented("its Children list is empty");
}

#[then("the Children list is empty")]
fn no_children_2(_world: &mut BddWorld) {
    expect::not_implemented("the Children list is empty");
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
fn xy_selected(_world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    expect::not_implemented(&step.value);
}

#[then("the Parents list is empty")]
fn no_parents(_world: &mut BddWorld) {
    expect::not_implemented("the Parents list is empty");
}

#[then("the Children list contains the sketch and the extrusion")]
fn plane_children(_world: &mut BddWorld) {
    expect::not_implemented("the Children list contains the sketch and the extrusion");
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
fn yz_selected(_world: &mut BddWorld) {
    expect::not_implemented("the dialog identifies the YZ plane as the selected item");
}

#[then("the YZ plane remains highlighted in the viewport")]
fn yz_stays(_world: &mut BddWorld) {
    expect::not_implemented("the YZ plane remains highlighted in the viewport");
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
fn checked_primary_model_state(_world: &mut BddWorld) {
    expect::not_implemented("a checked Primary entry appears beneath it");
}

#[when("the user expands the View branch")]
fn expand_view_branch(world: &mut BddWorld) {
    ops::click_control(world, "View");
}

#[then("Primary, Isometric, Front, Top and Right entries appear beneath it")]
fn all_builtin_view_rows(_world: &mut BddWorld) {
    expect::not_implemented("Primary, Isometric, Front, Top and Right entries appear beneath it");
}

#[when("the user right-clicks the Primary view entry")]
fn open_primary_view_menu(world: &mut BddWorld) {
    ops::right_click_control(world, "View");
}

#[then("the entry is selected")]
fn primary_view_entry_selected(_world: &mut BddWorld) {
    expect::not_implemented("the entry is selected");
}

#[then("its context menu offers Activate and Copy")]
fn primary_view_menu_actions(world: &mut BddWorld) {
    expect::text_shown(world, &["Activate", "Copy"]);
}

#[then("Lock is unavailable")]
fn primary_view_lock_unavailable(world: &mut BddWorld) {
    expect::widget_enabled(world, &["Lock"], false);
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
fn model_state_primary_still_visible(_world: &mut BddWorld) {
    expect::not_implemented("the checked Primary model-state entry remains visible");
}

#[then("the part viewport remains empty")]
fn empty_part_viewport(_world: &mut BddWorld) {
    expect::not_implemented("the part viewport remains empty");
}
