// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Application / Shell Cucumber steps for `ribbon-docking` part B (#4307).

use super::common::*;
use crate::steps::expect;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[then("the sheet-metal part is active")]
fn document_switch_sheet_metal_active(_world: &mut BddWorld) {
    expect::not_implemented("the sheet-metal part is active");
}

#[then("the browser and viewport show the assembly")]
fn document_switch_shows_assembly(_world: &mut BddWorld) {
    expect::not_implemented("the browser and viewport show the assembly");
}

#[then("the browser and viewport show the sheet-metal part")]
fn document_switch_shows_sheet_metal(_world: &mut BddWorld) {
    expect::not_implemented("the browser and viewport show the sheet-metal part");
}

#[given("a part is active in the MCAD Software with the full 3D Model ribbon docked at the top")]
#[given("a part is active in the MCAD Software with the full 3D Model ribbon at the top")]
#[given("a part is active with the full 3D Model ribbon docked at the top")]
#[given("a part is active with the 3D Model ribbon docked at the top")]
#[given("a part is active and the 3D Model ribbon is docked at the top")]
fn expanded_title_part_with_top_ribbon(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_ribbon_populated(world);
}

#[when("the user right-clicks the lower Modify title")]
fn expanded_title_right_click_lower_title(world: &mut BddWorld) {
    right_click_control(world, "Ribbon");
}

#[when("the user right-clicks the lower Modify title and opens \"Docking Positions\"")]
#[when("the user opens Docking Positions from the expanded title")]
fn expanded_title_lower_title_docking_menu(world: &mut BddWorld) {
    right_click_control(world, "Docking Positions");
}

#[when("the user chooses Left from Docking Positions on its title")]
fn expanded_title_choose_left_from_expanded_modify(world: &mut BddWorld) {
    click_control(world, "Ribbon");
}

#[when("the user chooses the checked Top position from Docking Positions on its title")]
fn expanded_title_reselect_top_from_expanded_modify(world: &mut BddWorld) {
    click_control(world, "Ribbon");
}

#[when("the user chooses Undock Ribbon from its title context menu")]
fn expanded_title_undock_from_expanded_modify(world: &mut BddWorld) {
    click_control(world, "Ribbon");
}

#[when("the user opens Modify and clicks empty viewport space")]
fn expanded_title_show_modify_then_click_outside(world: &mut BddWorld) {
    click_control(world, "Ribbon");
}

#[given("a part is active with the 3D Model ribbon docked on the left")]
fn expanded_title_part_with_left_ribbon(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_ribbon_populated(world);
}

#[given("the Modify command area is open")]
fn expanded_title_modify_command_area_open(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_ribbon_populated(world);
}

#[when("the user selects Left")]
fn expanded_title_select_current_left(world: &mut BddWorld) {
    click_control(world, "Ribbon");
}

#[then("\"Top\" is checked and the Modify additional commands remain visible")]
fn expanded_title_top_checked_with_modify(_world: &mut BddWorld) {
    expect::not_implemented("\"Top\" is checked and the Modify additional commands remain visible");
}

#[when("the user selects the checked \"Top\" position")]
fn expanded_title_select_current_top(world: &mut BddWorld) {
    click_control(world, "Top");
}

#[then("the menus and Modify additional command area close")]
#[then("the menus and additional command area close")]
#[then("the menus and Modify command area close")]
fn expanded_title_menus_and_modify_close(_world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    expect::not_implemented(&step.value);
}

#[then("the full 3D Model ribbon remains docked at the top")]
#[then("the ribbon remains docked at the top")]
fn expanded_title_full_ribbon_at_top(_world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    expect::not_implemented(&step.value);
}

#[then("the 3D Model ribbon is docked vertically on the left")]
#[then("the ribbon tabs and command groups are arranged vertically on the left")]
fn expanded_title_model_on_left(_world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    expect::not_implemented(&step.value);
}

#[then("Modify is represented by a compact panel button")]
fn expanded_title_compact_modify(_world: &mut BddWorld) {
    expect::not_implemented("Modify is represented by a compact panel button");
}

#[when("the user opens \"Docking Positions\" from the left-docked ribbon context menu")]
#[when("the user opens Docking Positions from the left-docked ribbon")]
#[when("the user opens Docking Positions from the active ribbon tab")]
fn expanded_title_left_context_docking(world: &mut BddWorld) {
    click_control(world, "Docking Positions");
}

#[when("the user chooses Top from the docked ribbon tab menu")]
fn expanded_title_restore_from_docked_tab(world: &mut BddWorld) {
    click_control(world, "Ribbon");
}

#[when("the user chooses Top")]
fn expanded_title_choose_open_top(world: &mut BddWorld) {
    click_control(world, "Ribbon");
}

#[then("the full 3D Model ribbon returns to the top")]
#[then("the full ribbon returns to the top")]
fn expanded_title_model_returns_to_top(_world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    expect::not_implemented(&step.value);
}

#[then("the ribbon returns to the top with the additional command area closed")]
fn expanded_title_top_without_modify(_world: &mut BddWorld) {
    expect::not_implemented(
        "the ribbon returns to the top with the additional command area closed",
    );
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
    open_fixture(world, "fixtures/cad/planar-sketch-empty-xy.opd");
}

#[given("an existing sketch is being edited with the ribbon docked at the top")]
fn finish_sketch_edit_existing_top_docked_sketch(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_ribbon_populated(world);
}

#[when("the user docks the Sketch ribbon on the left")]
fn finish_sketch_dock_sketch_tab_left(world: &mut BddWorld) {
    click_control(world, "Ribbon");
}

#[then("the sketch tools appear in a vertical group column")]
fn finish_sketch_sketch_groups_stack(_world: &mut BddWorld) {
    expect::not_implemented("the sketch tools appear in a vertical group column");
}

#[then("Finish remains visible in the Exit group at the bottom")]
fn finish_sketch_finish_is_direct(_world: &mut BddWorld) {
    expect::not_implemented("Finish remains visible in the Exit group at the bottom");
}

#[then("sketch editing ends and the part model view returns")]
fn finish_sketch_returns_to_part(_world: &mut BddWorld) {
    expect::not_implemented("sketch editing ends and the part model view returns");
}

#[then("the 3D Model tab and groups are active")]
fn finish_sketch_left_model_groups_visible(_world: &mut BddWorld) {
    expect::not_implemented("the 3D Model tab and groups are active");
}

#[then("no sketch geometry has changed")]
fn finish_sketch_finish_keeps_sketch_geometry(_world: &mut BddWorld) {
    expect::not_implemented("no sketch geometry has changed");
}

#[given("the floating 3D Model ribbon shows Start 2D Sketch above the lower groups")]
fn floating_groups_floating_starts_with_sketch(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_ribbon_populated(world);
}

#[when("the user scrolls down in the floating ribbon group list")]
fn floating_groups_scroll_floating_groups(world: &mut BddWorld) {
    click_control(world, "Ribbon");
}
