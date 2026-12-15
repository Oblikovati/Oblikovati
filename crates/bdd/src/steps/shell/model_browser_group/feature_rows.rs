// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Model Browser Cucumber steps: `feature_rows` (#4307).

use crate::{
    steps::shell::helpers::{step_check, step_op},
    world::BddWorld,
};
use cucumber::{given, then, when};
#[given("the model browser shows the extrusion and its nested sketch")]
#[given("the extrusion branch is expanded and shows its direct sketch child")]
#[given("the extrusion row is visible in the model browser")]
fn nested_rows(world: &mut BddWorld) {
    step_op(world, "mb.feature_rows", "nested_rows");
}

#[when("I select the extrusion row in the model browser")]
#[when("the user selects the extrusion row in the model browser")]
fn select_extrusion(world: &mut BddWorld) {
    step_op(world, "mb.feature_rows", "select_extrusion");
}

#[then("the extrusion row is highlighted")]
fn extrusion_lit(world: &mut BddWorld) {
    step_check(world, "mb.feature_rows", "extrusion_lit");
}

#[then("the visible block edges are highlighted in blue")]
#[then("the visible edges of the block are highlighted in blue")]
#[then("the visible block edges remain highlighted")]
fn edges_blue(world: &mut BddWorld) {
    step_check(world, "mb.feature_rows", "edges_blue");
}

#[then("a contextual toolbar appears over the model")]
fn toolbar_up(world: &mut BddWorld) {
    step_check(world, "mb.feature_rows", "toolbar_up");
}

#[then("the blue edge highlighting and contextual toolbar disappear")]
fn toolbar_gone(world: &mut BddWorld) {
    step_check(world, "mb.feature_rows", "toolbar_gone");
}

#[then("the block remains visible")]
fn block_stays(world: &mut BddWorld) {
    step_check(world, "mb.feature_rows", "block_stays");
}

#[when("I click the extrusion branch expansion control")]
#[when("the user clicks the extrusion branch expansion control")]
#[when("I click the extrusion branch expansion control again")]
#[when("the user clicks the extrusion branch expansion control again")]
fn fold_extrusion(world: &mut BddWorld) {
    step_op(world, "mb.feature_rows", "fold_extrusion");
}

#[then("the sketch row is hidden and the extrusion row remains visible")]
fn sketch_folded(world: &mut BddWorld) {
    step_check(world, "mb.feature_rows", "sketch_folded");
}

#[then("the sketch row appears beneath the extrusion")]
fn sketch_back(world: &mut BddWorld) {
    step_check(world, "mb.feature_rows", "sketch_back");
}

#[when("I right-click the extrusion row")]
#[when("the user right-clicks the extrusion row")]
#[when("I right-click the extrusion row in the model browser")]
#[when("the user right-clicks the extrusion row in the model browser")]
fn right_click_extrusion(world: &mut BddWorld) {
    step_op(world, "mb.feature_rows", "right_click_extrusion");
}

#[when("chooses Collapse All Children")]
fn collapse_extrusion_children(world: &mut BddWorld) {
    step_op(world, "mb.feature_rows", "collapse_extrusion_children");
}

#[then("the direct sketch row remains visible under the extrusion")]
fn direct_sketch_remains(world: &mut BddWorld) {
    step_check(world, "mb.feature_rows", "direct_sketch_remains");
}

#[then("the row is highlighted and the block edges are highlighted in blue")]
fn row_and_edges(world: &mut BddWorld) {
    step_check(world, "mb.feature_rows", "row_and_edges");
}

#[then("the context menu offers Edit Sketch and Edit Feature")]
fn edit_rows(world: &mut BddWorld) {
    step_check(world, "mb.feature_rows", "edit_rows");
}

#[then("the context menu offers Show Dimensions, Measure and Properties")]
fn show_rows(world: &mut BddWorld) {
    step_check(world, "mb.feature_rows", "show_rows");
}

#[then("the context menu offers Expand All Children and Collapse All Children")]
#[then("the context menu offers Expand All Children and collapses All Children")]
fn expand_rows(world: &mut BddWorld) {
    step_check(world, "mb.feature_rows", "expand_rows");
}

