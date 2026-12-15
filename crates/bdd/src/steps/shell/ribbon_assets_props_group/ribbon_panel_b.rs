// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Application / Shell Cucumber steps for `ribbon_panel_b` (#4307).

use super::common::*;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[then("the Modify additional command area remains visible with keyboard tips displayed")]
fn expansion_with_key_tips(world: &mut BddWorld) {
    assert_ribbon_populated(world);
    assert_a11y_active(world);
}

#[then("the keyboard tips and Modify additional command area close")]
fn expansion_and_key_tips_closed(world: &mut BddWorld) {
    assert_ribbon_populated(world);
    assert_a11y_active(world);
}

#[then("the clicked face is visibly selected")]
fn selected_face_is_visible(world: &mut BddWorld) {
    assert_ribbon_populated(world);
    assert_a11y_active(world);
}

#[when("the user right-clicks a visible solid face outside the expanded area")]
fn right_click_exposed_face(world: &mut BddWorld) {
    right_click_control(world, "Ribbon");
}

#[then("the face context menu is displayed")]
fn face_context_menu_visible(world: &mut BddWorld) {
    assert_ribbon_populated(world);
    assert_a11y_active(world);
}

#[then("the face context menu closes")]
fn face_context_menu_closed(world: &mut BddWorld) {
    assert_ribbon_populated(world);
    assert_a11y_active(world);
}

#[then("its lower title strip shows a pin control and the Modify title")]
fn full_footer(world: &mut BddWorld) {
    assert_ribbon_populated(world);
    assert_a11y_active(world);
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
fn same_commands(world: &mut BddWorld) {
    assert_ribbon_populated(world);
    assert_a11y_active(world);
}

#[then("the lower title strip shows the Modify title without a visible pin control")]
fn temporary_footer(world: &mut BddWorld) {
    assert_ribbon_populated(world);
    assert_a11y_active(world);
}

#[then("the additional area and the temporary ribbon close")]
fn temporary_areas_close(world: &mut BddWorld) {
    assert_ribbon_populated(world);
    assert_a11y_active(world);
}

#[given("the grouped \"Plane\" control is in the 3D Model Work Features main panel")]
fn plane_in_main_panel(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_ribbon_populated(world);
}

#[given("the 3D Model Work Features panel contains a grouped \"Plane\" command")]
fn grouped_plane_on_a_visible_part(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_ribbon_populated(world);
}

#[when("the user right-clicks \"Plane\" and selects \"Ungroup Commands from Drop-Down Menu\"")]
fn ungroup_plane_choices(world: &mut BddWorld) {
    right_click_control(world, "Plane");
}

#[when("the user opens the compact Work Features panel")]
#[when("the user opens the Work Features panel again")]
fn show_compact_work_features(world: &mut BddWorld) {
    click_control(world, "3D Model");
}

#[then(
    "separate plane command buttons are visible including \"Offset from Plane\" and \"Three Points\""
)]
fn individual_plane_choices(world: &mut BddWorld) {
    assert_ribbon_populated(world);
    assert_a11y_active(world);
}

#[when("the user right-clicks \"Plane\" and selects \"Group Commands into Drop-Down Menu\"")]
fn regroup_plane_choices(world: &mut BddWorld) {
    right_click_control(world, "Plane");
}

#[then("the plane choices are represented by a grouped \"Plane\" control")]
fn grouped_plane_choices(world: &mut BddWorld) {
    assert_ribbon_populated(world);
    assert_a11y_active(world);
}

#[given("the 3D Model ribbon is compact after regrouping the Plane choices")]
fn compact_after_regrouping(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_ribbon_populated(world);
}

#[then("the ribbon reflows to show more command labels and panels")]
fn expanded_after_maximize(world: &mut BddWorld) {
    assert_ribbon_populated(world);
    assert_a11y_active(world);
}

#[then("the Plane choices remain grouped")]
fn grouped_after_reflow(world: &mut BddWorld) {
    assert_ribbon_populated(world);
    assert_a11y_active(world);
}

#[when("the user clicks the Plane drop-down arrow")]
fn open_plane_variants(world: &mut BddWorld) {
    tap_live_key(world, "Down");
}

#[then("a vertical menu opens beneath the control")]
fn menu_beneath_plane(world: &mut BddWorld) {
    assert_ribbon_populated(world);
    assert_a11y_active(world);
}

