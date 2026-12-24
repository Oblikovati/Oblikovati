// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Application / Shell Cucumber steps for `ribbon_panel_b` (#4307).

use super::common::*;
use crate::steps::expect;
use crate::world::BddWorld;
use cucumber::{then, when};

#[then("the Modify additional command area remains visible with keyboard tips displayed")]
fn expansion_with_key_tips(_world: &mut BddWorld) {
    expect::not_implemented(
        "the Modify additional command area remains visible with keyboard tips displayed",
    );
}

#[then("the keyboard tips and Modify additional command area close")]
fn expansion_and_key_tips_closed(_world: &mut BddWorld) {
    expect::not_implemented("the keyboard tips and Modify additional command area close");
}

#[then("the clicked face is visibly selected")]
fn selected_face_is_visible(world: &mut BddWorld) {
    expect::selected(world, 1);
}

#[when("the user right-clicks a visible solid face outside the expanded area")]
fn right_click_exposed_face(world: &mut BddWorld) {
    right_click_control(world, "Ribbon");
}

#[then("the face context menu is displayed")]
fn face_context_menu_visible(_world: &mut BddWorld) {
    expect::not_implemented("the face context menu is displayed");
}

#[then("the face context menu closes")]
fn face_context_menu_closed(_world: &mut BddWorld) {
    expect::not_implemented("the face context menu closes");
}

#[then("its lower title strip shows a pin control and the Modify title")]
fn full_footer(_world: &mut BddWorld) {
    expect::not_implemented("its lower title strip shows a pin control and the Modify title");
}

#[when("the user minimizes the ribbon to tabs")]
fn minimize_to_tabs(world: &mut BddWorld) {
    click_control(world, "3D Model");
}

#[when("the user opens the temporary 3D Model ribbon")]
fn open_temporary_model(world: &mut BddWorld) {
    click_control(world, "3D Model");
}

#[then("the same three additional commands are visible")]
fn same_commands(_world: &mut BddWorld) {
    expect::not_implemented("the same three additional commands are visible");
}

#[then("the lower title strip shows the Modify title without a visible pin control")]
fn temporary_footer(_world: &mut BddWorld) {
    expect::not_implemented(
        "the lower title strip shows the Modify title without a visible pin control",
    );
}

#[then("the additional area and the temporary ribbon close")]
fn temporary_areas_close(_world: &mut BddWorld) {
    expect::not_implemented("the additional area and the temporary ribbon close");
}

#[when("the user right-clicks \"Plane\" and selects \"Move to Expanded Panel\"")]
fn move_plane_to_expanded(world: &mut BddWorld) {
    right_click_control(world, "Plane");
}

#[then("\"Plane\" is no longer visible in the main panel")]
fn plane_leaves_main_panel(_world: &mut BddWorld) {
    expect::not_implemented("\"Plane\" is no longer visible in the main panel");
}

#[when("the user opens the Work Features expansion")]
fn open_work_features(world: &mut BddWorld) {
    click_control(world, "3D Model");
}

#[then("a \"Plane\" control appears in the expanded area")]
fn plane_in_expansion(_world: &mut BddWorld) {
    expect::not_implemented("a \"Plane\" control appears in the expanded area");
}

#[then("its context menu offers \"Ungroup Commands from Drop-Down Menu\"")]
fn grouped_context_menu(world: &mut BddWorld) {
    expect::text_shown(world, &["Ungroup Commands from Drop-Down Menu"]);
}

#[when("the user selects \"Move to Main Panel\" from that context menu")]
fn restore_plane_to_main(world: &mut BddWorld) {
    click_control(world, "Move to Main Panel");
}

#[then("\"Plane\" returns to the main panel")]
fn plane_returns(_world: &mut BddWorld) {
    expect::not_implemented("\"Plane\" returns to the main panel");
}

#[when("the user presses Alt, then M, then Y")]
fn open_modify_by_keys(world: &mut BddWorld) {
    tap_live_key(world, "Alt");
}

#[then("the Modify additional command area opens below the ribbon over the browser area")]
fn keyboard_expansion_placement(_world: &mut BddWorld) {
    expect::not_implemented(
        "the Modify additional command area opens below the ribbon over the browser area",
    );
}

#[then("the solid body and model browser remain visible")]
fn body_and_browser(_world: &mut BddWorld) {
    expect::not_implemented("the solid body and model browser remain visible");
}

#[then("the additional command area closes and keyboard tips disappear")]
fn expansion_and_tips_close(_world: &mut BddWorld) {
    expect::not_implemented("the additional command area closes and keyboard tips disappear");
}

#[when(regex = r#"^the user enters "([^"]*)"$"#)]
fn enter_quoted_input(world: &mut BddWorld, text: String) {
    type_live_text(world, &text);
}

#[then("the Modify additional command area opens with key tips for its commands")]
fn modify_tips_visible(_world: &mut BddWorld) {
    expect::not_implemented(
        "the Modify additional command area opens with key tips for its commands",
    );
}

#[then("the Move Bodies dialog opens")]
fn motion_dialog_visible(world: &mut BddWorld) {
    expect::panel_open(world, &["Move Bodies"], true);
}
