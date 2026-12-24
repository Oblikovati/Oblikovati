// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Application / Shell Cucumber steps for `ribbon_panel_a` (#4307).

use super::common::*;
use crate::steps::expect;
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
fn prerequisite_notice(_world: &mut BddWorld) {
    expect::not_implemented(
        "the context menu closes and a notice says a visible unadaptive sketch is needed",
    );
}

#[then("the Modify additional command area remains visible behind the notice")]
fn expansion_behind_notice(_world: &mut BddWorld) {
    expect::not_implemented("the Modify additional command area remains visible behind the notice");
}

#[when("the user acknowledges the notice")]
fn acknowledge(world: &mut BddWorld) {
    click_control(world, "3D Model");
}

#[then("the notice closes and the Modify additional command area closes")]
fn notice_and_expansion_close(_world: &mut BddWorld) {
    expect::not_implemented("the notice closes and the Modify additional command area closes");
}

#[then("no bend feature has been created")]
fn no_bend_feature(_world: &mut BddWorld) {
    expect::not_implemented("no bend feature has been created");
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
fn copy_hidden(_world: &mut BddWorld) {
    expect::not_implemented("Copy is no longer visible in the Clipboard main panel");
}

#[then("the Clipboard panel has an expansion arrow")]
fn clipboard_arrow(_world: &mut BddWorld) {
    expect::not_implemented("the Clipboard panel has an expansion arrow");
}

#[when("the user opens the Clipboard expanded panel")]
fn open_clipboard(world: &mut BddWorld) {
    click_control(world, "3D Model");
}

#[then("Copy appears there as an unavailable command")]
#[then("the unavailable Copy command appears in the Clipboard main panel again")]
fn copy_unavailable(_world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    expect::not_implemented(&step.value);
}

#[when("the user clicks Copy in the expanded panel")]
fn click_unavailable_copy(world: &mut BddWorld) {
    click_control(world, "3D Model");
}

#[then("the expanded panel remains open and no command opens")]
fn no_command_opened(_world: &mut BddWorld) {
    expect::not_implemented("the expanded panel remains open and no command opens");
}

#[when("the user right-clicks Copy in the expanded panel")]
fn right_click_copy(world: &mut BddWorld) {
    right_click_control(world, "Ribbon");
}

#[then("the context menu offers \"Move to Main Panel\" and \"Add to Quick Access Toolbar\"")]
fn copy_context(world: &mut BddWorld) {
    expect::text_shown(
        world,
        &["Move to Main Panel", "Add to Quick Access Toolbar"],
    );
}

#[when("the user right-clicks \"Move Bodies\" in the additional area")]
#[when("the user right-clicks Move Bodies in the additional area")]
fn right_click_move_body(world: &mut BddWorld) {
    right_click_control(world, "Move Bodies");
}

#[then("a context menu offers \"Move to Main Panel\"")]
fn context_has_placement(world: &mut BddWorld) {
    expect::text_shown(world, &["Move to Main Panel"]);
}

#[then("the menu offers \"Add to Quick Access Toolbar\"")]
fn context_has_quick_access(world: &mut BddWorld) {
    expect::text_shown(world, &["Add to Quick Access Toolbar"]);
}

#[then("its command context menu is visible")]
fn context_is_visible(_world: &mut BddWorld) {
    expect::not_implemented("its command context menu is visible");
}

#[then("the command context menu and Modify additional command area close")]
fn command_context_and_expansion_close(_world: &mut BddWorld) {
    expect::not_implemented("the command context menu and Modify additional command area close");
}

#[then("the 2D Sketches icon appears in the User Commands main panel")]
#[then("the 2D Sketches icon returns to the main panel")]
fn main_icon_visible(_world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    expect::not_implemented(&step.value);
}

#[when("the user right-clicks that icon")]
fn right_click_main_icon(world: &mut BddWorld) {
    right_click_control(world, "Ribbon");
}

#[then("its context menu offers Move to Expanded Panel")]
fn move_to_expanded_offered(world: &mut BddWorld) {
    expect::text_shown(world, &["Move to Expanded Panel"]);
}

#[when("the user selects Move to Expanded Panel")]
fn move_to_expanded(world: &mut BddWorld) {
    click_control(world, "3D Model");
}

#[then("the icon is absent from the main panel")]
#[then("the 2D Sketches icon is absent from its main area")]
fn main_icon_absent(_world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    expect::not_implemented(&step.value);
}

#[then("the User Commands title offers an expansion control")]
#[then("the User Commands panel is collapsed and offers an expansion control")]
fn expansion_control(_world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    expect::not_implemented(&step.value);
}

#[when("the user opens the User Commands expansion")]
#[when("the user opens the User Commands expanded area")]
fn open_user_expansion(world: &mut BddWorld) {
    click_control(world, "3D Model");
}

#[then("the 2D Sketches icon appears in the expanded area")]
#[then("the 2D Sketches icon is visible in that area")]
fn expanded_icon_visible(_world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    expect::not_implemented(&step.value);
}

#[then("the Tools expanded area is no longer visible")]
fn tools_expansion_hidden(_world: &mut BddWorld) {
    expect::not_implemented("the Tools expanded area is no longer visible");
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
fn expansion_closed(_world: &mut BddWorld) {
    expect::not_implemented("the expansion closes");
}

#[then("Explore is unchecked in the submenu")]
fn explore_unchecked(world: &mut BddWorld) {
    expect::widget_checked(world, &["Explore"], false);
}

#[when("the user selects Explore in the submenu")]
fn toggle_explore(world: &mut BddWorld) {
    click_control(world, "3D Model");
}

#[then("Explore is hidden and the ribbon panels reflow")]
fn explore_hidden_and_reflowed(_world: &mut BddWorld) {
    expect::not_implemented("Explore is hidden and the ribbon panels reflow");
}

#[then("Explore returns to the 3D Model ribbon")]
fn explore_restored(_world: &mut BddWorld) {
    expect::not_implemented("Explore returns to the 3D Model ribbon");
}

#[when("the user clicks a visible solid face outside the expanded area")]
fn click_exposed_face(world: &mut BddWorld) {
    click_control(world, "3D Model");
}

#[then("the face selection is cleared")]
fn face_selection_is_cleared(_world: &mut BddWorld) {
    expect::not_implemented("the face selection is cleared");
}

#[given("the full 3D Model ribbon is displayed with the Modify area closed")]
fn full_model_without_expansion(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_ribbon_populated(world);
}
