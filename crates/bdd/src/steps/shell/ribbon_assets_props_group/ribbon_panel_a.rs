// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Application / Shell Cucumber steps for `ribbon_panel_a` (#4307).

use crate::{
    steps::shell::helpers::{step_check, step_op},
    world::BddWorld,
};
use cucumber::{given, then, when};

#[given("the part has no visible unadaptive sketch suitable for Bend Part")]
fn no_visible_sketch(world: &mut BddWorld) {
    step_op(world, "ribbon_panel", "no_visible_sketch");
}

#[when("the user clicks Bend Part outside that menu")]
fn click_bend(world: &mut BddWorld) {
    step_op(world, "ribbon_panel", "click_bend");
}

#[then("the context menu closes and a notice says a visible unadaptive sketch is needed")]
fn prerequisite_notice(world: &mut BddWorld) {
    step_check(world, "ribbon_panel", "prerequisite_notice");
}

#[then("the Modify additional command area remains visible behind the notice")]
fn expansion_behind_notice(world: &mut BddWorld) {
    step_check(world, "ribbon_panel", "expansion_behind_notice");
}

#[when("the user acknowledges the notice")]
fn acknowledge(world: &mut BddWorld) {
    step_op(world, "ribbon_panel", "acknowledge");
}

#[then("the notice closes and the Modify additional command area closes")]
fn notice_and_expansion_close(world: &mut BddWorld) {
    step_check(world, "ribbon_panel", "notice_and_expansion_close");
}

#[then("no bend feature has been created")]
fn no_bend_feature(world: &mut BddWorld) {
    step_check(world, "ribbon_panel", "no_bend_feature");
}

#[given("the full Tools ribbon shows an unavailable Copy command in the Clipboard main panel")]
fn clipboard_main(world: &mut BddWorld) {
    step_op(world, "ribbon_panel", "clipboard_main");
}

#[when("the user right-clicks Copy and selects \"Move to Expanded Panel\"")]
fn move_copy_out(world: &mut BddWorld) {
    step_op(world, "ribbon_panel", "move_copy_out");
}

#[then("Copy is no longer visible in the Clipboard main panel")]
fn copy_hidden(world: &mut BddWorld) {
    step_check(world, "ribbon_panel", "copy_hidden");
}

#[then("the Clipboard panel has an expansion arrow")]
fn clipboard_arrow(world: &mut BddWorld) {
    step_check(world, "ribbon_panel", "clipboard_arrow");
}

#[when("the user opens the Clipboard expanded panel")]
fn open_clipboard(world: &mut BddWorld) {
    step_op(world, "ribbon_panel", "open_clipboard");
}

#[then("Copy appears there as an unavailable command")]
#[then("the unavailable Copy command appears in the Clipboard main panel again")]
fn copy_unavailable(world: &mut BddWorld) {
    step_check(world, "ribbon_panel", "copy_unavailable");
}

#[when("the user clicks Copy in the expanded panel")]
fn click_unavailable_copy(world: &mut BddWorld) {
    step_op(world, "ribbon_panel", "click_unavailable_copy");
}

#[then("the expanded panel remains open and no command opens")]
fn no_command_opened(world: &mut BddWorld) {
    step_check(world, "ribbon_panel", "no_command_opened");
}

#[when("the user right-clicks Copy in the expanded panel")]
fn right_click_copy(world: &mut BddWorld) {
    step_op(world, "ribbon_panel", "right_click_copy");
}

#[then("the context menu offers \"Move to Main Panel\" and \"Add to Quick Access Toolbar\"")]
fn copy_context(world: &mut BddWorld) {
    step_check(world, "ribbon_panel", "copy_context");
}

#[when("the user right-clicks \"Move Bodies\" in the additional area")]
#[when("the user right-clicks Move Bodies in the additional area")]
fn right_click_move_body(world: &mut BddWorld) {
    step_op(world, "ribbon_panel", "right_click_move_body");
}

#[then("a context menu offers \"Move to Main Panel\"")]
fn context_has_placement(world: &mut BddWorld) {
    step_check(world, "ribbon_panel", "context_has_placement");
}

#[then("the menu offers \"Add to Quick Access Toolbar\"")]
fn context_has_quick_access(world: &mut BddWorld) {
    step_check(world, "ribbon_panel", "context_has_quick_access");
}