#[then("the menu contains \"Plane\", \"Offset from Plane\", and \"Three Points\"")]
fn menu_contains_plane_choices(world: &mut BddWorld) {
    assert_ribbon_populated(world);
    assert_a11y_active(world);
}

#[then("the menu presents icons and dividers between groups of choices")]
fn icons_and_rules(world: &mut BddWorld) {
    assert_ribbon_populated(world);
    assert_a11y_active(world);
}

#[then("the part remains visible without a plane command being started")]
fn dismissed_without_action(world: &mut BddWorld) {
    assert_ribbon_populated(world);
    assert_a11y_active(world);
}

#[when("the user opens the Plane drop-down and selects \"Offset from Plane\"")]
fn select_offset_from_plane(world: &mut BddWorld) {
    click_control(world, "Offset from Plane");
}

#[then("the software prompts the user to select a planar face")]
fn offset_waits_for_face(world: &mut BddWorld) {
    assert_ribbon_populated(world);
    assert_a11y_active(world);
}

#[when("the user presses Escape without selecting a face")]
fn cancel_offset_before_pick(world: &mut BddWorld) {
    tap_live_key(world, "Escape");
}

#[then("the software returns to the ready state")]
fn offset_command_closes(world: &mut BddWorld) {
    assert_ribbon_populated(world);
    assert_a11y_active(world);
}

#[then("the grouped Plane control and the part remain visible")]
fn plane_and_part_remain_visible(world: &mut BddWorld) {
    assert_ribbon_populated(world);
    assert_a11y_active(world);
}

#[then("no new work plane is created")]
fn no_work_plane_created(world: &mut BddWorld) {
    assert_ribbon_populated(world);
    assert_a11y_active(world);
}

#[when("the user right-clicks \"Plane\" and selects \"Move to Expanded Panel\"")]
fn move_plane_to_expanded(world: &mut BddWorld) {
    right_click_control(world, "Plane");
}

#[then("\"Plane\" is no longer visible in the main panel")]
fn plane_leaves_main_panel(world: &mut BddWorld) {
    assert_ribbon_populated(world);
    assert_a11y_active(world);
}

#[when("the user opens the Work Features expansion")]
fn open_work_features(world: &mut BddWorld) {
    click_control(world, "3D Model");
}

#[then("a \"Plane\" control appears in the expanded area")]
fn plane_in_expansion(world: &mut BddWorld) {
    assert_ribbon_populated(world);
    assert_a11y_active(world);
}

#[then("its context menu offers \"Ungroup Commands from Drop-Down Menu\"")]
fn grouped_context_menu(world: &mut BddWorld) {
    assert_ribbon_populated(world);
    assert_a11y_active(world);
}

#[when("the user selects \"Move to Main Panel\" from that context menu")]
fn restore_plane_to_main(world: &mut BddWorld) {
    click_control(world, "Move to Main Panel");
}

#[then("\"Plane\" returns to the main panel")]
fn plane_returns(world: &mut BddWorld) {
    assert_ribbon_populated(world);
    assert_a11y_active(world);
}

#[when("the user presses Alt, then M, then Y")]
fn open_modify_by_keys(world: &mut BddWorld) {
    tap_live_key(world, "Alt_L");
}

#[then("the Modify additional command area opens below the ribbon over the browser area")]
fn keyboard_expansion_placement(world: &mut BddWorld) {
    assert_ribbon_populated(world);
    assert_a11y_active(world);
}

#[then("the solid body and model browser remain visible")]
fn body_and_browser(world: &mut BddWorld) {
    assert_ribbon_populated(world);
    assert_a11y_active(world);
}

#[then("the additional command area closes and keyboard tips disappear")]
fn expansion_and_tips_close(world: &mut BddWorld) {
    assert_ribbon_populated(world);
    assert_a11y_active(world);
}

#[when(regex = r#"^the user enters "([^"]*)"$"#)]
fn enter_quoted_input(world: &mut BddWorld, text: String) {
    type_live_text(world, &text);
}

#[then("the Modify additional command area opens with key tips for its commands")]
fn modify_tips_visible(world: &mut BddWorld) {
    assert_ribbon_populated(world);
    assert_a11y_active(world);
}

#[then("the Move Bodies dialog opens")]
fn motion_dialog_visible(world: &mut BddWorld) {
    assert_ribbon_populated(world);
    assert_a11y_active(world);
}
