// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Application / Shell Cucumber steps for `ribbon-docking` part A (#4307).

use crate::{
    steps::shell::helpers::{step_check, step_op},
    world::BddWorld,
};
use cucumber::{given, then, when};

#[given("the full Manage ribbon is docked at the top")]
fn active_tab_manage_ribbon_at_top(world: &mut BddWorld) {
    step_op(world, "ribbon_docking", "active_tab_manage_ribbon_at_top");
}

#[given("panel titles are shown")]
fn active_tab_titles_shown(world: &mut BddWorld) {
    step_op(world, "ribbon_docking", "active_tab_titles_shown");
}

#[given("the full 3D Model ribbon is docked at the top")]
#[given("the full 3D Model ribbon is at the top")]
fn active_tab_model_ribbon_at_top(world: &mut BddWorld) {
    step_op(world, "ribbon_docking", "active_tab_model_ribbon_at_top");
}

#[when("the user right-clicks the active 3D Model tab")]
fn active_tab_right_click_model(world: &mut BddWorld) {
    step_op(world, "ribbon_docking", "active_tab_right_click_model");
}

#[when("I right-click the active 3D Model tab and open Docking Positions")]
#[when("the user right-clicks the active 3D Model tab and opens Docking Positions")]
fn active_tab_open_model_docking_positions(world: &mut BddWorld) {
    step_op(
        world,
        "ribbon_docking",
        "active_tab_open_model_docking_positions",
    );
}

#[when("I right-click the active 3D Model tab and choose Left from Docking Positions")]
#[when("the user right-clicks the active 3D Model tab and chooses Left from Docking Positions")]
fn active_tab_dock_left_from_model_tab(world: &mut BddWorld) {
    step_op(
        world,
        "ribbon_docking",
        "active_tab_dock_left_from_model_tab",
    );
}

#[then("the 3D Model ribbon remains visible")]
fn active_tab_model_still_visible(world: &mut BddWorld) {
    step_check(world, "ribbon_docking", "active_tab_model_still_visible");
}

#[then("the Docking Positions submenu closes and the context menu remains open")]
#[then("the Docking Positions submenu closes and the title context menu remains open")]
fn active_tab_docking_submenu_closed(world: &mut BddWorld) {
    step_check(world, "ribbon_docking", "active_tab_docking_submenu_closed");
}

#[then("the context menu closes and the 3D Model ribbon remains docked at the top")]
fn active_tab_context_closed_at_top(world: &mut BddWorld) {
    step_check(world, "ribbon_docking", "active_tab_context_closed_at_top");
}

#[when("the user right-clicks the Manage panel title")]
fn active_tab_right_click_manage_panel_title(world: &mut BddWorld) {
    step_op(
        world,
        "ribbon_docking",
        "active_tab_right_click_manage_panel_title",
    );
}

#[then("the context menu closes and the Manage ribbon remains docked at the top")]
fn active_tab_manage_context_closed_at_top(world: &mut BddWorld) {
    step_check(
        world,
        "ribbon_docking",
        "active_tab_manage_context_closed_at_top",
    );
}

#[when("the user right-clicks the active Manage tab")]
fn active_tab_right_click_manage(world: &mut BddWorld) {
    step_op(world, "ribbon_docking", "active_tab_right_click_manage");
}

#[then("Show Panel Titles is checked")]
fn active_tab_titles_checked(world: &mut BddWorld) {
    step_check(world, "ribbon_docking", "active_tab_titles_checked");
}

#[then("the menu offers Customize User Commands, Undock Ribbon and Docking Positions")]
fn active_tab_menu_commands(world: &mut BddWorld) {
    step_check(world, "ribbon_docking", "active_tab_menu_commands");
}

#[then("it offers Customize User Commands and undocks Ribbon")]
fn active_tab_customize_and_undock_offered(world: &mut BddWorld) {
    step_check(
        world,
        "ribbon_docking",
        "active_tab_customize_and_undock_offered",
    );
}

#[then("the Manage ribbon remains visible")]
fn active_tab_manage_still_visible(world: &mut BddWorld) {
    step_check(world, "ribbon_docking", "active_tab_manage_still_visible");
}

#[given("the 3D Model ribbon is docked on the left with Modify and Work Features buttons visible")]
fn compact_modify_compact_groups_on_left(world: &mut BddWorld) {
    step_op(
        world,
        "ribbon_docking",
        "compact_modify_compact_groups_on_left",
    );
}

#[given("no adjacent group panel is open")]
#[then("the command list closes")]
fn compact_modify_compact_group_closed(world: &mut BddWorld) {
    step_op(
        world,
        "ribbon_docking",
        "compact_modify_compact_group_closed",
    );
}