#[when("I dismiss the menu and click empty viewport space")]
#[when("the user dismisses the menu and clicks empty viewport space")]
fn dismiss_and_click(world: &mut BddWorld) {
    step_op(world, "mb.feature_rows", "dismiss_and_click");
}

#[then("the context menu and blue edge highlighting disappear")]
fn menu_and_edges_gone(world: &mut BddWorld) {
    step_check(world, "mb.feature_rows", "menu_and_edges_gone");
}

#[when("I click empty viewport space")]
fn click_empty(world: &mut BddWorld) {
    step_op(world, "mb.feature_rows", "click_empty");
}

#[given("the block appears small in the viewport")]
fn block_small(world: &mut BddWorld) {
    step_op(world, "mb.feature_rows", "block_small");
}

#[when("I choose Find in Window")]
#[when("the user chooses Find in Window")]
fn choose_find_in_window(world: &mut BddWorld) {
    step_op(world, "mb.feature_rows", "choose_find_in_window");
}

#[then("the block appears larger and fits within the viewport")]
fn block_larger(world: &mut BddWorld) {
    step_check(world, "mb.feature_rows", "block_larger");
}

#[then("the extrusion row remains selected")]
fn row_stays(world: &mut BddWorld) {
    step_check(world, "mb.feature_rows", "row_stays");
}

#[then("the apparent orientation is unchanged")]
fn orientation_same(world: &mut BddWorld) {
    step_check(world, "mb.feature_rows", "orientation_same");
}

#[given("the solid body row is visible in the model browser")]
fn body_row_shown(world: &mut BddWorld) {
    step_op(world, "mb.feature_rows", "body_row_shown");
}

#[then("the body and its feature remain represented in the browser")]
fn body_listed(world: &mut BddWorld) {
    step_check(world, "mb.feature_rows", "body_listed");
}

#[when("I right-click the solid body row")]
#[when("the user right-clicks the solid body row")]
#[when("I right-click the hidden body row")]
#[when("the user right-clicks the hidden body row")]
fn right_click_body(world: &mut BddWorld) {
    step_op(world, "mb.feature_rows", "right_click_body");
}

#[then("the block faces are highlighted in blue")]
fn faces_blue(world: &mut BddWorld) {
    step_check(world, "mb.feature_rows", "faces_blue");
}

#[then("Visibility is checked in the context menu")]
#[then("Visibility is checked")]
fn visibility_on(world: &mut BddWorld) {
    step_check(world, "mb.feature_rows", "visibility_on");
}

#[then("Visibility is not checked")]
#[then("Visibility is unchecked")]
fn visibility_off(world: &mut BddWorld) {
    step_check(world, "mb.feature_rows", "visibility_off");
}

#[when("I choose Visibility")]
#[when("the user chooses Visibility")]
#[when("I choose Visibility again")]
#[when("the user chooses Visibility again")]
fn choose_visibility(world: &mut BddWorld) {
    step_op(world, "mb.feature_rows", "choose_visibility");
}

#[then("the block disappears from the viewport")]
fn block_gone(world: &mut BddWorld) {
    step_check(world, "mb.feature_rows", "block_gone");
}

#[then("the hidden body is indicated by a blue wireframe while selected")]
fn hidden_wireframe(world: &mut BddWorld) {
    step_check(world, "mb.feature_rows", "hidden_wireframe");
}

#[then("the shaded block is hidden and its body remains listed in the browser")]
fn folder_hides(world: &mut BddWorld) {
    step_check(world, "mb.feature_rows", "folder_hides");
}

#[given("the Solid Bodies folder shows the body, its extrusion and nested sketch")]
fn folder_rows(world: &mut BddWorld) {
    step_op(world, "mb.feature_rows", "folder_rows");
}

#[when("I right-click Solid Bodies and choose Expand All Children")]
#[when("the user right-clicks Solid Bodies and chooses Expand All Children")]
fn expand_bodies(world: &mut BddWorld) {
    step_op(world, "mb.feature_rows", "expand_bodies");
}

