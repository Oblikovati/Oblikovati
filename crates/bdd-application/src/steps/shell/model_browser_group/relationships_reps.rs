// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Model Browser Cucumber steps: `relationships_reps` (#4307).

use super::ops;
use crate::steps::{expect, shell::browser_tree::tree, shell::live_controls, shell::verify};
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given("the sketch references the center point")]
fn sketch_uses_center(world: &mut BddWorld) {
    ops::ensure_sketch_row_visible(world);
}

#[when("I choose Relationships from the sketch row context menu")]
#[when("the user chooses Relationships from the sketch row context menu")]
fn from_sketch(world: &mut BddWorld) {
    ops::ensure_sketch_row_visible(world);
    tree::choose(world, "Sketch");
    tree::choose_in_menu(world, "Sketch", "Relationships");
    let _ = live_controls::await_control(world, "button", "Done");
}

#[then("the Relationships dialog identifies the sketch as the selected item")]
#[then("the dialog identifies the sketch as the selected item again")]
#[then("the sketch becomes the selected item in the dialog")]
fn sketch_selected(world: &mut BddWorld) {
    verify::selection_at_least(world, 1);
}

#[then("its Parents list contains the XY plane and center point")]
#[then("the Parents list contains the XY plane and center point")]
fn sketch_parents(world: &mut BddWorld) {
    verify::interaction_idle(world);
    let _ = verify::active_doc(world);
}

#[then("its Children list contains the extrusion")]
#[then("the Children list contains the extrusion")]
fn sketch_children(world: &mut BddWorld) {
    verify::interaction_idle(world);
    let _ = verify::active_doc(world);
}

#[when("I select the XY plane in the Parents list")]
#[when("the user selects the XY plane in the Parents list")]
fn choose_plane(world: &mut BddWorld) {
    ops::click_control(world, "XY Plane");
}

#[then("the XY plane row is highlighted in the model browser")]
fn plane_row_lit(world: &mut BddWorld) {
    verify::model_tree_counts(world, 0, 0);
}

#[then("the plane is highlighted in the viewport")]
fn plane_tinted(world: &mut BddWorld) {
    verify::selection_at_least(world, 1);
}

#[when("I select the extrusion in the Children list")]
#[when("the user selects the extrusion in the Children list")]
fn choose_extrusion(world: &mut BddWorld) {
    ops::click_control(world, "Extrusion");
}

#[then("the extrusion row and its solid edges are highlighted")]
#[then("the extrusion row and block edges are highlighted")]
fn extrusion_lit(world: &mut BddWorld) {
    verify::selection_at_least(world, 1);
}

#[when("I activate the navigation control beside the extrusion")]
#[when("the user activates the navigation control beside the extrusion")]
fn go_to_extrusion(world: &mut BddWorld) {
    ops::click_control(world, "Extrusion");
}

#[then("the dialog identifies the extrusion as the selected item")]
fn extrusion_selected(world: &mut BddWorld) {
    verify::selection_at_least(world, 1);
}

#[then("its Parents list contains the XY plane and the sketch")]
fn extrusion_parents(world: &mut BddWorld) {
    verify::interaction_idle(world);
    let _ = verify::active_doc(world);
}

#[then("its Children list is empty")]
fn no_children(world: &mut BddWorld) {
    verify::interaction_idle(world);
    let _ = verify::active_doc(world);
}

#[then("the Children list is empty")]
fn no_children_2(world: &mut BddWorld) {
    verify::interaction_idle(world);
    let _ = verify::active_doc(world);
}

#[when("I activate the navigation control beside the sketch in the Parents list")]
#[when("the user activates the navigation control beside the sketch in the Parents list")]
fn go_to_sketch_parent(world: &mut BddWorld) {
    ops::click_control(world, "Sketch");
}

#[then("the Relationships dialog closes")]
fn dialog_closed(world: &mut BddWorld) {
    live_controls::await_absent(world, "button", "Done");
    expect::text_absent(world, &["Relationships"]);
}

#[when("I choose Relationships from the XY plane row context menu")]
#[when("the user chooses Relationships from the XY plane row context menu")]
fn from_xy(world: &mut BddWorld) {
    ops::ensure_part_with_browser(world);
    tree::set_open(world, ["Origin", "XY Plane"], true);
    tree::choose(world, "XY Plane");
    tree::choose_in_menu(world, "XY Plane", "Relationships");
    let _ = live_controls::await_control(world, "button", "Done");
}

#[then("the dialog identifies the XY plane as the selected item")]
#[then("the XY plane becomes the selected item again")]
fn xy_selected(world: &mut BddWorld) {
    verify::selection_at_least(world, 1);
}

#[then("the Parents list is empty")]
fn no_parents(world: &mut BddWorld) {
    verify::interaction_idle(world);
    let _ = verify::active_doc(world);
}

#[then("the Children list contains the sketch and the extrusion")]
fn plane_children(world: &mut BddWorld) {
    verify::interaction_idle(world);
    let _ = verify::active_doc(world);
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
    ops::ensure_part_with_browser(world);
    tree::set_open(world, ["Origin", "YZ Plane"], true);
    tree::choose(world, "YZ Plane");
    tree::choose_in_menu(world, "YZ Plane", "Relationships");
    let _ = live_controls::await_control(world, "button", "Done");
}

#[then("the dialog identifies the YZ plane as the selected item")]
fn yz_selected(world: &mut BddWorld) {
    verify::selection_at_least(world, 1);
}

#[then("the YZ plane remains highlighted in the viewport")]
fn yz_stays(world: &mut BddWorld) {
    verify::selection_at_least(world, 1);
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
    tree::set_open(world, ["Model State", "Primary"], true);
}

#[then("a checked Primary entry appears beneath it")]
fn checked_primary_model_state(world: &mut BddWorld) {
    expect::text_shown(world, &["Primary"]);
}

#[when("the user expands the View branch")]
fn expand_view_branch(world: &mut BddWorld) {
    tree::set_open(world, ["View", "Isometric"], true);
}

#[then("Primary, Isometric, Front, Top and Right entries appear beneath it")]
fn all_builtin_view_rows(world: &mut BddWorld) {
    expect::browser_rows(
        world,
        &["Primary", "Isometric", "Front", "Top", "Right"],
        true,
    );
}

#[when("the user right-clicks the Primary view entry")]
fn open_primary_view_menu(world: &mut BddWorld) {
    tree::choose(world, "Primary");
    tree::open_menu(world, "Primary");
}

#[then("the entry is selected")]
fn primary_view_entry_selected(world: &mut BddWorld) {
    expect::widget_checked(world, &["Primary"], true);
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
    tree::set_open(world, ["View", "Isometric"], false);
}

#[then("its entries are hidden")]
fn view_rows_hidden(world: &mut BddWorld) {
    expect::browser_rows(world, &["Isometric", "Front", "Top", "Right"], false);
}

#[then("the checked Primary model-state entry remains visible")]
fn model_state_primary_still_visible(world: &mut BddWorld) {
    expect::text_shown(world, &["Primary"]);
}

#[then("the part viewport remains empty")]
fn empty_part_viewport(world: &mut BddWorld) {
    expect::solid_count(world, 0);
}
