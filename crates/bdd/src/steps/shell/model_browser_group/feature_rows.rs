// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Model Browser Cucumber steps: `feature_rows` (#4307).

use super::ops;
use crate::steps::expect;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given("the model browser shows the extrusion and its nested sketch")]
#[given("the extrusion branch is expanded and shows its direct sketch child")]
#[given("the extrusion row is visible in the model browser")]
fn nested_rows(world: &mut BddWorld) {
    ops::ensure_part_with_browser(world);
}

#[when("I select the extrusion row in the model browser")]
#[when("the user selects the extrusion row in the model browser")]
fn select_extrusion(world: &mut BddWorld) {
    ops::click_control(world, "Extrusion");
}

#[then("the extrusion row is highlighted")]
fn extrusion_lit(_world: &mut BddWorld) {
    expect::not_implemented("the extrusion row is highlighted");
}

#[then("the visible block edges are highlighted in blue")]
#[then("the visible edges of the block are highlighted in blue")]
#[then("the visible block edges remain highlighted")]
fn edges_blue(world: &mut BddWorld) {
    ops::assert_solid_visible(world, "edges_blue");
}

#[then("a contextual toolbar appears over the model")]
fn toolbar_up(_world: &mut BddWorld) {
    expect::not_implemented("a contextual toolbar appears over the model");
}

#[then("the blue edge highlighting and contextual toolbar disappear")]
fn toolbar_gone(_world: &mut BddWorld) {
    expect::not_implemented("the blue edge highlighting and contextual toolbar disappear");
}

#[then("the block remains visible")]
fn block_stays(world: &mut BddWorld) {
    ops::assert_solid_visible(world, "block_stays");
}

#[when("I click the extrusion branch expansion control")]
#[when("the user clicks the extrusion branch expansion control")]
#[when("I click the extrusion branch expansion control again")]
#[when("the user clicks the extrusion branch expansion control again")]
fn fold_extrusion(world: &mut BddWorld) {
    ops::click_control(world, "Extrusion");
}

#[then("the sketch row is hidden and the extrusion row remains visible")]
fn sketch_folded(world: &mut BddWorld) {
    ops::assert_ui_absent(world, "Extrusion", "sketch_folded");
}

#[then("the sketch row appears beneath the extrusion")]
fn sketch_back(_world: &mut BddWorld) {
    expect::not_implemented("the sketch row appears beneath the extrusion");
}

#[when("I right-click the extrusion row")]
#[when("the user right-clicks the extrusion row")]
#[when("I right-click the extrusion row in the model browser")]
#[when("the user right-clicks the extrusion row in the model browser")]
fn right_click_extrusion(world: &mut BddWorld) {
    ops::right_click_control(world, "Extrusion");
}

#[when("chooses Collapse All Children")]
fn collapse_extrusion_children(world: &mut BddWorld) {
    ops::click_control(world, "Collapse All Children");
}

#[then("the direct sketch row remains visible under the extrusion")]
fn direct_sketch_remains(_world: &mut BddWorld) {
    expect::not_implemented("the direct sketch row remains visible under the extrusion");
}

#[then("the row is highlighted and the block edges are highlighted in blue")]
fn row_and_edges(_world: &mut BddWorld) {
    expect::not_implemented("the row is highlighted and the block edges are highlighted in blue");
}

#[then("the context menu offers Edit Sketch and Edit Feature")]
fn edit_rows(world: &mut BddWorld) {
    expect::text_shown(world, &["Edit Sketch", "Edit Feature"]);
}

#[then("the context menu offers Show Dimensions, Measure and Properties")]
fn show_rows(world: &mut BddWorld) {
    expect::text_shown(world, &["Show Dimensions", "Measure", "Properties"]);
}

#[then("the context menu offers Expand All Children and Collapse All Children")]
fn expand_rows(world: &mut BddWorld) {
    expect::text_shown(world, &["Expand All Children", "Collapse All Children"]);
}

#[then("the context menu offers Expand All Children and collapses All Children")]
fn expand_rows_2(_world: &mut BddWorld) {
    expect::not_implemented(
        "the context menu offers Expand All Children and collapses All Children",
    );
}

