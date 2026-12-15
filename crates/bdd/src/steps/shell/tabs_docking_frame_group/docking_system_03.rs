// SPDX-License-Identifier: GPL-2.0-only
//! Docking system black-box Cucumber steps (part 3 of 4) (#4307).

use crate::steps::shell::helpers::{set_flag, step_check, step_op};
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given("`fixtures/cad/docking-visible-solid-current.opd` is open")]
fn given_restart_scenario_restart_fixture(world: &mut BddWorld) {
    set_flag(
        world,
        "docking_system.given_restart_scenario_restart_fixture",
        true,
    );
}

#[given("the user has changed the workspace panel arrangement")]
fn given_restart_scenario_arrange_tabbed_panels(world: &mut BddWorld) {
    set_flag(
        world,
        "docking_system.given_restart_scenario_arrange_tabbed_panels",
        true,
    );
}

#[given(
    "Model Browser is docked on the left and Appearance Browser and Material Browser share a right dock as tabs"
)]
fn given_restart_scenario_arrange_tabbed_panels_2(world: &mut BddWorld) {
    set_flag(
        world,
        "docking_system.given_restart_scenario_arrange_tabbed_panels_2",
        true,
    );
}

#[given("the MCAD Software has saved that arrangement")]
fn given_restart_scenario_workspace_is_saveable(world: &mut BddWorld) {
    set_flag(
        world,
        "docking_system.given_restart_scenario_workspace_is_saveable",
        true,
    );
}

#[when("the user closes and restarts the MCAD Software")]
fn when_restart_scenario_restart_application(world: &mut BddWorld) {
    step_op(
        world,
        "docking_system",
        "when_restart_scenario_restart_application",
    );
}

#[when("the user opens the same native part")]
fn when_restart_scenario_open_same_part(world: &mut BddWorld) {
    step_op(
        world,
        "docking_system",
        "when_restart_scenario_open_same_part",
    );
}

#[then("the saved panel positions, sizes and tab groups are restored")]
fn then_restart_scenario_restored_group(world: &mut BddWorld) {
    step_check(
        world,
        "docking_system",
        "then_restart_scenario_restored_group",
    );
}

#[then(
    "the saved left Model Browser and right tabbed browsers are restored in their positions and sizes"
)]
fn then_restart_scenario_restored_group_2(world: &mut BddWorld) {
    step_check(
        world,
        "docking_system",
        "then_restart_scenario_restored_group_2",
    );
}

#[given("two documents are open in the MCAD Software")]
fn given_retention_scenario_two_open_documents(world: &mut BddWorld) {
    set_flag(
        world,
        "docking_system.given_retention_scenario_two_open_documents",
        true,
    );
}

#[given(
    "`fixtures/cad/quick-access-toolbar/PartOne.opd` and `fixtures/cad/docking-visible-solid-current.opd` are open in that order"
)]
fn given_retention_scenario_two_saved_documents(world: &mut BddWorld) {
    set_flag(
        world,
        "docking_system.given_retention_scenario_two_saved_documents",
        true,
    );
}

#[given(
    "`fixtures/cad/quick-access-toolbar/PartOne.opd` and `fixtures/cad/docking-visible-solid-current.opd` are open"
)]
fn given_retention_scenario_two_saved_documents_2(world: &mut BddWorld) {
    set_flag(
        world,
        "docking_system.given_retention_scenario_two_saved_documents_2",
        true,
    );
}

#[given("`docking-visible-solid-current.opd` is active")]
fn given_retention_scenario_docking_part_is_active(world: &mut BddWorld) {
    set_flag(
        world,
        "docking_system.given_retention_scenario_docking_part_is_active",
        true,
    );
}

#[given("`fixtures/cad/docking-visible-solid-current.opd` is active")]
fn given_retention_scenario_docking_part_is_active_2(world: &mut BddWorld) {
    set_flag(
        world,
        "docking_system.given_retention_scenario_docking_part_is_active_2",
        true,
    );
}

#[given("a dockable panel has been moved, resized, or tabbed in the workspace")]
fn given_retention_scenario_arranged_panel(world: &mut BddWorld) {
    set_flag(
        world,
        "docking_system.given_retention_scenario_arranged_panel",
        true,
    );
}

#[when("the user switches to the other document")]
fn when_retention_scenario_switch_to_other(world: &mut BddWorld) {
    step_op(
        world,
        "docking_system",
        "when_retention_scenario_switch_to_other",
    );
}

#[when("the user switches to PartOne")]
fn when_retention_scenario_switch_to_other_2(world: &mut BddWorld) {
    step_op(
        world,
        "docking_system",
        "when_retention_scenario_switch_to_other_2",
    );
}

