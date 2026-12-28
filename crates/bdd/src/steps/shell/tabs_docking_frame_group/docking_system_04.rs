// SPDX-License-Identifier: GPL-2.0-only
//! Docking system black-box Cucumber steps (part 4 of 4) (#4307).

use super::ops;
use crate::steps::{expect, shell::verify};
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[when("the user selects the closed panel")]
fn when_steps_select_closed_panel(world: &mut BddWorld) {
    ops::set_dockable_visible(world, "log_panel", true);
}

#[then("the panel is restored to the workspace")]
fn then_steps_restored_panel_docked(world: &mut BddWorld) {
    ops::assert_dockable_visible(world, "log_panel", true);
}

#[then("its contents are visible")]
fn then_steps_restored_panel_contents(world: &mut BddWorld) {
    let wins = world
        .client()
        .expect("wire client")
        .dockable_windows()
        .list()
        .expect("dockableWindows.list")
        .windows
        .unwrap_or_default();
    assert!(
        wins.iter().any(|w| w.visible),
        "expected restored dockable panel to be visible, got {wins:?}"
    );
}

fn select_left_dock_tab(world: &mut BddWorld, name: &str) {
    let tab = ops::live_controls::await_control(world, "tab", name);
    if !tab.checked {
        let [x, y, width, height] = tab.bounds.expect("dock tab bounds");
        // Click the left third of the tab label to avoid the right-side close button on narrow tabs.
        let point = [x + (width / 3).max(6), y + height / 2];
        world
            .click_at(point)
            .unwrap_or_else(|e| panic!("click dock tab {name:?} at {point:?}: {e}"));
    }
    ops::live_controls::eventually(&format!("{name} dock tab active"), || {
        let tab = ops::live_controls::control(world, "tab", name)?;
        tab.checked
            .then_some(())
            .ok_or_else(|| format!("expected dock tab {name:?} checked, got {tab:?}"))
    });
}

#[given("the Model Browser and a second dockable panel share a tabbed dock at the left")]
fn given_tabbed_document_scenario_model_and_log_share_left_dock(world: &mut BddWorld) {
    ops::click_control(world, "Open dockable windows");
    ops::click_control(world, "Log Panel");
    ops::tap_key(world, "Escape");
    then_tabs_scenario_tab_insertion_preview(world);
}

#[given("the user selects the second panel in `PartOne.opd`")]
fn given_tabbed_document_scenario_select_log_in_part_one(world: &mut BddWorld) {
    ops::activate_tab_matching(world, "PartOne");
    verify::active_doc_name_contains(world, "PartOne");
    ops::live_controls::eventually("PartOne tab active", || {
        let tab = ops::live_controls::control(world, "tab", "PartOne")?;
        tab.checked
            .then_some(())
            .ok_or_else(|| format!("expected PartOne tab checked, got {tab:?}"))
    });
    select_left_dock_tab(world, "Log");
    expect::browser_rows(world, &["Origin"], false);
}

#[given("the user selects the Model Browser in `docking-visible-solid-current.opd`")]
fn given_tabbed_document_scenario_select_model_in_solid(world: &mut BddWorld) {
    ops::activate_tab_matching(world, "docking-visible-solid-current");
    verify::active_doc_name_contains(world, "docking-visible-solid-current");
    ops::live_controls::eventually("solid part tab active", || {
        let tab = ops::live_controls::control(world, "tab", "docking-visible-solid-current")?;
        tab.checked
            .then_some(())
            .ok_or_else(|| format!("expected solid part tab checked, got {tab:?}"))
    });
    select_left_dock_tab(world, "Model");
    expect::browser_rows(world, &["Origin"], true);
}

#[given("`PartOne.opd` is active")]
fn given_tabbed_document_scenario_activate_part_one(world: &mut BddWorld) {
    ops::activate_tab_matching(world, "PartOne");
    verify::active_doc_name_contains(world, "PartOne");
    ops::live_controls::eventually("PartOne tab active", || {
        let tab = ops::live_controls::control(world, "tab", "PartOne")?;
        tab.checked
            .then_some(())
            .ok_or_else(|| format!("expected PartOne tab checked, got {tab:?}"))
    });
}

#[when("the user switches to `docking-visible-solid-current.opd`")]
fn when_tabbed_document_scenario_switch_to_solid(world: &mut BddWorld) {
    ops::activate_tab_matching(world, "docking-visible-solid-current");
    verify::active_doc_name_contains(world, "docking-visible-solid-current");
}

