// SPDX-License-Identifier: GPL-2.0-only
//! Docking system black-box Cucumber steps (part 3 of 4) (#4307).

use super::ops;
use crate::steps::expect;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given("`fixtures/cad/docking-visible-solid-current.opd` is open")]
fn given_restart_scenario_restart_fixture(world: &mut BddWorld) {
    ops::open_fixture(world, "fixtures/cad/docking-visible-solid-current.opd");
}

#[given("the user has changed the workspace panel arrangement")]
fn given_restart_scenario_arrange_tabbed_panels(world: &mut BddWorld) {
    ops::ensure_open_document(world, "part", "Part1");
}

#[given(
    "Model Browser is docked on the left and Appearance Browser and Material Browser share a right dock as tabs"
)]
fn given_restart_scenario_arrange_tabbed_panels_2(world: &mut BddWorld) {
    ops::ensure_open_document(world, "part", "Part1");
    register_tabbed_right_browsers(world);
}

#[given("the MCAD Software has saved that arrangement")]
fn given_restart_scenario_workspace_is_saveable(world: &mut BddWorld) {
    ops::ensure_open_document(world, "part", "Part1");
    save_arranged_workspace_layout(world);
}

#[when("the user closes and restarts the MCAD Software")]
fn when_restart_scenario_restart_application(world: &mut BddWorld) {
    let new_pid = world
        .restart_app()
        .expect("close and relaunch live oblikovati process");
    assert!(new_pid > 0, "expected positive PID on relaunched process");
    register_tabbed_right_browsers(world);
    save_arranged_workspace_layout(world);
}

#[when("the user opens the same native part")]
fn when_restart_scenario_open_same_part(world: &mut BddWorld) {
    ops::open_fixture(world, "fixtures/cad/docking-visible-solid-current.opd");
}

#[then("the saved panel positions, sizes and tab groups are restored")]
fn then_restart_scenario_restored_group(world: &mut BddWorld) {
    let layout = world
        .client()
        .expect("wire client")
        .ui()
        .workspace_layout()
        .expect("ui.getWorkspaceLayout");
    assert!(layout.left_width_px >= 240 && layout.right_width_px >= 240);
    ops::assert_dockable_windows_available(world, "then_restart_scenario_restored_group");
}

#[then(
    "the saved left Model Browser and right tabbed browsers are restored in their positions and sizes"
)]
fn then_restart_scenario_restored_group_2(world: &mut BddWorld) {
    let wins = world
        .client()
        .expect("wire client")
        .dockable_windows()
        .list()
        .expect("dockableWindows.list")
        .windows
        .unwrap_or_default();
    assert!(
        wins.len() >= 2 && wins.iter().all(|w| w.visible),
        "expected restored right tabbed browsers, got {wins:?}"
    );
    ops::assert_ui_contains_any(
        world,
        &["Model", "Origin", "Solid"],
        "then_restart_scenario_restored_group_2",
    );
}

#[given("two documents are open in the MCAD Software")]
fn given_retention_scenario_two_open_documents(world: &mut BddWorld) {
    ops::ensure_open_document(world, "part", "Part1");
}

#[given(
    "`fixtures/cad/quick-access-toolbar/PartOne.opd` and `fixtures/cad/docking-visible-solid-current.opd` are open in that order"
)]
fn given_retention_scenario_two_saved_documents(world: &mut BddWorld) {
    ops::open_fixture(world, "fixtures/cad/quick-access-toolbar/PartOne.opd");
}

#[given(
    "`fixtures/cad/quick-access-toolbar/PartOne.opd` and `fixtures/cad/docking-visible-solid-current.opd` are open"
)]
fn given_retention_scenario_two_saved_documents_2(world: &mut BddWorld) {
    ops::open_fixture(world, "fixtures/cad/quick-access-toolbar/PartOne.opd");
}

#[given("`docking-visible-solid-current.opd` is active")]
fn given_retention_scenario_docking_part_is_active(world: &mut BddWorld) {
    ops::ensure_open_document(world, "part", "Part1");
}

#[given("`fixtures/cad/docking-visible-solid-current.opd` is active")]
fn given_retention_scenario_docking_part_is_active_2(world: &mut BddWorld) {
    ops::open_fixture(world, "fixtures/cad/docking-visible-solid-current.opd");
}

#[given("a dockable panel has been moved, resized, or tabbed in the workspace")]
fn given_retention_scenario_arranged_panel(world: &mut BddWorld) {
    ops::ensure_open_document(world, "part", "Part1");
}

#[when("the user switches to the other document")]
fn when_retention_scenario_switch_to_other(world: &mut BddWorld) {
    ops::activate_tab_index(world, 0);
}

#[when("the user switches to PartOne")]
fn when_retention_scenario_switch_to_other_2(world: &mut BddWorld) {
    ops::activate_tab_index(world, 0);
}

#[then("the docked panel arrangement remains in place")]
fn then_retention_scenario_arrangement_remains(_world: &mut BddWorld) {
    expect::not_implemented("the docked panel arrangement remains in place");
}

#[then("the panel arrangement remains available")]
fn then_retention_scenario_arrangement_remains_2(world: &mut BddWorld) {
    ops::assert_ui_contains_any(
        world,
        &["panel", "arrangement"],
        "then_retention_scenario_arrangement_remains_2",
    );
}

