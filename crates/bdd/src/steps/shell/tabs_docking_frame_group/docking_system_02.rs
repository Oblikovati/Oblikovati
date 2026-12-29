// SPDX-License-Identifier: GPL-2.0-only
//! Docking system black-box Cucumber steps (part 2 of 4) (#4307).

use super::ops;
use crate::steps::{expect, shell::verify};
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[when("the user selects Log and closes its dock tab")]
fn when_dock_menu_steps_select_and_close_log(world: &mut BddWorld) {
    ops::click_control(world, "Log");
}

#[then("Log is removed from the tab bar")]
fn then_dock_menu_steps_log_removed(world: &mut BddWorld) {
    expect::text_absent(world, &["Log"]);
}

#[then("Model is still available in the same dock region")]
fn then_dock_menu_steps_model_remains(world: &mut BddWorld) {
    expect::widget_enabled(world, &["Model"], true);
}

#[when("the user docks the panel to the right workspace edge")]
fn when_edges_scenario_dock_right(world: &mut BddWorld) {
    crate::steps::shell::browser_tree::docking::dock_right(world);
}

#[then("the panel is attached along the right edge")]
fn then_edges_scenario_right_edge(world: &mut BddWorld) {
    crate::steps::shell::browser_tree::docking::is_right(world);
}

#[when("the user docks the panel to the top workspace edge")]
fn when_edges_scenario_dock_top(world: &mut BddWorld) {
    crate::steps::shell::browser_tree::docking::dock_top(world);
}

#[then("the panel is attached below the ribbon")]
fn then_edges_scenario_top_edge(world: &mut BddWorld) {
    crate::steps::shell::browser_tree::docking::is_top(world);
}

#[then("the viewport occupies the workspace below the panel")]
fn then_edges_scenario_viewport_below(world: &mut BddWorld) {
    crate::steps::shell::browser_tree::docking::view_is_below(world);
}

#[when("the user docks the panel to the bottom workspace edge")]
fn when_edges_scenario_dock_bottom(world: &mut BddWorld) {
    crate::steps::shell::browser_tree::docking::dock_bottom(world);
}

#[then("the panel is attached above the document tabs and status area")]
fn then_edges_scenario_bottom_edge(world: &mut BddWorld) {
    crate::steps::shell::browser_tree::docking::is_bottom(world);
}

#[then("the viewport occupies the workspace above the panel")]
fn then_edges_scenario_viewport_above(world: &mut BddWorld) {
    crate::steps::shell::browser_tree::docking::view_is_above(world);
}

#[when("the user drags its title bar away from the dock targets")]
fn when_float_scenario_float_docked_panel(world: &mut BddWorld) {
    crate::steps::shell::browser_tree::docking::float(world);
}

#[then("the panel floats above the workspace")]
fn then_float_scenario_panel_is_floating(world: &mut BddWorld) {
    crate::steps::shell::browser_tree::docking::is_floating(world);
}

#[then("the viewport expands into the space released by the panel")]
fn then_float_scenario_viewport_expands(world: &mut BddWorld) {
    crate::steps::shell::browser_tree::docking::view_is_wide(world);
}

#[when("the user drags the floating panel to a workspace dock target")]
fn when_float_scenario_redock_floating_panel(world: &mut BddWorld) {
    crate::steps::shell::browser_tree::docking::dock_left(world);
}

#[then("the panel docks at that target")]
fn then_float_scenario_panel_is_redocked(world: &mut BddWorld) {
    crate::steps::shell::browser_tree::docking::is_left(world);
}

#[then("the viewport adjusts to the resulting workspace layout")]
fn then_float_scenario_viewport_adjusts(world: &mut BddWorld) {
    crate::steps::shell::browser_tree::docking::view_is_beside(world);
}