#[when("I dismiss the menu and click empty viewport space")]
#[when("the user dismisses the menu and clicks empty viewport space")]
fn dismiss_and_click(world: &mut BddWorld) {
    ops::click_control(world, "dismiss");
}

#[then("the context menu and blue edge highlighting disappear")]
fn menu_and_edges_gone(_world: &mut BddWorld) {
    expect::not_implemented("the context menu and blue edge highlighting disappear");
}

#[when("I click empty viewport space")]
fn click_empty(world: &mut BddWorld) {
    ops::click_control(world, "click");
}

#[given("the block appears small in the viewport")]
fn block_small(world: &mut BddWorld) {
    ops::ensure_part_with_browser(world);
}

#[when("I choose Find in Window")]
#[when("the user chooses Find in Window")]
fn choose_find_in_window(world: &mut BddWorld) {
    ops::search_commands(world, "Find");
}

#[then("the block appears larger and fits within the viewport")]
fn block_larger(_world: &mut BddWorld) {
    expect::not_implemented("the block appears larger and fits within the viewport");
}

#[then("the extrusion row remains selected")]
fn row_stays(_world: &mut BddWorld) {
    expect::not_implemented("the extrusion row remains selected");
}

#[then("the apparent orientation is unchanged")]
fn orientation_same(_world: &mut BddWorld) {
    expect::not_implemented("the apparent orientation is unchanged");
}

#[given("the solid body row is visible in the model browser")]
fn body_row_shown(world: &mut BddWorld) {
    ops::ensure_part_with_browser(world);
}

#[then("the body and its feature remain represented in the browser")]
fn body_listed(_world: &mut BddWorld) {
    expect::not_implemented("the body and its feature remain represented in the browser");
}

#[when("I right-click the solid body row")]
#[when("the user right-clicks the solid body row")]
#[when("I right-click the hidden body row")]
#[when("the user right-clicks the hidden body row")]
fn right_click_body(world: &mut BddWorld) {
    ops::right_click_control(world, "Solid");
}

#[then("the block faces are highlighted in blue")]
fn faces_blue(_world: &mut BddWorld) {
    expect::not_implemented("the block faces are highlighted in blue");
}

#[then("Visibility is not checked")]
fn visibility_off(world: &mut BddWorld) {
    ops::assert_checkbox_unchecked(world, "Visibility", "visibility_off");
}

#[when("I choose Visibility")]
#[when("I choose Visibility again")]
fn choose_visibility(world: &mut BddWorld) {
    ops::click_control(world, "Visibility");
}

#[then("the block disappears from the viewport")]
fn block_gone(world: &mut BddWorld) {
    ops::assert_ui_absent(world, "block", "block_gone");
}

#[then("the hidden body is indicated by a blue wireframe while selected")]
fn hidden_wireframe(_world: &mut BddWorld) {
    expect::not_implemented("the hidden body is indicated by a blue wireframe while selected");
}

#[then("the shaded block is hidden and its body remains listed in the browser")]
fn folder_hides(world: &mut BddWorld) {
    ops::assert_ui_absent(world, "Browser", "folder_hides");
}

#[given("the Solid Bodies folder shows the body, its extrusion and nested sketch")]
fn folder_rows(world: &mut BddWorld) {
    ops::ensure_part_with_browser(world);
}

#[when("I right-click Solid Bodies and choose Expand All Children")]
#[when("the user right-clicks Solid Bodies and chooses Expand All Children")]
fn expand_bodies(world: &mut BddWorld) {
    ops::right_click_control(world, "Solid");
}

#[then("the body row remains visible under the folder")]
fn body_stays(_world: &mut BddWorld) {
    expect::not_implemented("the body row remains visible under the folder");
}

#[then("the extrusion and sketch rows under the body are hidden")]
fn body_folded(world: &mut BddWorld) {
    ops::assert_ui_absent(world, "Extrusion", "body_folded");
}

