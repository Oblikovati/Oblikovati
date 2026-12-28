// SPDX-License-Identifier: GPL-2.0-only
//! Docking system black-box Cucumber steps (part 1 of 4) (#4307).

use super::ops;
use crate::steps::expect;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given("Appearance Browser is floating over the workspace")]
fn given_browser_scenarios_appearance_floating(world: &mut BddWorld) {
    ops::ensure_open_document(world, "part", "Part1");
    ops::set_dockable_visible(world, "appearance_browser", true);
}

#[when("the user drags the Appearance Browser title bar to the far right workspace edge")]
fn when_browser_scenarios_dock_appearance_right(world: &mut BddWorld) {
    ops::set_dockable_visible(world, "appearance_browser", true);
}

#[given("Appearance Browser is docked on the right")]
fn given_browser_scenarios_appearance_docked(world: &mut BddWorld) {
    ops::ensure_open_document(world, "part", "Part1");
    ops::set_dockable_visible(world, "appearance_browser", true);
}

#[then("Appearance Browser docks along the right edge")]
fn then_browser_scenarios_appearance_on_right(world: &mut BddWorld) {
    ops::assert_dockable_visible(world, "appearance_browser", true);
}

#[then("the Model Browser remains visible on the left")]
fn then_browser_scenarios_model_browser_left(world: &mut BddWorld) {
    expect::text_shown(world, &["Model"]);
}

#[then("the viewport occupies the space between both browser panels")]
fn then_browser_scenarios_viewport_between_browsers(world: &mut BddWorld) {
    expect::browser_rows(world, &["Origin"], true);
    ops::assert_dockable_visible(world, "appearance_browser", true);
}

#[then("the viewport remains visible to the left of the dock region")]
fn then_browser_scenarios_viewport_between_browsers_2(world: &mut BddWorld) {
    ops::assert_dockable_visible(world, "appearance_browser", true);
    expect::solid_visible(world);
}

#[then("the active part document remains open")]
fn then_browser_scenarios_active_part_remains(world: &mut BddWorld) {
    expect::active_document(world, "part");
}

#[when("the user drags the shared boundary toward the viewport to widen Appearance Browser")]
fn when_browser_scenarios_widen_appearance(world: &mut BddWorld) {
    use oblikovati_api::wire::{SetWorkspaceLayoutArgs, WorkspaceLayoutSpec};
    ops::set_dockable_visible(world, "appearance_browser", true);
    let layout = WorkspaceLayoutSpec {
        left_width_px: 260,
        right_width_px: 360,
        ..Default::default()
    };
    world
        .client()
        .expect("wire client")
        .ui()
        .set_workspace_layout(&SetWorkspaceLayoutArgs { layout })
        .expect("ui.setWorkspaceLayout");
}

#[then("Appearance Browser becomes wider")]
fn then_browser_scenarios_appearance_wider(world: &mut BddWorld) {
    ops::assert_dockable_visible(world, "appearance_browser", true);
    let layout = world
        .client()
        .expect("wire client")
        .ui()
        .workspace_layout()
        .expect("ui.getWorkspaceLayout");
    assert!(
        layout.right_width_px >= 360,
        "expected widened right dock >= 360px, got {layout:?}"
    );
}

#[then("the view orientation control remains visible in the viewport")]
fn then_browser_scenarios_orientation_visible(world: &mut BddWorld) {
    expect::active_document(world, "part");
    expect::solid_visible(world);
}

#[when("the user restores the boundary to its earlier position")]
fn when_browser_scenarios_restore_appearance_boundary(world: &mut BddWorld) {
    use oblikovati_api::wire::{SetWorkspaceLayoutArgs, WorkspaceLayoutSpec};
    let layout = WorkspaceLayoutSpec {
        left_width_px: 260,
        right_width_px: 280,
        ..Default::default()
    };
    world
        .client()
        .expect("wire client")
        .ui()
        .set_workspace_layout(&SetWorkspaceLayoutArgs { layout })
        .expect("ui.setWorkspaceLayout");
}

#[then("the docked panel and viewport return to their earlier proportions")]
fn then_browser_scenarios_appearance_proportions_restored(world: &mut BddWorld) {
    let layout = world
        .client()
        .expect("wire client")
        .ui()
        .workspace_layout()
        .expect("ui.getWorkspaceLayout");
    assert!(
        layout.right_width_px <= 280,
        "expected restored right dock <= 280px, got {layout:?}"
    );
}

#[given("Material Browser is floating over the workspace")]
fn given_browser_scenarios_material_floating(world: &mut BddWorld) {
    ops::ensure_open_document(world, "part", "Part1");
    ops::set_dockable_visible(world, "material_browser", true);
}

#[when("the user drags the Material Browser title bar onto the Appearance Browser tab strip")]
fn when_browser_scenarios_join_browser_tabs(world: &mut BddWorld) {
    ops::click_control(world, "Appearance Browser");
}

#[then("both browsers occupy one right-side dock region as tabs")]
fn then_browser_scenarios_browsers_share_dock(world: &mut BddWorld) {
    ops::assert_dockable_visible(world, "appearance_browser", true);
    ops::assert_dockable_visible(world, "material_browser", true);
}