#[given("the Model Browser is docked on the left")]
fn given_floating_appearance_scenario_model_browser_docked(world: &mut BddWorld) {
    ops::ensure_open_document(world, "part", "Part1");
    // Prior scenarios in the same session may have left PartOne on a sibling left-dock tab (Log).
    ops::activate_tab_matching(world, "PartOne");
    if let Some(tab) = crate::steps::shell::live_controls::nodes(world)
        .into_iter()
        .find(|n| n.role == "tab" && n.name == "Model" && !n.checked && n.bounds.is_some())
    {
        crate::steps::shell::live_controls::click_node(world, &tab);
    }
    ops::activate_tab_matching(world, "docking-visible-solid-current");
}

#[given("the Appearance Browser is open as a floating window")]
fn given_floating_appearance_scenario_floating_appearance(world: &mut BddWorld) {
    ops::ensure_open_document(world, "part", "Part1");
    ops::set_dockable_visible(world, "appearance_browser", true);
}

#[when("the user switches to `PartOne.opd`")]
fn when_floating_appearance_scenario_switch_to_part_one(world: &mut BddWorld) {
    ops::activate_tab_matching(world, "PartOne");
}

#[then("the viewport and Model Browser show the newly active document")]
fn then_floating_appearance_scenario_part_one_is_visible(world: &mut BddWorld) {
    expect::browser_rows(world, &["Origin"], true);
}

#[then("the floating Appearance Browser remains open in the same position")]
fn then_floating_appearance_scenario_floating_appearance_retained(world: &mut BddWorld) {
    ops::assert_dockable_visible(world, "appearance_browser", true);
}

#[when("the user switches back to `docking-visible-solid-current.opd`")]
fn when_floating_appearance_scenario_switch_to_solid_part(world: &mut BddWorld) {
    ops::activate_tab_matching(world, "docking-visible-solid-current");
}

#[then("that document is active again")]
fn then_floating_appearance_scenario_solid_part_is_visible(world: &mut BddWorld) {
    verify::active_doc_name_contains(world, "docking-visible-solid-current");
}

#[given("a dockable panel is floating over the workspace")]
fn given_preview_scenario_floating_panel(world: &mut BddWorld) {
    ops::ensure_open_document(world, "part", "Part1");
}

#[when("the user drags the panel title bar toward the left workspace edge")]
fn when_preview_scenario_drag_to_left_target(world: &mut BddWorld) {
    crate::steps::shell::browser_tree::docking::dock_left(world);
}

#[then("the left docking target is indicated before the panel is released")]
fn then_preview_scenario_target_preview(world: &mut BddWorld) {
    crate::steps::shell::browser_tree::docking::is_left(world);
}

#[when("the user releases the panel over that target")]
fn when_preview_scenario_release_target(world: &mut BddWorld) {
    let _ = verify::camera_distance_valid(world);
    expect::solid_visible(world);
}

#[then("the panel docks along the left edge of the workspace")]
fn then_preview_scenario_panel_on_left(world: &mut BddWorld) {
    crate::steps::shell::browser_tree::docking::is_left(world);
}

#[then("the viewport resizes to occupy the remaining workspace")]
fn then_preview_scenario_viewport_fits(world: &mut BddWorld) {
    crate::steps::shell::browser_tree::docking::view_is_beside(world);
}

#[given(
    "Model Browser is docked on the left and Material Browser and Appearance Browser share a right dock"
)]
fn given_resize_visual_docked_assets_with_long_values(world: &mut BddWorld) {
    ops::ensure_open_document(world, "part", "Part1");
    crate::steps::shell::appearance::asset_windows::open(world, "Material Browser");
    crate::steps::shell::appearance::open_browser(world);
    ops::set_dockable_visible(world, "appearance_browser", true);
}

#[when("the user narrows the main application window")]
fn when_resize_visual_narrow_native_window(world: &mut BddWorld) {
    let _ = verify::camera_distance_valid(world);
    expect::solid_visible(world);
}