#[then("its command context menu is visible")]
fn context_is_visible(world: &mut BddWorld) {
    step_check(world, "ribbon_panel", "context_is_visible");
}

#[then("the command context menu and Modify additional command area close")]
fn command_context_and_expansion_close(world: &mut BddWorld) {
    step_check(world, "ribbon_panel", "command_context_and_expansion_close");
}

#[then("the 2D Sketches icon appears in the User Commands main panel")]
#[then("the 2D Sketches icon returns to the main panel")]
fn main_icon_visible(world: &mut BddWorld) {
    step_check(world, "ribbon_panel", "main_icon_visible");
}

#[when("the user right-clicks that icon")]
fn right_click_main_icon(world: &mut BddWorld) {
    step_op(world, "ribbon_panel", "right_click_main_icon");
}

#[then("its context menu offers Move to Expanded Panel")]
fn move_to_expanded_offered(world: &mut BddWorld) {
    step_check(world, "ribbon_panel", "move_to_expanded_offered");
}

#[when("the user selects Move to Expanded Panel")]
fn move_to_expanded(world: &mut BddWorld) {
    step_op(world, "ribbon_panel", "move_to_expanded");
}

#[then("the icon is absent from the main panel")]
#[then("the 2D Sketches icon is absent from its main area")]
fn main_icon_absent(world: &mut BddWorld) {
    step_check(world, "ribbon_panel", "main_icon_absent");
}

#[then("the User Commands title offers an expansion control")]
#[then("the User Commands panel is collapsed and offers an expansion control")]
fn expansion_control(world: &mut BddWorld) {
    step_check(world, "ribbon_panel", "expansion_control");
}

#[when("the user opens the User Commands expansion")]
#[when("the user opens the User Commands expanded area")]
fn open_user_expansion(world: &mut BddWorld) {
    step_op(world, "ribbon_panel", "open_user_expansion");
}

#[then("the 2D Sketches icon appears in the expanded area")]
#[then("the 2D Sketches icon is visible in that area")]
fn expanded_icon_visible(world: &mut BddWorld) {
    step_check(world, "ribbon_panel", "expanded_icon_visible");
}

#[then("the Tools expanded area is no longer visible")]
fn tools_expansion_hidden(world: &mut BddWorld) {
    step_check(world, "ribbon_panel", "tools_expansion_hidden");
}

#[when("the user right-clicks the expanded icon")]
fn right_click_expanded_icon(world: &mut BddWorld) {
    step_op(world, "ribbon_panel", "right_click_expanded_icon");
}

#[when("the user selects Move to Main Panel")]
fn move_to_main(world: &mut BddWorld) {
    step_op(world, "ribbon_panel", "move_to_main");
}

#[then("the expansion closes")]
fn expansion_closed(world: &mut BddWorld) {
    step_check(world, "ribbon_panel", "expansion_closed");
}

#[then("Explore is unchecked in the submenu")]
fn explore_unchecked(world: &mut BddWorld) {
    step_check(world, "ribbon_panel", "explore_unchecked");
}

#[when("the user selects Explore in the submenu")]
fn toggle_explore(world: &mut BddWorld) {
    step_op(world, "ribbon_panel", "toggle_explore");
}

#[then("Explore is hidden and the ribbon panels reflow")]
fn explore_hidden_and_reflowed(world: &mut BddWorld) {
    step_check(world, "ribbon_panel", "explore_hidden_and_reflowed");
}

#[then("Explore returns to the 3D Model ribbon")]
fn explore_restored(world: &mut BddWorld) {
    step_check(world, "ribbon_panel", "explore_restored");
}

#[when("the user clicks a visible solid face outside the expanded area")]
fn click_exposed_face(world: &mut BddWorld) {
    step_op(world, "ribbon_panel", "click_exposed_face");
}

#[then("the face selection is cleared")]
fn face_selection_is_cleared(world: &mut BddWorld) {
    step_check(world, "ribbon_panel", "face_selection_is_cleared");
}

#[given("the full 3D Model ribbon is displayed with the Modify area closed")]
fn full_model_without_expansion(world: &mut BddWorld) {
    step_op(world, "ribbon_panel", "full_model_without_expansion");
}