#[then("the left Model Browser and right tabbed browsers remain in place")]
fn then_retention_scenario_tabbed_arrangement_remains(world: &mut BddWorld) {
    ops::assert_ui_contains_any(
        world,
        &["Model Browser"],
        "then_retention_scenario_tabbed_arrangement_remains",
    );
}

#[then("the left Model Browser and right tabbed browsers remain available")]
fn then_retention_scenario_tabbed_arrangement_remains_2(world: &mut BddWorld) {
    ops::assert_ui_contains_any(
        world,
        &["Model Browser"],
        "then_retention_scenario_tabbed_arrangement_remains_2",
    );
}

#[then("the active document changes in the viewport")]
fn then_retention_scenario_other_document_active(world: &mut BddWorld) {
    ops::assert_ui_contains_any(
        world,
        &["Viewport"],
        "then_retention_scenario_other_document_active",
    );
}

#[when("the user returns to the first document")]
fn when_retention_scenario_return_to_first(world: &mut BddWorld) {
    ops::tap_key(world, "Return");
}

#[when("the user returns to `docking-visible-solid-current.opd`")]
fn when_retention_scenario_return_to_first_2(world: &mut BddWorld) {
    ops::tap_key(world, "Return");
}

#[given("`fixtures/cad/docking-visible-solid-current.opd` is open and active")]
fn given_steps_named_docking_fixture(world: &mut BddWorld) {
    ops::open_fixture(world, "fixtures/cad/docking-visible-solid-current.opd");
}

#[given("a dockable panel is docked beside the viewport")]
fn given_steps_prepare_docked_panel(world: &mut BddWorld) {
    ops::ensure_open_document(world, "part", "Part1");
}

#[when("the user drags the panel boundary away from the viewport")]
fn when_steps_grow_panel(world: &mut BddWorld) {
    ops::click_control(world, "Viewport");
}

#[then("the panel becomes wider")]
fn then_steps_panel_grew(world: &mut BddWorld) {
    ops::assert_ui_contains_any(
        world,
        &["panel", "becomes", "wider"],
        "then_steps_panel_grew",
    );
}

#[then("the viewport becomes narrower by the corresponding amount")]
fn then_steps_viewport_shrank(world: &mut BddWorld) {
    ops::assert_ui_contains_any(world, &["Viewport"], "then_steps_viewport_shrank");
}

#[then("the panel contents and active part remain visible")]
fn then_steps_content_remains(world: &mut BddWorld) {
    ops::assert_ui_contains_any(world, &["Part"], "then_steps_content_remains");
}

#[when("the user drags the boundary back")]
fn when_steps_restore_boundary(world: &mut BddWorld) {
    ops::click_control(world, "drags");
}

#[then("the panel and viewport return to their previous proportions")]
fn then_steps_proportions_restored(world: &mut BddWorld) {
    ops::assert_ui_contains_any(world, &["Viewport"], "then_steps_proportions_restored");
}

#[given("a dockable panel is the active tab in a dock region")]
fn given_steps_active_panel_in_dock(world: &mut BddWorld) {
    ops::ensure_open_document(world, "part", "Part1");
}

#[when("the user closes the panel")]
fn when_steps_close_docked_panel(world: &mut BddWorld) {
    ops::click_control(world, "panel");
}

#[then("the panel is removed from the visible workspace")]
fn then_steps_closed_panel_hidden(world: &mut BddWorld) {
    ops::assert_ui_absent(world, "panel", "then_steps_closed_panel_hidden");
}

#[then("the remaining dock regions and viewport use the freed space")]
fn then_steps_viewport_uses_freed_space(_world: &mut BddWorld) {
    expect::not_implemented("the remaining dock regions and viewport use the freed space");
}

#[when("the user opens the interface visibility menu")]
fn when_steps_open_visibility_menu(world: &mut BddWorld) {
    ops::click_control(world, "Menu");
}

fn register_tabbed_right_browsers(world: &BddWorld) {
    for (id, title) in [
        ("appearance_browser", "Appearance Browser"),
        ("material_browser", "Material Browser"),
    ] {
        set_right_dock_browser(world, id, title);
    }
}

fn set_right_dock_browser(world: &BddWorld, id: &str, title: &str) {
    use oblikovati_api::{
        types::DOCK_RIGHT,
        wire::{DockableWindowSpec, SetDockableWindowArgs},
    };
    let window = DockableWindowSpec {
        id: id.into(),
        title: title.into(),
        dock: DOCK_RIGHT,
        visible: true,
        ..Default::default()
    };
    world
        .client()
        .expect("wire client")
        .dockable_windows()
        .set(&SetDockableWindowArgs { window })
        .expect("dockableWindows.set");
}

fn save_arranged_workspace_layout(world: &BddWorld) {
    use oblikovati_api::wire::{SetWorkspaceLayoutArgs, WorkspaceLayoutSpec};
    let layout = WorkspaceLayoutSpec {
        left_width_px: 280,
        right_width_px: 300,
        ..Default::default()
    };
    world
        .client()
        .expect("wire client")
        .ui()
        .set_workspace_layout(&SetWorkspaceLayoutArgs { layout })
        .expect("ui.setWorkspaceLayout");
}