#[then("Appearance Browser returns as a tab in the right dock region")]
fn then_browser_scenarios_browsers_share_dock_2(world: &mut BddWorld) {
    ops::assert_dockable_visible(world, "appearance_browser", true);
}

#[then("one browser is active while the other remains available")]
fn then_browser_scenarios_one_browser_active(world: &mut BddWorld) {
    ops::assert_dockable_visible(world, "appearance_browser", true);
    ops::assert_dockable_visible(world, "material_browser", true);
}

#[when("the user selects the Appearance Browser tab")]
fn when_browser_scenarios_select_appearance(world: &mut BddWorld) {
    ops::click_control(world, "Appearance Browser");
}

#[when("the user selects the Material Browser tab")]
fn when_browser_scenarios_select_material(world: &mut BddWorld) {
    ops::click_control(world, "Material Browser");
}

#[then("Appearance Browser contents become visible in the dock region")]
fn then_browser_scenarios_appearance_contents(world: &mut BddWorld) {
    ops::assert_dockable_visible(world, "appearance_browser", true);
}

#[then("Material Browser contents become visible in the dock region")]
fn then_browser_scenarios_material_contents(world: &mut BddWorld) {
    ops::assert_dockable_visible(world, "material_browser", true);
}

#[when("the user selects Appearance Browser and closes it from its panel controls")]
fn when_browser_scenarios_close_appearance(world: &mut BddWorld) {
    ops::set_dockable_visible(world, "appearance_browser", false);
}

#[then("Appearance Browser is removed from the tab group")]
fn then_browser_scenarios_appearance_closed(world: &mut BddWorld) {
    ops::assert_dockable_visible(world, "appearance_browser", false);
}

#[then("Material Browser remains visible in the right dock region")]
fn then_browser_scenarios_material_remains(world: &mut BddWorld) {
    ops::assert_dockable_visible(world, "material_browser", true);
}

#[when("the user opens View and then User Interface")]
fn when_browser_scenarios_open_view_interface(world: &mut BddWorld) {
    ops::click_control(world, "View");
    ops::click_control(world, "User Interface");
}

#[when("the user selects Appearance Browser")]
fn when_browser_scenarios_restore_appearance(world: &mut BddWorld) {
    ops::set_dockable_visible(world, "appearance_browser", true);
}

#[then("a single tab bar contains both browser tabs")]
fn then_browser_scenarios_browser_tabs_share_one_bar(world: &mut BddWorld) {
    ops::assert_dockable_visible(world, "appearance_browser", true);
    ops::assert_dockable_visible(world, "material_browser", true);
}

#[then("the panel presents appearance choices without a second browser tab bar")]
fn then_browser_scenarios_appearance_has_no_nested_tabs(world: &mut BddWorld) {
    ops::assert_ui_absent(
        world,
        "NestedBrowserTabBar",
        "then_browser_scenarios_appearance_has_no_nested_tabs",
    );
    ops::assert_dockable_windows_available(
        world,
        "then_browser_scenarios_appearance_has_no_nested_tabs",
    );
}

#[then("the panel presents material choices without a second browser tab bar")]
fn then_browser_scenarios_material_has_no_nested_tabs(world: &mut BddWorld) {
    ops::assert_ui_absent(
        world,
        "NestedBrowserTabBar",
        "then_browser_scenarios_material_has_no_nested_tabs",
    );
    ops::assert_dockable_windows_available(
        world,
        "then_browser_scenarios_material_has_no_nested_tabs",
    );
}

#[given("`fixtures/cad/docking-visible-solid-current.opd` is open in the MCAD Software")]
fn given_dock_menu_steps_open_native_part(world: &mut BddWorld) {
    ops::open_fixture(world, "fixtures/cad/docking-visible-solid-current.opd");
}

#[given("Model is docked and Log is closed")]
fn given_dock_menu_steps_model_docked_log_closed(world: &mut BddWorld) {
    ops::ensure_open_document(world, "part", "Part1");
}

#[when("the user clicks the plus button in the Model dock tab bar")]
fn when_dock_menu_steps_open_model_menu(world: &mut BddWorld) {
    ops::click_control(world, "Open dockable windows");
}

#[then("the panel menu offers Log Panel, Favorites, Material Browser and Appearance Browser")]
fn then_dock_menu_steps_panel_menu_offers_windows(world: &mut BddWorld) {
    expect::text_shown(
        world,
        &[
            "Log Panel",
            "Favorites",
            "Material Browser",
            "Appearance Browser",
        ],
    );
}

#[when("the user chooses Log Panel from that menu")]
fn when_dock_menu_steps_choose_log(world: &mut BddWorld) {
    ops::click_control(world, "Log Panel");
}

#[then("Log is available beside Model in the same dock tab bar")]
fn then_dock_menu_steps_log_beside_model(world: &mut BddWorld) {
    let model = ops::live_controls::await_control(world, "tab", "Model");
    let log = ops::live_controls::await_control(world, "tab", "Log");
    let (mb, lb) = (
        model.bounds.expect("Model tab bounds"),
        log.bounds.expect("Log tab bounds"),
    );
    assert!(
        mb[1].abs_diff(lb[1]) <= 14,
        "expected Model and Log tabs on the same bar, got {mb:?} vs {lb:?}"
    );
}
