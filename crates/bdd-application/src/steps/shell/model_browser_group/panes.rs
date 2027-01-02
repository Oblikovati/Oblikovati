// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Model Browser Cucumber steps: `panes` (#4307).

use super::ops;
use crate::steps::{expect, shell::live_controls, shell::verify};
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given("the Model browser tab is active")]
fn model_active(world: &mut BddWorld) {
    ops::ensure_part_with_browser(world);
    verify::record_camera_before(world);
}

#[when("I open the add-pane menu in the browser header")]
#[when("the user opens the add-pane menu in the browser header")]
fn open_add_menu(world: &mut BddWorld) {
    live_controls::click(world, "button", "Open dockable windows");
}

#[when("I choose Favorites")]
#[when("the user chooses Favorites")]
fn choose_favorites(world: &mut BddWorld) {
    live_controls::click_menu_row(world, "Favorites");
}

#[then("a Favorites tab appears beside the Model tab and becomes active")]
fn favorites_active(world: &mut BddWorld) {
    live_controls::eventually("tabs of the browser", || {
        let [model, own] =
            ["Model", "Favorites"].map(|it| live_controls::control(world, "tab", it));
        let (model, own) = (model?, own?);
        let row = |it: &crate::a11y::A11yNode| it.bounds.map(|it| it[1]);
        let is_right = own.checked && !model.checked && row(&own) == row(&model);
        let message = || format!("expected Favorites in front, got {own:?} and {model:?}");
        is_right.then_some(()).ok_or_else(message)
    });
}

#[then("the Favorites pane shows its content controls")]
fn favorites_controls(world: &mut BddWorld) {
    expect::text_shown(world, &["Tree View", "No favorites yet"]);
    let _ = live_controls::await_control(world, "text", "Search");
}

#[when("I select the Model tab")]
#[when("the user selects the Model tab")]
fn select_model(world: &mut BddWorld) {
    live_controls::click(world, "tab", "Model");
}

#[then("the model hierarchy is visible again")]
fn tree_again(world: &mut BddWorld) {
    tree_is_shown(world);
}

fn tree_is_shown(world: &BddWorld) {
    let _ = live_controls::await_control(world, "tree item", "Features");
}

#[when("I select Favorites and close its tab")]
#[when("the user selects Favorites and closes its tab")]
fn select_and_close(world: &mut BddWorld) {
    live_controls::click(world, "tab", "Favorites");
    let tab = live_controls::await_control(world, "tab", "Favorites").bounds;
    let [x, y, width, height] = tab.expect("a tab on the screen");
    // The close mark is at the right end of the tab in front.
    let mark = [x + width - 10, y + height / 2];
    world.click_at(mark).expect("click the close mark");
}

#[then("the Favorites tab disappears and the Model hierarchy is visible")]
fn favorites_gone(world: &mut BddWorld) {
    live_controls::await_absent(world, "tab", "Favorites");
    tree_is_shown(world);
}

#[given("the Favorites pane is open with Tree View selected")]
fn favorites_tree(world: &mut BddWorld) {
    ops::ensure_part_with_browser(world);
    if live_controls::control(world, "tab", "Favorites").is_err() {
        open_add_menu(world);
        choose_favorites(world);
    } else {
        live_controls::click(world, "tab", "Favorites");
    }
    favorites_active(world);
    if live_controls::control(world, "button", "Thumbnail View").is_ok() {
        live_controls::click(world, "button", "Thumbnail View");
        live_controls::click_menu_row(world, "Tree View");
    }
}

#[when("I open the Favorites view-mode menu")]
#[when("the user opens the Favorites view-mode menu")]
#[when("I reopen the view-mode menu")]
#[when("the user reopens the view-mode menu")]
fn open_view_menu(world: &mut BddWorld) {
    if live_controls::control(world, "button", "Tree View").is_ok() {
        live_controls::click(world, "button", "Tree View");
    } else {
        live_controls::click(world, "button", "Thumbnail View");
    }
}

#[then("Tree View is checked and Thumbnail View is available")]
fn tree_checked(world: &mut BddWorld) {
    expect::widget_checked(world, &["Tree View"], true);
    expect::widget_enabled(world, &["Thumbnail View"], true);
}

#[when("I choose Thumbnail View")]
#[when("the user chooses Thumbnail View")]
fn choose_thumbnails(world: &mut BddWorld) {
    live_controls::click_menu_row(world, "Thumbnail View");
}

#[then("the view-mode control displays Thumbnail View")]
fn shows_thumbnails(world: &mut BddWorld) {
    expect::text_shown(world, &["Thumbnail View"]);
}

#[then("the pane shows its content-location control")]
fn location_control(world: &mut BddWorld) {
    expect::text_shown(world, &["Content Location"]);
    expect::widget_enabled(world, &["Content Location"], true);
}

#[then("Thumbnail View is checked")]
fn thumbnails_checked(world: &mut BddWorld) {
    expect::widget_checked(world, &["Thumbnail View"], true);
}

#[when("I choose Tree View")]
#[when("the user chooses Tree View")]
fn choose_tree(world: &mut BddWorld) {
    live_controls::click_menu_row(world, "Tree View");
}

#[then("the view-mode control displays Tree View")]
fn shows_tree(world: &mut BddWorld) {
    expect::text_shown(world, &["Tree View"]);
}

#[when("I close the Favorites tab")]
#[when("the user closes the Favorites tab")]
fn close_tab(world: &mut BddWorld) {
    select_and_close(world);
}

#[then("the Model browser is displayed again")]
fn model_again(world: &mut BddWorld) {
    verify::model_tree_counts(world, 0, 0);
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