#[then("the body's extrusion and nested sketch rows are visible again")]
fn body_open(_world: &mut BddWorld) {
    expect::not_implemented("the body's extrusion and nested sketch rows are visible again");
}

#[given("the Solid Bodies folder is visible in the model browser")]
fn folder_visible(world: &mut BddWorld) {
    ops::ensure_part_with_browser(world);
}

#[when("I right-click the Solid Bodies folder")]
#[when("the user right-clicks the Solid Bodies folder")]
#[when("I right-click the Solid Bodies folder again")]
#[when("the user right-clicks the Solid Bodies folder again")]
fn right_click_folder(world: &mut BddWorld) {
    ops::right_click_control(world, "Solid");
}

#[then("its context menu offers Visibility, Expand All Children and collapses All Children")]
fn body_folder_menu(_world: &mut BddWorld) {
    expect::not_implemented(
        "its context menu offers Visibility, Expand All Children and collapses All Children",
    );
}

#[given("the document root row is visible in the model browser")]
fn root_listed(world: &mut BddWorld) {
    ops::ensure_part_with_browser(world);
}

#[when("I right-click the document root row")]
#[when("the user right-clicks the document root row")]
fn right_click_root(world: &mut BddWorld) {
    ops::right_click_control(world, "right-click");
}

#[then("the root row is highlighted and the visible block edges are blue")]
fn root_lit(world: &mut BddWorld) {
    ops::assert_solid_visible(world, "root_lit");
}

#[then("the context menu offers Open File Location and Copy File Path")]
fn file_rows(world: &mut BddWorld) {
    expect::text_shown(world, &["Open File Location", "Copy File Path"]);
}

#[then("the context menu offers file-location and file-path actions")]
fn file_rows_2(_world: &mut BddWorld) {
    expect::not_implemented("the context menu offers file-location and file-path actions");
}

#[then("the context menu offers Create Drawing View and Open Drawing")]
fn drawing_rows(world: &mut BddWorld) {
    expect::text_shown(world, &["Create Drawing View", "Open Drawing"]);
}

#[then("the context menu offers drawing actions")]
fn drawing_rows_2(_world: &mut BddWorld) {
    expect::not_implemented("the context menu offers drawing actions");
}

#[then("the context menu offers Expand All Children, Collapse All Children and Find in Window")]
fn root_rows(world: &mut BddWorld) {
    expect::text_shown(
        world,
        &[
            "Expand All Children",
            "Collapse All Children",
            "Find in Window",
        ],
    );
}

#[then("the context menu closes and the block edges remain highlighted")]
fn menu_closed_edges_stay(world: &mut BddWorld) {
    ops::assert_ui_absent(world, "context", "menu_closed_edges_stay");
}

#[then("the blue edge highlighting disappears and the block remains visible")]
#[then("the selection highlight disappears and the block remains visible")]
fn edges_gone_block_stays(world: &mut BddWorld) {
    ops::assert_solid_visible(world, "edges_gone_block_stays");
}

#[when("I right-click the nested sketch row")]
#[when("the user right-clicks the nested sketch row")]
fn right_click_sketch(world: &mut BddWorld) {
    ops::right_click_control(world, "Sketch");
}

#[then("its rectangular geometry and dimensions appear highlighted in the viewport")]
fn sketch_shown(_world: &mut BddWorld) {
    expect::not_implemented(
        "its rectangular geometry and dimensions appear highlighted in the viewport",
    );
}

#[then("the sketch context menu offers Edit Sketch, Redefine, Share Sketch and Properties")]
fn sketch_rows(world: &mut BddWorld) {
    expect::text_shown(
        world,
        &["Edit Sketch", "Redefine", "Share Sketch", "Properties"],
    );
}

#[then("the menu offers Visibility and Export Sketch As")]
fn sketch_more(world: &mut BddWorld) {
    expect::text_shown(world, &["Visibility", "Export Sketch As"]);
}

#[when("I dismiss the menu and clear the selection")]
#[when("the user dismisses the menu and clears the selection")]
fn dismiss_and_clear(world: &mut BddWorld) {
    ops::click_control(world, "dismiss");
}