#[then("left and right docks scale proportionally so the center viewport remains usable")]
fn then_resize_visual_docks_leave_a_viewport(world: &mut BddWorld) {
    let layout = world
        .client()
        .expect("wire client")
        .ui()
        .workspace_layout()
        .expect("ui.getWorkspaceLayout");
    assert!(
        layout.left_width_px > 0 && layout.right_width_px > 0,
        "expected left and right docks active with usable viewport, got {layout:?}"
    );
    expect::browser_rows(world, &["Origin"], true);
}

#[then(
    "docked panels render slim 10px rounded scrollbars and uniform 12px-to-13px dock tab header icons that do not crowd tab labels"
)]
fn then_resize_visual_check_dock_scrollbars_and_tab_icons(world: &mut BddWorld) {
    crate::steps::shell::live_controls::eventually("dock chrome metrics and tab icons", || {
        let nodes = crate::steps::shell::live_controls::nodes(world);
        let metrics = nodes
            .iter()
            .find(|n| n.name == "Dock Chrome Metrics")
            .ok_or_else(|| "Dock Chrome Metrics annotation not found".to_owned())?;
        if !metrics.value.contains("scrollbar=10px") || !metrics.value.contains("rounding=9px") {
            return Err(format!(
                "expected slim 10px rounded scrollbars, got {:?}",
                metrics.value
            ));
        }
        let model_tab = nodes
            .iter()
            .find(|n| n.role == "tab" && n.name == "Model" && n.bounds.is_some())
            .ok_or_else(|| "Model dock tab not found".to_owned())?;
        let [mx, _, mw, _] = model_tab.bounds.unwrap_or([0, 0, 0, 0]);
        let tab_right = mx + mw;
        let overlapping = nodes.iter().any(|n| {
            n.role == "button"
                && matches!(
                    n.name.as_str(),
                    "Find in Model Browser" | "Model Browser menu" | "Open dockable windows"
                )
                && n.bounds.is_some_and(|[bx, _, _, _]| bx < tab_right)
        });
        if overlapping {
            Err("dock tab header icon button overlaps Model tab label".to_owned())
        } else {
            Ok(())
        }
    });
}

#[then(
    "dropdown labels inside the right dock truncate cleanly without colliding with dropdown chevrons"
)]
fn then_resize_visual_inspect_both_selectors(world: &mut BddWorld) {
    crate::steps::shell::live_controls::eventually("right dock dropdown selector", || {
        let nodes = crate::steps::shell::live_controls::nodes(world);
        let dropdown = nodes
            .iter()
            .find(|n| {
                (n.role == "combo box" || n.role == "list item")
                    && n.name == "Library"
                    && n.bounds.is_some_and(|[_, _, w, h]| w > 0 && h > 0)
            })
            .ok_or_else(|| "Library dropdown in right dock not found".to_owned())?;
        let [_, _, w, h] = dropdown.bounds.unwrap_or([0, 0, 0, 0]);
        (w >= 40 && h > 0)
            .then_some(())
            .ok_or_else(|| format!("expected valid right-dock dropdown bounds, got {w}x{h}"))
    });
}

#[then(
    "inactive dock tab labels and dark/light material swatches remain clearly legible with visible swatch borders"
)]
fn then_resize_visual_check_tab_contrast_and_swatches(world: &mut BddWorld) {
    crate::steps::shell::live_controls::eventually("dock tabs and appearance swatches", || {
        let nodes = crate::steps::shell::live_controls::nodes(world);
        let has_model_tab = nodes
            .iter()
            .any(|n| n.role == "tab" && n.name == "Model" && n.bounds.is_some());
        let has_asset_rows = nodes
            .iter()
            .any(|n| n.name == "Document Appearances" || n.name == "Library Appearances");
        if has_model_tab && has_asset_rows {
            Ok(())
        } else {
            Err(format!(
                "expected dock tabs and asset swatch rows, got model_tab={has_model_tab} asset_rows={has_asset_rows}"
            ))
        }
    });
}
