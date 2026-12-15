// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Model Browser Cucumber steps: `panes` (#4307).

use crate::{
    steps::shell::helpers::{step_check, step_op},
    world::BddWorld,
};
use cucumber::{given, then, when};
#[given("the Model browser tab is active")]
fn model_active(world: &mut BddWorld) {
    step_op(world, "mb.panes", "model_active");
}

#[when("I open the add-pane menu in the browser header")]
#[when("the user opens the add-pane menu in the browser header")]
fn open_add_menu(world: &mut BddWorld) {
    step_op(world, "mb.panes", "open_add_menu");
}

#[when("I choose Favorites")]
#[when("the user chooses Favorites")]
fn choose_favorites(world: &mut BddWorld) {
    step_op(world, "mb.panes", "choose_favorites");
}

#[then("a Favorites tab appears beside the Model tab and becomes active")]
fn favorites_active(world: &mut BddWorld) {
    step_check(world, "mb.panes", "favorites_active");
}

#[then("the Favorites pane shows its content controls")]
fn favorites_controls(world: &mut BddWorld) {
    step_check(world, "mb.panes", "favorites_controls");
}

#[when("I select the Model tab")]
#[when("the user selects the Model tab")]
fn select_model(world: &mut BddWorld) {
    step_op(world, "mb.panes", "select_model");
}

#[then("the model hierarchy is visible again")]
fn tree_again(world: &mut BddWorld) {
    step_check(world, "mb.panes", "tree_again");
}

#[when("I select Favorites and close its tab")]
#[when("the user selects Favorites and closes its tab")]
fn select_and_close(world: &mut BddWorld) {
    step_op(world, "mb.panes", "select_and_close");
}

#[then("the Favorites tab disappears and the Model hierarchy is visible")]
fn favorites_gone(world: &mut BddWorld) {
    step_check(world, "mb.panes", "favorites_gone");
}

#[given("the Favorites pane is open with Tree View selected")]
fn favorites_tree(world: &mut BddWorld) {
    step_op(world, "mb.panes", "favorites_tree");
}

#[when("I open the Favorites view-mode menu")]
#[when("the user opens the Favorites view-mode menu")]
#[when("I reopen the view-mode menu")]
#[when("the user reopens the view-mode menu")]
fn open_view_menu(world: &mut BddWorld) {
    step_op(world, "mb.panes", "open_view_menu");
}

#[then("Tree View is checked and Thumbnail View is available")]
fn tree_checked(world: &mut BddWorld) {
    step_check(world, "mb.panes", "tree_checked");
}

#[when("I choose Thumbnail View")]
#[when("the user chooses Thumbnail View")]
fn choose_thumbnails(world: &mut BddWorld) {
    step_op(world, "mb.panes", "choose_thumbnails");
}

#[then("the view-mode control displays Thumbnail View")]
fn shows_thumbnails(world: &mut BddWorld) {
    step_check(world, "mb.panes", "shows_thumbnails");
}

#[then("the pane shows its content-location control")]
fn location_control(world: &mut BddWorld) {
    step_check(world, "mb.panes", "location_control");
}

#[then("Thumbnail View is checked")]
fn thumbnails_checked(world: &mut BddWorld) {
    step_check(world, "mb.panes", "thumbnails_checked");
}

#[when("I choose Tree View")]
#[when("the user chooses Tree View")]
fn choose_tree(world: &mut BddWorld) {
    step_op(world, "mb.panes", "choose_tree");
}

#[then("the view-mode control displays Tree View")]
fn shows_tree(world: &mut BddWorld) {
    step_check(world, "mb.panes", "shows_tree");
}

#[when("I close the Favorites tab")]
#[when("the user closes the Favorites tab")]
fn close_tab(world: &mut BddWorld) {
    step_op(world, "mb.panes", "close_tab");
}

#[then("the Model browser is displayed again")]
fn model_again(world: &mut BddWorld) {
    step_check(world, "mb.panes", "model_again");
}

#[given("a part is open in the MCAD Software with the model browser docked at the left")]
#[given("a part is open in the MCAD Software with the model browser docked on the left")]
fn docked_part(world: &mut BddWorld) {
    step_op(world, "mb.panes", "docked_part");
}

#[given("the browser tree and a shaded block are visible")]
#[given("the browser tree and shaded block are visible")]
#[then("the tree and block remain visible")]
#[then("the tree and shaded block remain visible")]
fn tree_and_block(world: &mut BddWorld) {
    step_op(world, "mb.panes", "tree_and_block");
}

#[when("I drag the divider between the browser and viewport to the right")]
#[when("the user drags the divider between the browser and viewport to the right")]
fn divider_right(world: &mut BddWorld) {
    step_op(world, "mb.panes", "divider_right");
}

#[then("the browser becomes wider and the viewport becomes narrower")]
fn browser_wider(world: &mut BddWorld) {
    step_check(world, "mb.panes", "browser_wider");
}

#[then("the tree hierarchy remains visible")]
#[then("its tree remains visible")]
#[then("the browser tree remains available in the floating panel")]
fn tree_stays(world: &mut BddWorld) {
    step_check(world, "mb.panes", "tree_stays");
}

#[then("the block remains visible with the same apparent size and orientation")]
#[then("the shaded block remains visible with the same apparent orientation")]
fn block_kept(world: &mut BddWorld) {
    step_check(world, "mb.panes", "block_kept");
}

#[when("I drag the divider back to the left")]
#[when("the user drags the divider back to the left")]
fn divider_left(world: &mut BddWorld) {
    step_op(world, "mb.panes", "divider_left");
}

#[then("the browser becomes narrower and the viewport becomes wider")]
fn browser_narrower(world: &mut BddWorld) {
    step_check(world, "mb.panes", "browser_narrower");
}

#[when("I drag the Model tab into the viewport and release it")]
#[when("the user drags the Model tab into the viewport and release it")]
fn tab_into_view(world: &mut BddWorld) {
    step_op(world, "mb.panes", "tab_into_view");
}

#[then("the browser becomes a floating panel over the viewport")]
fn browser_floats(world: &mut BddWorld) {
    step_check(world, "mb.panes", "browser_floats");
}

#[then("the viewport occupies the space formerly used by the docked panel")]
fn view_spreads(world: &mut BddWorld) {
    step_check(world, "mb.panes", "view_spreads");
}

#[when("I drag the floating Model tab to the left edge and release it")]
#[when("the user drags the floating Model tab to the left edge and release it")]
#[when("I drag the Model tab to the left edge and release it")]
#[when("the user drags the Model tab to the left edge and release it")]
fn tab_to_left(world: &mut BddWorld) {
    step_op(world, "mb.panes", "tab_to_left");
}

#[then("the browser docks on the left again")]
fn docks_left(world: &mut BddWorld) {
    step_check(world, "mb.panes", "docks_left");
}

#[when("I drag the Model tab to the right edge and release it")]
#[when("the user drags the Model tab to the right edge and release it")]
fn tab_to_right(world: &mut BddWorld) {
    step_op(world, "mb.panes", "tab_to_right");
}

#[then("the browser docks on the right of the viewport")]
fn docks_right(world: &mut BddWorld) {
    step_check(world, "mb.panes", "docks_right");
}
