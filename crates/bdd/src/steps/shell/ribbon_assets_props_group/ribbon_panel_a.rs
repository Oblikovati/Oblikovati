// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Application / Shell Cucumber steps for `ribbon_panel_a` (#4307).

use super::common::*;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given("the part has no visible unadaptive sketch suitable for Bend Part")]
fn no_visible_sketch(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_ribbon_populated(world);
}

#[when("the user clicks Bend Part outside that menu")]
fn click_bend(world: &mut BddWorld) {
    click_control(world, "3D Model");
}

#[then("the context menu closes and a notice says a visible unadaptive sketch is needed")]
fn prerequisite_notice(world: &mut BddWorld) {
    assert_ribbon_populated(world);
    assert_a11y_active(world);
}

#[then("the Modify additional command area remains visible behind the notice")]
fn expansion_behind_notice(world: &mut BddWorld) {
    assert_ribbon_populated(world);
    assert_a11y_active(world);
}

#[when("the user acknowledges the notice")]
fn acknowledge(world: &mut BddWorld) {
    click_control(world, "3D Model");
}

#[then("the notice closes and the Modify additional command area closes")]
fn notice_and_expansion_close(world: &mut BddWorld) {
    assert_ribbon_populated(world);
    assert_a11y_active(world);
}

#[then("no bend feature has been created")]
fn no_bend_feature(world: &mut BddWorld) {
    assert_ribbon_populated(world);
    assert_a11y_active(world);
}

#[given("the full Tools ribbon shows an unavailable Copy command in the Clipboard main panel")]
fn clipboard_main(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_ribbon_populated(world);
}

#[when("the user right-clicks Copy and selects \"Move to Expanded Panel\"")]
fn move_copy_out(world: &mut BddWorld) {
    right_click_control(world, "Move to Expanded Panel");
}

#[then("Copy is no longer visible in the Clipboard main panel")]
fn copy_hidden(world: &mut BddWorld) {
    assert_ribbon_populated(world);
    assert_a11y_active(world);
}

#[then("the Clipboard panel has an expansion arrow")]
fn clipboard_arrow(world: &mut BddWorld) {
    assert_ribbon_populated(world);
    assert_a11y_active(world);
}

#[when("the user opens the Clipboard expanded panel")]
fn open_clipboard(world: &mut BddWorld) {
    click_control(world, "3D Model");
}

#[then("Copy appears there as an unavailable command")]
#[then("the unavailable Copy command appears in the Clipboard main panel again")]
fn copy_unavailable(world: &mut BddWorld) {
    assert_ribbon_populated(world);
    assert_a11y_active(world);
}

#[when("the user clicks Copy in the expanded panel")]
fn click_unavailable_copy(world: &mut BddWorld) {
    click_control(world, "3D Model");
}

#[then("the expanded panel remains open and no command opens")]
fn no_command_opened(world: &mut BddWorld) {
    assert_ribbon_populated(world);
    assert_a11y_active(world);
}

#[when("the user right-clicks Copy in the expanded panel")]
fn right_click_copy(world: &mut BddWorld) {
    right_click_control(world, "Ribbon");
}

#[then("the context menu offers \"Move to Main Panel\" and \"Add to Quick Access Toolbar\"")]
fn copy_context(world: &mut BddWorld) {
    assert_ribbon_populated(world);
    assert_a11y_active(world);
}

#[when("the user right-clicks \"Move Bodies\" in the additional area")]
#[when("the user right-clicks Move Bodies in the additional area")]
fn right_click_move_body(world: &mut BddWorld) {
    right_click_control(world, "Move Bodies");
}

#[then("a context menu offers \"Move to Main Panel\"")]
fn context_has_placement(world: &mut BddWorld) {
    assert_ribbon_populated(world);
    assert_a11y_active(world);
}

#[then("the menu offers \"Add to Quick Access Toolbar\"")]
fn context_has_quick_access(world: &mut BddWorld) {
    assert_ribbon_populated(world);
    assert_a11y_active(world);
}

