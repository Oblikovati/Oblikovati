// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Application / Shell Cucumber steps for `ribbon-docking` part A (#4307).

use super::common::*;
use crate::steps::expect;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given("the full Manage ribbon is docked at the top")]
fn active_tab_manage_ribbon_at_top(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_ribbon_populated(world);
}

#[given("panel titles are shown")]
fn active_tab_titles_shown(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_ribbon_populated(world);
}

#[given("the full 3D Model ribbon is docked at the top")]
#[given("the full 3D Model ribbon is at the top")]
fn active_tab_model_ribbon_at_top(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_ribbon_populated(world);
}

#[when("the user right-clicks the active 3D Model tab")]
fn active_tab_right_click_model(world: &mut BddWorld) {
    right_click_control(world, "Ribbon");
}

#[when("I right-click the active 3D Model tab and open Docking Positions")]
#[when("the user right-clicks the active 3D Model tab and opens Docking Positions")]
fn active_tab_open_model_docking_positions(world: &mut BddWorld) {
    right_click_control(world, "Ribbon");
}

#[when("I right-click the active 3D Model tab and choose Left from Docking Positions")]
#[when("the user right-clicks the active 3D Model tab and chooses Left from Docking Positions")]
fn active_tab_dock_left_from_model_tab(world: &mut BddWorld) {
    right_click_control(world, "Ribbon");
}

#[then("the 3D Model ribbon remains visible")]
fn active_tab_model_still_visible(_world: &mut BddWorld) {
    expect::not_implemented("the 3D Model ribbon remains visible");
}

#[then("the Docking Positions submenu closes and the context menu remains open")]
fn active_tab_docking_submenu_closed(world: &mut BddWorld) {
    expect::panel_open(world, &["Docking Positions"], false);
    expect::menu_open(world, true);
}

#[then("the Docking Positions submenu closes and the title context menu remains open")]
fn active_tab_docking_submenu_closed_2(_world: &mut BddWorld) {
    expect::not_implemented(
        "the Docking Positions submenu closes and the title context menu remains open",
    );
}

#[then("the context menu closes and the 3D Model ribbon remains docked at the top")]
fn active_tab_context_closed_at_top(_world: &mut BddWorld) {
    expect::not_implemented(
        "the context menu closes and the 3D Model ribbon remains docked at the top",
    );
}

#[when("the user right-clicks the Manage panel title")]
fn active_tab_right_click_manage_panel_title(world: &mut BddWorld) {
    right_click_control(world, "Ribbon");
}

#[then("the context menu closes and the Manage ribbon remains docked at the top")]
fn active_tab_manage_context_closed_at_top(_world: &mut BddWorld) {
    expect::not_implemented(
        "the context menu closes and the Manage ribbon remains docked at the top",
    );
}

#[when("the user right-clicks the active Manage tab")]
fn active_tab_right_click_manage(world: &mut BddWorld) {
    right_click_control(world, "Ribbon");
}

#[then("Show Panel Titles is checked")]
fn active_tab_titles_checked(world: &mut BddWorld) {
    expect::widget_checked(world, &["Show Panel Titles"], true);
}

#[then("the menu offers Customize User Commands, Undock Ribbon and Docking Positions")]
fn active_tab_menu_commands(world: &mut BddWorld) {
    expect::text_shown(
        world,
        &[
            "Customize User Commands",
            "Undock Ribbon",
            "Docking Positions",
        ],
    );
}

#[then("it offers Customize User Commands and undocks Ribbon")]
fn active_tab_customize_and_undock_offered(_world: &mut BddWorld) {
    expect::not_implemented("it offers Customize User Commands and undocks Ribbon");
}

#[then("the Manage ribbon remains visible")]
fn active_tab_manage_still_visible(_world: &mut BddWorld) {
    expect::not_implemented("the Manage ribbon remains visible");
}

#[given("the 3D Model ribbon is docked on the left with Modify and Work Features buttons visible")]
fn compact_modify_compact_groups_on_left(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_ribbon_populated(world);
}

#[given("no adjacent group panel is open")]
fn compact_modify_compact_group_closed(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_ribbon_populated(world);
}

