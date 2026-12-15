// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Application / Shell Cucumber steps for `ribbon-docking` part B (#4307).

use crate::{
    steps::shell::helpers::{step_check, step_op},
    world::BddWorld,
};
use cucumber::{given, then, when};

#[then("the sheet-metal part is active")]
fn document_switch_sheet_metal_active(world: &mut BddWorld) {
    step_check(
        world,
        "ribbon_docking",
        "document_switch_sheet_metal_active",
    );
}

#[then("the browser and viewport show the assembly")]
fn document_switch_shows_assembly(world: &mut BddWorld) {
    step_check(world, "ribbon_docking", "document_switch_shows_assembly");
}

#[then("the browser and viewport show the sheet-metal part")]
fn document_switch_shows_sheet_metal(world: &mut BddWorld) {
    step_check(world, "ribbon_docking", "document_switch_shows_sheet_metal");
}

#[given("a part is active in the MCAD Software with the full 3D Model ribbon docked at the top")]
#[given("a part is active in the MCAD Software with the full 3D Model ribbon at the top")]
#[given("a part is active with the full 3D Model ribbon docked at the top")]
#[given("a part is active with the 3D Model ribbon docked at the top")]
#[given("a part is active and the 3D Model ribbon is docked at the top")]
fn expanded_title_part_with_top_ribbon(world: &mut BddWorld) {
    step_op(
        world,
        "ribbon_docking",
        "expanded_title_part_with_top_ribbon",
    );
}

#[when("the user right-clicks the lower Modify title")]
fn expanded_title_right_click_lower_title(world: &mut BddWorld) {
    step_op(
        world,
        "ribbon_docking",
        "expanded_title_right_click_lower_title",
    );
}

#[when("the user right-clicks the lower Modify title and opens \"Docking Positions\"")]
#[when("the user opens Docking Positions from the expanded title")]
fn expanded_title_lower_title_docking_menu(world: &mut BddWorld) {
    step_op(
        world,
        "ribbon_docking",
        "expanded_title_lower_title_docking_menu",
    );
}

#[when("the user chooses Left from Docking Positions on its title")]
fn expanded_title_choose_left_from_expanded_modify(world: &mut BddWorld) {
    step_op(
        world,
        "ribbon_docking",
        "expanded_title_choose_left_from_expanded_modify",
    );
}

#[when("the user chooses the checked Top position from Docking Positions on its title")]
fn expanded_title_reselect_top_from_expanded_modify(world: &mut BddWorld) {
    step_op(
        world,
        "ribbon_docking",
        "expanded_title_reselect_top_from_expanded_modify",
    );
}

#[when("the user chooses Undock Ribbon from its title context menu")]
fn expanded_title_undock_from_expanded_modify(world: &mut BddWorld) {
    step_op(
        world,
        "ribbon_docking",
        "expanded_title_undock_from_expanded_modify",
    );
}

#[when("the user opens Modify and clicks empty viewport space")]
fn expanded_title_show_modify_then_click_outside(world: &mut BddWorld) {
    step_op(
        world,
        "ribbon_docking",
        "expanded_title_show_modify_then_click_outside",
    );
}

#[given("a part is active with the 3D Model ribbon docked on the left")]
fn expanded_title_part_with_left_ribbon(world: &mut BddWorld) {
    step_op(
        world,
        "ribbon_docking",
        "expanded_title_part_with_left_ribbon",
    );
}

#[given("the Modify command area is open")]
fn expanded_title_modify_command_area_open(world: &mut BddWorld) {
    step_op(
        world,
        "ribbon_docking",
        "expanded_title_modify_command_area_open",
    );
}

#[when("the user selects Left")]
fn expanded_title_select_current_left(world: &mut BddWorld) {
    step_op(
        world,
        "ribbon_docking",
        "expanded_title_select_current_left",
    );
}

#[then("\"Top\" is checked and the Modify additional commands remain visible")]
fn expanded_title_top_checked_with_modify(world: &mut BddWorld) {
    step_check(
        world,
        "ribbon_docking",
        "expanded_title_top_checked_with_modify",
    );
}

#[when("the user selects the checked \"Top\" position")]
fn expanded_title_select_current_top(world: &mut BddWorld) {
    step_op(world, "ribbon_docking", "expanded_title_select_current_top");
}

#[then("the menus and Modify additional command area close")]
#[then("the menus and additional command area close")]
#[then("the menus and Modify command area close")]
fn expanded_title_menus_and_modify_close(world: &mut BddWorld) {
    step_check(
        world,
        "ribbon_docking",
        "expanded_title_menus_and_modify_close",
    );
}

#[then("the full 3D Model ribbon remains docked at the top")]
#[then("the ribbon remains docked at the top")]
fn expanded_title_full_ribbon_at_top(world: &mut BddWorld) {
    step_check(world, "ribbon_docking", "expanded_title_full_ribbon_at_top");
}