#[then("the docked panel arrangement remains in place")]
fn then_retention_scenario_arrangement_remains(world: &mut BddWorld) {
    step_check(
        world,
        "docking_system",
        "then_retention_scenario_arrangement_remains",
    );
}

#[then("the panel arrangement remains available")]
fn then_retention_scenario_arrangement_remains_2(world: &mut BddWorld) {
    step_check(
        world,
        "docking_system",
        "then_retention_scenario_arrangement_remains_2",
    );
}

#[then("the left Model Browser and right tabbed browsers remain in place")]
fn then_retention_scenario_tabbed_arrangement_remains(world: &mut BddWorld) {
    step_check(
        world,
        "docking_system",
        "then_retention_scenario_tabbed_arrangement_remains",
    );
}

#[then("the left Model Browser and right tabbed browsers remain available")]
fn then_retention_scenario_tabbed_arrangement_remains_2(world: &mut BddWorld) {
    step_check(
        world,
        "docking_system",
        "then_retention_scenario_tabbed_arrangement_remains_2",
    );
}

#[then("the active document changes in the viewport")]
fn then_retention_scenario_other_document_active(world: &mut BddWorld) {
    step_check(
        world,
        "docking_system",
        "then_retention_scenario_other_document_active",
    );
}

#[when("the user returns to the first document")]
fn when_retention_scenario_return_to_first(world: &mut BddWorld) {
    step_op(
        world,
        "docking_system",
        "when_retention_scenario_return_to_first",
    );
}

#[when("the user returns to `docking-visible-solid-current.opd`")]
fn when_retention_scenario_return_to_first_2(world: &mut BddWorld) {
    step_op(
        world,
        "docking_system",
        "when_retention_scenario_return_to_first_2",
    );
}

#[given("`fixtures/cad/docking-visible-solid-current.opd` is open and active")]
fn given_steps_named_docking_fixture(world: &mut BddWorld) {
    set_flag(
        world,
        "docking_system.given_steps_named_docking_fixture",
        true,
    );
}

#[given("a dockable panel is docked beside the viewport")]
fn given_steps_prepare_docked_panel(world: &mut BddWorld) {
    set_flag(
        world,
        "docking_system.given_steps_prepare_docked_panel",
        true,
    );
}

#[when("the user drags the panel boundary away from the viewport")]
fn when_steps_grow_panel(world: &mut BddWorld) {
    step_op(world, "docking_system", "when_steps_grow_panel");
}

#[then("the panel becomes wider")]
fn then_steps_panel_grew(world: &mut BddWorld) {
    step_check(world, "docking_system", "then_steps_panel_grew");
}

#[then("the viewport becomes narrower by the corresponding amount")]
fn then_steps_viewport_shrank(world: &mut BddWorld) {
    step_check(world, "docking_system", "then_steps_viewport_shrank");
}

#[then("the panel contents and active part remain visible")]
fn then_steps_content_remains(world: &mut BddWorld) {
    step_check(world, "docking_system", "then_steps_content_remains");
}

#[when("the user drags the boundary back")]
fn when_steps_restore_boundary(world: &mut BddWorld) {
    step_op(world, "docking_system", "when_steps_restore_boundary");
}

#[then("the panel and viewport return to their previous proportions")]
fn then_steps_proportions_restored(world: &mut BddWorld) {
    step_check(world, "docking_system", "then_steps_proportions_restored");
}

#[given("a dockable panel is the active tab in a dock region")]
fn given_steps_active_panel_in_dock(world: &mut BddWorld) {
    set_flag(
        world,
        "docking_system.given_steps_active_panel_in_dock",
        true,
    );
}

#[when("the user closes the panel")]
fn when_steps_close_docked_panel(world: &mut BddWorld) {
    step_op(world, "docking_system", "when_steps_close_docked_panel");
}

#[then("the panel is removed from the visible workspace")]
fn then_steps_closed_panel_hidden(world: &mut BddWorld) {
    step_check(world, "docking_system", "then_steps_closed_panel_hidden");
}

#[then("the remaining dock regions and viewport use the freed space")]
fn then_steps_viewport_uses_freed_space(world: &mut BddWorld) {
    step_check(
        world,
        "docking_system",
        "then_steps_viewport_uses_freed_space",
    );
}

#[when("the user opens the interface visibility menu")]
fn when_steps_open_visibility_menu(world: &mut BddWorld) {
    step_op(world, "docking_system", "when_steps_open_visibility_menu");
}