#[then("the Modify button is highlighted blue")]
#[then("Modify is highlighted blue")]
fn compact_modify_modify_is_blue(world: &mut BddWorld) {
    step_check(world, "ribbon_docking", "compact_modify_modify_is_blue");
}

#[then("Work Features is highlighted blue")]
fn compact_modify_work_features_is_blue(world: &mut BddWorld) {
    step_check(
        world,
        "ribbon_docking",
        "compact_modify_work_features_is_blue",
    );
}

#[then(
    "an adjacent command list opens with Hole, Slot, Fillet, Chamfer, Shell, and other Modify commands"
)]
fn compact_modify_floating_modify_commands(world: &mut BddWorld) {
    step_check(
        world,
        "ribbon_docking",
        "compact_modify_floating_modify_commands",
    );
}

#[then(
    "an adjacent panel lists Hole, Slot, Fillet, Chamfer, Shell, Draft, and other Modify commands"
)]
fn compact_modify_docked_modify_commands(world: &mut BddWorld) {
    step_check(
        world,
        "ribbon_docking",
        "compact_modify_docked_modify_commands",
    );
}

#[then("an adjacent panel lists Plane, Axis, Point, and UCS")]
fn compact_modify_docked_work_commands(world: &mut BddWorld) {
    step_check(
        world,
        "ribbon_docking",
        "compact_modify_docked_work_commands",
    );
}

#[then("the Work Features panel closes")]
fn compact_modify_modify_replaces_work_features(world: &mut BddWorld) {
    step_check(
        world,
        "ribbon_docking",
        "compact_modify_modify_replaces_work_features",
    );
}

#[when("the user selects a face in the viewport outside the command list")]
fn compact_modify_pick_around_command_pane(world: &mut BddWorld) {
    step_op(
        world,
        "ribbon_docking",
        "compact_modify_pick_around_command_pane",
    );
}

#[then("the face is highlighted with a one-face selection indicator")]
fn compact_modify_one_face_is_selected(world: &mut BddWorld) {
    step_check(
        world,
        "ribbon_docking",
        "compact_modify_one_face_is_selected",
    );
}

#[when("the user clicks empty workspace outside the part")]
fn compact_modify_click_empty_model_view(world: &mut BddWorld) {
    step_op(
        world,
        "ribbon_docking",
        "compact_modify_click_empty_model_view",
    );
}

#[then("the face selection clears")]
fn compact_modify_face_is_deselected(world: &mut BddWorld) {
    step_check(world, "ribbon_docking", "compact_modify_face_is_deselected");
}

#[given("a part, an assembly and a sheet-metal part are open in the MCAD Software")]
fn document_switch_three_documents(world: &mut BddWorld) {
    step_op(world, "ribbon_docking", "document_switch_three_documents");
}

#[given(
    "`fixtures/cad/blank-metric-part.opd`, `fixtures/cad/blank-metric-assembly.oad` and `fixtures/cad/ribbon-docking/native-sheet-metal.opd` are open in the MCAD Software"
)]
fn document_switch_three_saved_documents(world: &mut BddWorld) {
    step_op(
        world,
        "ribbon_docking",
        "document_switch_three_saved_documents",
    );
}

#[given("the part is active with the ribbon docked on the left")]
#[given("`blank-metric-part.opd` is active with the ribbon docked on the left")]
fn document_switch_part_docked_left(world: &mut BddWorld) {
    step_op(world, "ribbon_docking", "document_switch_part_docked_left");
}

#[when("I activate the assembly document")]
#[when("the user activates `blank-metric-assembly.oad`")]
fn document_switch_activate_assembly(world: &mut BddWorld) {
    step_op(world, "ribbon_docking", "document_switch_activate_assembly");
}

#[then("it displays assembly tabs and commands")]
#[then("assembly tabs and commands are displayed")]
fn document_switch_assembly_tabs(world: &mut BddWorld) {
    step_check(world, "ribbon_docking", "document_switch_assembly_tabs");
}

#[when("I activate the sheet-metal part")]
#[when("the user activates the sheet-metal part")]
#[when("the user activates `native-sheet-metal.opd`")]
fn document_switch_activate_sheet_metal(world: &mut BddWorld) {
    step_op(
        world,
        "ribbon_docking",
        "document_switch_activate_sheet_metal",
    );
}

#[then("it displays the Sheet Metal tab and its commands")]
#[then("the Sheet Metal tab and its commands are displayed")]
fn document_switch_sheet_metal_tabs(world: &mut BddWorld) {
    step_check(world, "ribbon_docking", "document_switch_sheet_metal_tabs");
}