#[then("the 3D Model ribbon is docked vertically on the left")]
#[then("the ribbon tabs and command groups are arranged vertically on the left")]
fn expanded_title_model_on_left(world: &mut BddWorld) {
    step_check(world, "ribbon_docking", "expanded_title_model_on_left");
}

#[then("Modify is represented by a compact panel button")]
fn expanded_title_compact_modify(world: &mut BddWorld) {
    step_check(world, "ribbon_docking", "expanded_title_compact_modify");
}

#[when("the user opens \"Docking Positions\" from the left-docked ribbon context menu")]
#[when("the user opens Docking Positions from the left-docked ribbon")]
#[when("the user opens Docking Positions from the active ribbon tab")]
fn expanded_title_left_context_docking(world: &mut BddWorld) {
    step_op(
        world,
        "ribbon_docking",
        "expanded_title_left_context_docking",
    );
}

#[when("the user chooses Top from the docked ribbon tab menu")]
fn expanded_title_restore_from_docked_tab(world: &mut BddWorld) {
    step_op(
        world,
        "ribbon_docking",
        "expanded_title_restore_from_docked_tab",
    );
}

#[when("the user chooses Top")]
fn expanded_title_choose_open_top(world: &mut BddWorld) {
    step_op(world, "ribbon_docking", "expanded_title_choose_open_top");
}

#[then("the full 3D Model ribbon returns to the top")]
#[then("the full ribbon returns to the top")]
fn expanded_title_model_returns_to_top(world: &mut BddWorld) {
    step_check(
        world,
        "ribbon_docking",
        "expanded_title_model_returns_to_top",
    );
}

#[then("the ribbon returns to the top with the additional command area closed")]
fn expanded_title_top_without_modify(world: &mut BddWorld) {
    step_check(world, "ribbon_docking", "expanded_title_top_without_modify");
}

#[given(
    "`fixtures/cad/planar-sketch-empty-xy.opd` is open with `Sketch1` being edited and the ribbon docked at the top"
)]
#[given(
    "`fixtures/cad/planar-sketch-empty-xy.opd` is open with Sketch1 being edited in the MCAD Software"
)]
#[given(
    "`fixtures/cad/planar-sketch-empty-xy.opd` is open and active in the MCAD Software with Sketch1 being edited"
)]
fn finish_sketch_open_top_docked_sketch(world: &mut BddWorld) {
    step_op(
        world,
        "ribbon_docking",
        "finish_sketch_open_top_docked_sketch",
    );
}

#[given("an existing sketch is being edited with the ribbon docked at the top")]
fn finish_sketch_edit_existing_top_docked_sketch(world: &mut BddWorld) {
    step_op(
        world,
        "ribbon_docking",
        "finish_sketch_edit_existing_top_docked_sketch",
    );
}

#[when("the user docks the Sketch ribbon on the left")]
fn finish_sketch_dock_sketch_tab_left(world: &mut BddWorld) {
    step_op(
        world,
        "ribbon_docking",
        "finish_sketch_dock_sketch_tab_left",
    );
}

#[then("the sketch tools appear in a vertical group column")]
fn finish_sketch_sketch_groups_stack(world: &mut BddWorld) {
    step_check(world, "ribbon_docking", "finish_sketch_sketch_groups_stack");
}

#[then("Finish remains visible in the Exit group at the bottom")]
fn finish_sketch_finish_is_direct(world: &mut BddWorld) {
    step_check(world, "ribbon_docking", "finish_sketch_finish_is_direct");
}

#[then("sketch editing ends and the part model view returns")]
fn finish_sketch_returns_to_part(world: &mut BddWorld) {
    step_check(world, "ribbon_docking", "finish_sketch_returns_to_part");
}

#[then("the 3D Model tab and groups are active")]
fn finish_sketch_left_model_groups_visible(world: &mut BddWorld) {
    step_check(
        world,
        "ribbon_docking",
        "finish_sketch_left_model_groups_visible",
    );
}

#[then("no sketch geometry has changed")]
fn finish_sketch_finish_keeps_sketch_geometry(world: &mut BddWorld) {
    step_check(
        world,
        "ribbon_docking",
        "finish_sketch_finish_keeps_sketch_geometry",
    );
}

#[given("the floating 3D Model ribbon shows Start 2D Sketch above the lower groups")]
fn floating_groups_floating_starts_with_sketch(world: &mut BddWorld) {
    step_op(
        world,
        "ribbon_docking",
        "floating_groups_floating_starts_with_sketch",
    );
}

#[when("the user scrolls down in the floating ribbon group list")]
fn floating_groups_scroll_floating_groups(world: &mut BddWorld) {
    step_op(
        world,
        "ribbon_docking",
        "floating_groups_scroll_floating_groups",
    );
}