#[then("the body row remains visible under the folder")]
fn body_stays(world: &mut BddWorld) {
    step_check(world, "mb.feature_rows", "body_stays");
}

#[then("the extrusion and sketch rows under the body are hidden")]
fn body_folded(world: &mut BddWorld) {
    step_check(world, "mb.feature_rows", "body_folded");
}

#[then("the body's extrusion and nested sketch rows are visible again")]
fn body_open(world: &mut BddWorld) {
    step_check(world, "mb.feature_rows", "body_open");
}

#[given("the Solid Bodies folder is visible in the model browser")]
fn folder_visible(world: &mut BddWorld) {
    step_op(world, "mb.feature_rows", "folder_visible");
}

#[when("I right-click the Solid Bodies folder")]
#[when("the user right-clicks the Solid Bodies folder")]
#[when("I right-click the Solid Bodies folder again")]
#[when("the user right-clicks the Solid Bodies folder again")]
fn right_click_folder(world: &mut BddWorld) {
    step_op(world, "mb.feature_rows", "right_click_folder");
}

#[then("its context menu offers Visibility, Expand All Children and collapses All Children")]
fn body_folder_menu(world: &mut BddWorld) {
    step_check(world, "mb.feature_rows", "body_folder_menu");
}

#[given("the document root row is visible in the model browser")]
fn root_listed(world: &mut BddWorld) {
    step_op(world, "mb.feature_rows", "root_listed");
}

#[when("I right-click the document root row")]
#[when("the user right-clicks the document root row")]
fn right_click_root(world: &mut BddWorld) {
    step_op(world, "mb.feature_rows", "right_click_root");
}

#[then("the root row is highlighted and the visible block edges are blue")]
fn root_lit(world: &mut BddWorld) {
    step_check(world, "mb.feature_rows", "root_lit");
}

#[then("the context menu offers Open File Location and Copy File Path")]
#[then("the context menu offers file-location and file-path actions")]
fn file_rows(world: &mut BddWorld) {
    step_check(world, "mb.feature_rows", "file_rows");
}

#[then("the context menu offers Create Drawing View and Open Drawing")]
#[then("the context menu offers drawing actions")]
fn drawing_rows(world: &mut BddWorld) {
    step_check(world, "mb.feature_rows", "drawing_rows");
}

#[then("the context menu offers Expand All Children, Collapse All Children and Find in Window")]
fn root_rows(world: &mut BddWorld) {
    step_check(world, "mb.feature_rows", "root_rows");
}

#[then("the context menu closes and the block edges remain highlighted")]
fn menu_closed_edges_stay(world: &mut BddWorld) {
    step_check(world, "mb.feature_rows", "menu_closed_edges_stay");
}

#[then("the blue edge highlighting disappears and the block remains visible")]
#[then("the selection highlight disappears and the block remains visible")]
fn edges_gone_block_stays(world: &mut BddWorld) {
    step_check(world, "mb.feature_rows", "edges_gone_block_stays");
}

#[when("I right-click the nested sketch row")]
#[when("the user right-clicks the nested sketch row")]
fn right_click_sketch(world: &mut BddWorld) {
    step_op(world, "mb.feature_rows", "right_click_sketch");
}

#[then("its rectangular geometry and dimensions appear highlighted in the viewport")]
fn sketch_shown(world: &mut BddWorld) {
    step_check(world, "mb.feature_rows", "sketch_shown");
}

#[then("the sketch context menu offers Edit Sketch, Redefine, Share Sketch and Properties")]
fn sketch_rows(world: &mut BddWorld) {
    step_check(world, "mb.feature_rows", "sketch_rows");
}

#[then("the menu offers Visibility and Export Sketch As")]
fn sketch_more(world: &mut BddWorld) {
    step_check(world, "mb.feature_rows", "sketch_more");
}

#[when("I dismiss the menu and clear the selection")]
#[when("the user dismisses the menu and clears the selection")]
fn dismiss_and_clear(world: &mut BddWorld) {
    step_op(world, "mb.feature_rows", "dismiss_and_clear");
}
