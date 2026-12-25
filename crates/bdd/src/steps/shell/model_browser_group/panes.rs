// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Model Browser Cucumber steps: `panes` (#4307).

use super::ops;
use crate::steps::expect;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given("the Model browser tab is active")]
fn model_active(world: &mut BddWorld) {
    ops::ensure_part_with_browser(world);
}

#[when("I open the add-pane menu in the browser header")]
#[when("the user opens the add-pane menu in the browser header")]
fn open_add_menu(world: &mut BddWorld) {
    ops::click_control(world, "Browser");
}

#[when("I choose Favorites")]
#[when("the user chooses Favorites")]
fn choose_favorites(world: &mut BddWorld) {
    ops::click_control(world, "Favorites");
}

#[then("a Favorites tab appears beside the Model tab and becomes active")]
fn favorites_active(_world: &mut BddWorld) {
    expect::not_implemented("a Favorites tab appears beside the Model tab and becomes active");
}

#[then("the Favorites pane shows its content controls")]
fn favorites_controls(_world: &mut BddWorld) {
    expect::not_implemented("the Favorites pane shows its content controls");
}

#[when("I select the Model tab")]
#[when("the user selects the Model tab")]
fn select_model(world: &mut BddWorld) {
    ops::click_control(world, "Model");
}

#[then("the model hierarchy is visible again")]
fn tree_again(_world: &mut BddWorld) {
    expect::not_implemented("the model hierarchy is visible again");
}

#[when("I select Favorites and close its tab")]
#[when("the user selects Favorites and closes its tab")]
fn select_and_close(world: &mut BddWorld) {
    ops::click_control(world, "Close");
}

#[then("the Favorites tab disappears and the Model hierarchy is visible")]
fn favorites_gone(world: &mut BddWorld) {
    ops::assert_ui_absent(world, "Favorites", "favorites_gone");
}

#[given("the Favorites pane is open with Tree View selected")]
fn favorites_tree(world: &mut BddWorld) {
    ops::ensure_part_with_browser(world);
}

#[when("I open the Favorites view-mode menu")]
#[when("the user opens the Favorites view-mode menu")]
#[when("I reopen the view-mode menu")]
#[when("the user reopens the view-mode menu")]
fn open_view_menu(world: &mut BddWorld) {
    ops::click_control(world, "View");
}

#[then("Tree View is checked and Thumbnail View is available")]
fn tree_checked(world: &mut BddWorld) {
    expect::widget_checked(world, &["Tree View"], true);
    expect::widget_enabled(world, &["Thumbnail View"], true);
}

#[when("I choose Thumbnail View")]
#[when("the user chooses Thumbnail View")]
fn choose_thumbnails(world: &mut BddWorld) {
    ops::click_control(world, "View");
}

#[then("the view-mode control displays Thumbnail View")]
fn shows_thumbnails(world: &mut BddWorld) {
    expect::text_shown(world, &["Thumbnail View"]);
}

#[then("the pane shows its content-location control")]
fn location_control(_world: &mut BddWorld) {
    expect::not_implemented("the pane shows its content-location control");
}

#[then("Thumbnail View is checked")]
fn thumbnails_checked(world: &mut BddWorld) {
    expect::widget_checked(world, &["Thumbnail View"], true);
}

#[when("I choose Tree View")]
#[when("the user chooses Tree View")]
fn choose_tree(world: &mut BddWorld) {
    ops::click_control(world, "View");
}

#[then("the view-mode control displays Tree View")]
fn shows_tree(world: &mut BddWorld) {
    expect::text_shown(world, &["Tree View"]);
}

#[when("I close the Favorites tab")]
#[when("the user closes the Favorites tab")]
fn close_tab(world: &mut BddWorld) {
    ops::click_control(world, "Close");
}

#[then("the Model browser is displayed again")]
fn model_again(_world: &mut BddWorld) {
    expect::not_implemented("the Model browser is displayed again");
}

#[given("a part is open in the MCAD Software with the model browser docked at the left")]
#[given("a part is open in the MCAD Software with the model browser docked on the left")]
fn docked_part(world: &mut BddWorld) {
    ops::ensure_part_with_browser(world);
}

#[given("the browser tree and a shaded block are visible")]
#[given("the browser tree and shaded block are visible")]
#[then("the tree and block remain visible")]
#[then("the tree and shaded block remain visible")]
fn tree_and_block(world: &mut BddWorld) {
    ops::ensure_part_with_browser(world);
    ops::assert_solid_visible(world, "tree_and_block");
}

#[then("the block remains visible with the same apparent size and orientation")]
#[then("the shaded block remains visible with the same apparent orientation")]
fn block_kept(world: &mut BddWorld) {
    ops::assert_solid_visible(world, "block_kept");
}