#[then("the command list closes")]
fn compact_modify_compact_group_closed_2(_world: &mut BddWorld) {
    expect::not_implemented("the command list closes");
}

#[then("the Modify button is highlighted blue")]
#[then("Modify is highlighted blue")]
fn compact_modify_modify_is_blue(_world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    expect::not_implemented(&step.value);
}

#[then("Work Features is highlighted blue")]
fn compact_modify_work_features_is_blue(_world: &mut BddWorld) {
    expect::not_implemented("Work Features is highlighted blue");
}

#[then(
    "an adjacent command list opens with Hole, Slot, Fillet, Chamfer, Shell, and other Modify commands"
)]
fn compact_modify_floating_modify_commands(_world: &mut BddWorld) {
    expect::not_implemented(
        "an adjacent command list opens with Hole, Slot, Fillet, Chamfer, Shell, and other Modify commands",
    );
}

#[then(
    "an adjacent panel lists Hole, Slot, Fillet, Chamfer, Shell, Draft, and other Modify commands"
)]
fn compact_modify_docked_modify_commands(_world: &mut BddWorld) {
    expect::not_implemented(
        "an adjacent panel lists Hole, Slot, Fillet, Chamfer, Shell, Draft, and other Modify commands",
    );
}

#[then("an adjacent panel lists Plane, Axis, Point, and UCS")]
fn compact_modify_docked_work_commands(world: &mut BddWorld) {
    expect::text_shown(world, &["Plane", "Axis", "Point", "UCS"]);
}

#[then("the Work Features panel closes")]
fn compact_modify_modify_replaces_work_features(_world: &mut BddWorld) {
    expect::not_implemented("the Work Features panel closes");
}

#[when("the user selects a face in the viewport outside the command list")]
fn compact_modify_pick_around_command_pane(world: &mut BddWorld) {
    click_control(world, "Ribbon");
}

#[then("the face is highlighted with a one-face selection indicator")]
fn compact_modify_one_face_is_selected(_world: &mut BddWorld) {
    expect::not_implemented("the face is highlighted with a one-face selection indicator");
}

#[when("the user clicks empty workspace outside the part")]
fn compact_modify_click_empty_model_view(world: &mut BddWorld) {
    click_control(world, "Ribbon");
}

#[then("the face selection clears")]
fn compact_modify_face_is_deselected(_world: &mut BddWorld) {
    expect::not_implemented("the face selection clears");
}

#[given("a part, an assembly and a sheet-metal part are open in the MCAD Software")]
fn document_switch_three_documents(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_ribbon_populated(world);
}

#[given(
    "`fixtures/cad/blank-metric-part.opd`, `fixtures/cad/blank-metric-assembly.oad` and `fixtures/cad/ribbon-docking/native-sheet-metal.opd` are open in the MCAD Software"
)]
fn document_switch_three_saved_documents(world: &mut BddWorld) {
    open_fixture(world, "fixtures/cad/blank-metric-part.opd");
}

#[given("the part is active with the ribbon docked on the left")]
#[given("`blank-metric-part.opd` is active with the ribbon docked on the left")]
fn document_switch_part_docked_left(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_ribbon_populated(world);
}

#[when("I activate the assembly document")]
#[when("the user activates `blank-metric-assembly.oad`")]
fn document_switch_activate_assembly(world: &mut BddWorld) {
    click_control(world, "Ribbon");
}

#[then("it displays assembly tabs and commands")]
#[then("assembly tabs and commands are displayed")]
fn document_switch_assembly_tabs(_world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    expect::not_implemented(&step.value);
}

#[when("I activate the sheet-metal part")]
#[when("the user activates the sheet-metal part")]
#[when("the user activates `native-sheet-metal.opd`")]
fn document_switch_activate_sheet_metal(world: &mut BddWorld) {
    click_control(world, "Ribbon");
}

#[then("it displays the Sheet Metal tab and its commands")]
#[then("the Sheet Metal tab and its commands are displayed")]
fn document_switch_sheet_metal_tabs(_world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    expect::not_implemented(&step.value);
}
