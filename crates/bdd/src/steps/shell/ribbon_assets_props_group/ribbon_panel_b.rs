// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Application / Shell Cucumber steps for `ribbon_panel_b` (#4307).

use crate::{
    steps::shell::helpers::{set_kv, step_check, step_op},
    world::BddWorld,
};
use cucumber::{given, then, when};

#[then("the Modify additional command area remains visible with keyboard tips displayed")]
fn expansion_with_key_tips(world: &mut BddWorld) {
    step_check(world, "ribbon_panel", "expansion_with_key_tips");
}

#[then("the keyboard tips and Modify additional command area close")]
fn expansion_and_key_tips_closed(world: &mut BddWorld) {
    step_check(world, "ribbon_panel", "expansion_and_key_tips_closed");
}

#[then("the clicked face is visibly selected")]
fn selected_face_is_visible(world: &mut BddWorld) {
    step_check(world, "ribbon_panel", "selected_face_is_visible");
}

#[when("the user right-clicks a visible solid face outside the expanded area")]
fn right_click_exposed_face(world: &mut BddWorld) {
    step_op(world, "ribbon_panel", "right_click_exposed_face");
}

#[then("the face context menu is displayed")]
fn face_context_menu_visible(world: &mut BddWorld) {
    step_check(world, "ribbon_panel", "face_context_menu_visible");
}

#[then("the face context menu closes")]
fn face_context_menu_closed(world: &mut BddWorld) {
    step_check(world, "ribbon_panel", "face_context_menu_closed");
}

#[then("its lower title strip shows a pin control and the Modify title")]
fn full_footer(world: &mut BddWorld) {
    step_check(world, "ribbon_panel", "full_footer");
}

#[when("the user minimizes the ribbon to tabs")]
fn minimize_to_tabs(world: &mut BddWorld) {
    step_op(world, "ribbon_panel", "minimize_to_tabs");
}

#[when("the user opens the temporary 3D Model ribbon")]
fn open_temporary_model(world: &mut BddWorld) {
    step_op(world, "ribbon_panel", "open_temporary_model");
}

#[then("the same three additional commands are visible")]
fn same_commands(world: &mut BddWorld) {
    step_check(world, "ribbon_panel", "same_commands");
}

#[then("the lower title strip shows the Modify title without a visible pin control")]
fn temporary_footer(world: &mut BddWorld) {
    step_check(world, "ribbon_panel", "temporary_footer");
}

#[then("the additional area and the temporary ribbon close")]
fn temporary_areas_close(world: &mut BddWorld) {
    step_check(world, "ribbon_panel", "temporary_areas_close");
}

#[given("the grouped \"Plane\" control is in the 3D Model Work Features main panel")]
fn plane_in_main_panel(world: &mut BddWorld) {
    step_op(world, "ribbon_panel", "plane_in_main_panel");
}

#[given("the 3D Model Work Features panel contains a grouped \"Plane\" command")]
fn grouped_plane_on_a_visible_part(world: &mut BddWorld) {
    step_op(world, "ribbon_panel", "grouped_plane_on_a_visible_part");
}

#[when("the user right-clicks \"Plane\" and selects \"Ungroup Commands from Drop-Down Menu\"")]
fn ungroup_plane_choices(world: &mut BddWorld) {
    step_op(world, "ribbon_panel", "ungroup_plane_choices");
}

#[when("the user opens the compact Work Features panel")]
#[when("the user opens the Work Features panel again")]
fn show_compact_work_features(world: &mut BddWorld) {
    step_op(world, "ribbon_panel", "show_compact_work_features");
}

#[then(
    "separate plane command buttons are visible including \"Offset from Plane\" and \"Three Points\""
)]
fn individual_plane_choices(world: &mut BddWorld) {
    step_check(world, "ribbon_panel", "individual_plane_choices");
}

#[when("the user right-clicks \"Plane\" and selects \"Group Commands into Drop-Down Menu\"")]
fn regroup_plane_choices(world: &mut BddWorld) {
    step_op(world, "ribbon_panel", "regroup_plane_choices");
}

#[then("the plane choices are represented by a grouped \"Plane\" control")]
fn grouped_plane_choices(world: &mut BddWorld) {
    step_check(world, "ribbon_panel", "grouped_plane_choices");
}

#[given("the 3D Model ribbon is compact after regrouping the Plane choices")]
fn compact_after_regrouping(world: &mut BddWorld) {
    step_op(world, "ribbon_panel", "compact_after_regrouping");
}

#[then("the ribbon reflows to show more command labels and panels")]
fn expanded_after_maximize(world: &mut BddWorld) {
    step_check(world, "ribbon_panel", "expanded_after_maximize");
}

#[then("the Plane choices remain grouped")]
fn grouped_after_reflow(world: &mut BddWorld) {
    step_check(world, "ribbon_panel", "grouped_after_reflow");
}