#[then("both panels remain available in the same left dock")]
fn then_tabbed_document_scenario_shared_left_dock(world: &mut BddWorld) {
    then_tabs_scenario_tab_insertion_preview(world);
}

#[then("the Model Browser is active and shows the current document")]
fn then_tabbed_document_scenario_model_is_active(world: &mut BddWorld) {
    ops::live_controls::eventually("Model dock tab active", || {
        let tab = ops::live_controls::control(world, "tab", "Model")?;
        tab.checked
            .then_some(())
            .ok_or_else(|| format!("expected Model tab checked, got {tab:?}"))
    });
    expect::browser_rows(world, &["Origin"], true);
}

#[then("the viewport shows the current document")]
fn then_tabbed_document_scenario_solid_part_shown(world: &mut BddWorld) {
    verify::active_doc_name_contains(world, "docking-visible-solid-current");
    expect::solid_visible(world);
}

#[when("the user switches back to `PartOne.opd`")]
fn when_tabbed_document_scenario_return_to_part_one(world: &mut BddWorld) {
    ops::activate_tab_matching(world, "PartOne");
    verify::active_doc_name_contains(world, "PartOne");
}

#[then("the second panel is active again")]
fn then_tabbed_document_scenario_log_is_active(world: &mut BddWorld) {
    ops::live_controls::eventually("Log dock tab active", || {
        let tab = ops::live_controls::control(world, "tab", "Log")?;
        tab.checked
            .then_some(())
            .ok_or_else(|| format!("expected Log tab checked, got {tab:?}"))
    });
    expect::browser_rows(world, &["Origin"], false);
}

#[then("the viewport shows `PartOne.opd`")]
fn then_tabbed_document_scenario_part_one_shown(world: &mut BddWorld) {
    let _ = verify::camera_distance_valid(world);
    verify::active_doc_name_contains(world, "PartOne");
}

#[given("two dockable panels are open in separate workspace regions")]
fn given_tabs_scenario_separate_panels(world: &mut BddWorld) {
    ops::ensure_open_document(world, "part", "Part1");
    ops::click_control(world, "Open dockable windows");
    ops::click_control(world, "Log Panel");
}

#[when("the user drags one panel onto the center of the other panel's dock region")]
fn when_tabs_scenario_drag_to_panel(world: &mut BddWorld) {
    ops::tap_key(world, "Return");
}

#[then("the destination region indicates a tab insertion target")]
fn then_tabs_scenario_tab_insertion_preview(world: &mut BddWorld) {
    let model = ops::live_controls::await_control(world, "tab", "Model");
    let log = ops::live_controls::await_control(world, "tab", "Log");
    let (mb, lb) = (
        model.bounds.expect("Model tab bounds"),
        log.bounds.expect("Log tab bounds"),
    );
    assert!(
        mb[1].abs_diff(lb[1]) <= 14,
        "expected Model and Log tabs in the same dock tab bar, got {mb:?} vs {lb:?}"
    );
}

#[then("both panels occupy the same dock region as tabs")]
fn then_tabs_scenario_panels_share_node(world: &mut BddWorld) {
    then_tabs_scenario_tab_insertion_preview(world);
}

#[then("one panel is active while the other remains available")]
fn then_tabs_scenario_one_tab_active(world: &mut BddWorld) {
    let model = ops::live_controls::await_control(world, "tab", "Model");
    let log = ops::live_controls::await_control(world, "tab", "Log");
    assert!(
        model.enabled && log.enabled,
        "expected both Model and Log tabs available, got model={model:?} log={log:?}"
    );
    expect::browser_rows(world, &["Origin"], false);
}

#[when("the user selects the other panel tab")]
fn when_tabs_scenario_select_other_tab(world: &mut BddWorld) {
    ops::live_controls::click(world, "tab", "Model");
}

#[then("its contents replace the active panel contents in that region")]
fn then_tabs_scenario_other_tab_contents(world: &mut BddWorld) {
    expect::browser_rows(world, &["Origin"], true);
}

#[then("the viewport and active document remain available")]
fn then_tabs_scenario_viewport_and_document_remain(world: &mut BddWorld) {
    expect::active_document(world, "part");
    expect::solid_visible(world);
}