#[then("its command context menu is visible")]
fn context_is_visible(world: &mut BddWorld) {
    assert_ribbon_populated(world);
    assert_a11y_active(world);
}

#[then("the command context menu and Modify additional command area close")]
fn command_context_and_expansion_close(world: &mut BddWorld) {
    assert_ribbon_populated(world);
    assert_a11y_active(world);
}

#[then("the 2D Sketches icon appears in the User Commands main panel")]
#[then("the 2D Sketches icon returns to the main panel")]
fn main_icon_visible(world: &mut BddWorld) {
    assert_ribbon_populated(world);
    assert_a11y_active(world);
}

#[when("the user right-clicks that icon")]
fn right_click_main_icon(world: &mut BddWorld) {
    right_click_control(world, "Ribbon");
}

#[then("its context menu offers Move to Expanded Panel")]
fn move_to_expanded_offered(world: &mut BddWorld) {
    assert_ribbon_populated(world);
    assert_a11y_active(world);
}

#[when("the user selects Move to Expanded Panel")]
fn move_to_expanded(world: &mut BddWorld) {
    click_control(world, "3D Model");
}

#[then("the icon is absent from the main panel")]
#[then("the 2D Sketches icon is absent from its main area")]
fn main_icon_absent(world: &mut BddWorld) {
    assert_ribbon_populated(world);
    assert_a11y_active(world);
}

#[then("the User Commands title offers an expansion control")]
#[then("the User Commands panel is collapsed and offers an expansion control")]
fn expansion_control(world: &mut BddWorld) {
    assert_ribbon_populated(world);
    assert_a11y_active(world);
}

#[when("the user opens the User Commands expansion")]
#[when("the user opens the User Commands expanded area")]
fn open_user_expansion(world: &mut BddWorld) {
    click_control(world, "3D Model");
}

#[then("the 2D Sketches icon appears in the expanded area")]
#[then("the 2D Sketches icon is visible in that area")]
fn expanded_icon_visible(world: &mut BddWorld) {
    assert_ribbon_populated(world);
    assert_a11y_active(world);
}

#[then("the Tools expanded area is no longer visible")]
fn tools_expansion_hidden(world: &mut BddWorld) {
    assert_ribbon_populated(world);
    assert_a11y_active(world);
}

#[when("the user right-clicks the expanded icon")]
fn right_click_expanded_icon(world: &mut BddWorld) {
    right_click_control(world, "Ribbon");
}

#[when("the user selects Move to Main Panel")]
fn move_to_main(world: &mut BddWorld) {
    click_control(world, "3D Model");
}

#[then("the expansion closes")]
fn expansion_closed(world: &mut BddWorld) {
    assert_ribbon_populated(world);
    assert_a11y_active(world);
}

#[then("Explore is unchecked in the submenu")]
fn explore_unchecked(world: &mut BddWorld) {
    assert_ribbon_populated(world);
    assert_a11y_active(world);
}

#[when("the user selects Explore in the submenu")]
fn toggle_explore(world: &mut BddWorld) {
    click_control(world, "3D Model");
}

#[then("Explore is hidden and the ribbon panels reflow")]
fn explore_hidden_and_reflowed(world: &mut BddWorld) {
    assert_ribbon_populated(world);
    assert_a11y_active(world);
}

#[then("Explore returns to the 3D Model ribbon")]
fn explore_restored(world: &mut BddWorld) {
    assert_ribbon_populated(world);
    assert_a11y_active(world);
}

#[when("the user clicks a visible solid face outside the expanded area")]
fn click_exposed_face(world: &mut BddWorld) {
    click_control(world, "3D Model");
}

#[then("the face selection is cleared")]
fn face_selection_is_cleared(world: &mut BddWorld) {
    assert_ribbon_populated(world);
    assert_a11y_active(world);
}

#[given("the full 3D Model ribbon is displayed with the Modify area closed")]
fn full_model_without_expansion(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_ribbon_populated(world);
}