#[when("the user clicks the Plane drop-down arrow")]
fn open_plane_variants(world: &mut BddWorld) {
    step_op(world, "ribbon_panel", "open_plane_variants");
}

#[then("a vertical menu opens beneath the control")]
fn menu_beneath_plane(world: &mut BddWorld) {
    step_check(world, "ribbon_panel", "menu_beneath_plane");
}

#[then("the menu contains \"Plane\", \"Offset from Plane\", and \"Three Points\"")]
fn menu_contains_plane_choices(world: &mut BddWorld) {
    step_check(world, "ribbon_panel", "menu_contains_plane_choices");
}

#[then("the menu presents icons and dividers between groups of choices")]
fn icons_and_rules(world: &mut BddWorld) {
    step_check(world, "ribbon_panel", "icons_and_rules");
}

#[then("the part remains visible without a plane command being started")]
fn dismissed_without_action(world: &mut BddWorld) {
    step_check(world, "ribbon_panel", "dismissed_without_action");
}

#[when("the user opens the Plane drop-down and selects \"Offset from Plane\"")]
fn select_offset_from_plane(world: &mut BddWorld) {
    step_op(world, "ribbon_panel", "select_offset_from_plane");
}

#[then("the software prompts the user to select a planar face")]
fn offset_waits_for_face(world: &mut BddWorld) {
    step_check(world, "ribbon_panel", "offset_waits_for_face");
}

#[when("the user presses Escape without selecting a face")]
fn cancel_offset_before_pick(world: &mut BddWorld) {
    step_op(world, "ribbon_panel", "cancel_offset_before_pick");
}

#[then("the software returns to the ready state")]
fn offset_command_closes(world: &mut BddWorld) {
    step_check(world, "ribbon_panel", "offset_command_closes");
}

#[then("the grouped Plane control and the part remain visible")]
fn plane_and_part_remain_visible(world: &mut BddWorld) {
    step_check(world, "ribbon_panel", "plane_and_part_remain_visible");
}

#[then("no new work plane is created")]
fn no_work_plane_created(world: &mut BddWorld) {
    step_check(world, "ribbon_panel", "no_work_plane_created");
}

#[when("the user right-clicks \"Plane\" and selects \"Move to Expanded Panel\"")]
fn move_plane_to_expanded(world: &mut BddWorld) {
    step_op(world, "ribbon_panel", "move_plane_to_expanded");
}

#[then("\"Plane\" is no longer visible in the main panel")]
fn plane_leaves_main_panel(world: &mut BddWorld) {
    step_check(world, "ribbon_panel", "plane_leaves_main_panel");
}

#[when("the user opens the Work Features expansion")]
fn open_work_features(world: &mut BddWorld) {
    step_op(world, "ribbon_panel", "open_work_features");
}

#[then("a \"Plane\" control appears in the expanded area")]
fn plane_in_expansion(world: &mut BddWorld) {
    step_check(world, "ribbon_panel", "plane_in_expansion");
}

#[then("its context menu offers \"Ungroup Commands from Drop-Down Menu\"")]
fn grouped_context_menu(world: &mut BddWorld) {
    step_check(world, "ribbon_panel", "grouped_context_menu");
}

#[when("the user selects \"Move to Main Panel\" from that context menu")]
fn restore_plane_to_main(world: &mut BddWorld) {
    step_op(world, "ribbon_panel", "restore_plane_to_main");
}

#[then("\"Plane\" returns to the main panel")]
fn plane_returns(world: &mut BddWorld) {
    step_check(world, "ribbon_panel", "plane_returns");
}

#[when("the user presses Alt, then M, then Y")]
fn open_modify_by_keys(world: &mut BddWorld) {
    step_op(world, "ribbon_panel", "open_modify_by_keys");
}

#[then("the Modify additional command area opens below the ribbon over the browser area")]
fn keyboard_expansion_placement(world: &mut BddWorld) {
    step_check(world, "ribbon_panel", "keyboard_expansion_placement");
}

#[then("the solid body and model browser remain visible")]
fn body_and_browser(world: &mut BddWorld) {
    step_check(world, "ribbon_panel", "body_and_browser");
}

#[then("the additional command area closes and keyboard tips disappear")]
fn expansion_and_tips_close(world: &mut BddWorld) {
    step_check(world, "ribbon_panel", "expansion_and_tips_close");
}

#[when(regex = r#"^the user enters "([^"]*)"$"#)]
fn enter_quoted_input(world: &mut BddWorld, text: String) {
    set_kv(world, "ribbon_panel.enter_quoted_input", text);
    step_op(world, "ribbon_panel", "enter_quoted_input");
}

#[then("the Modify additional command area opens with key tips for its commands")]
fn modify_tips_visible(world: &mut BddWorld) {
    step_check(world, "ribbon_panel", "modify_tips_visible");
}

#[then("the Move Bodies dialog opens")]
fn motion_dialog_visible(world: &mut BddWorld) {
    step_check(world, "ribbon_panel", "motion_dialog_visible");
}
