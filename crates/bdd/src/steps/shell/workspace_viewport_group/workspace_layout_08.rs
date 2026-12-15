// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Application / Shell Cucumber steps for `workspace_layout_08` (#4307).

use crate::steps::shell::helpers::{step_check, step_op};
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[then("the ribbon tabs appear below the application controls")]
fn then_wireframe_ribbon_ribbon_tabs_below(world: &mut BddWorld) {
    step_check(
        world,
        "workspace_layout",
        "wireframe_ribbon.ribbon_tabs_below",
    );
}

#[then("the active ribbon tab displays grouped commands below the tab row")]
fn then_wireframe_ribbon_active_panel_row(world: &mut BddWorld) {
    step_check(
        world,
        "workspace_layout",
        "wireframe_ribbon.active_panel_row",
    );
}

#[given("the quick access toolbar is configured to appear above the ribbon")]
fn given_wireframe_ribbon_quick_access_above(world: &mut BddWorld) {
    step_op(
        world,
        "workspace_layout",
        "wireframe_ribbon.quick_access_above",
    );
}

#[given("the ribbon is docked at the top in its expanded Normal appearance")]
fn given_wireframe_ribbon_normal_expanded(world: &mut BddWorld) {
    step_op(
        world,
        "workspace_layout",
        "wireframe_ribbon.normal_expanded",
    );
}

#[then("quick access remains in the top application bar alongside document context")]
fn then_wireframe_ribbon_application_bar_keeps_co(world: &mut BddWorld) {
    step_check(
        world,
        "workspace_layout",
        "wireframe_ribbon.application_bar_keeps_context",
    );
}

#[then("File appears at the leading edge of the ribbon tab row beneath that bar")]
#[then("the ribbon tabs share that row with File")]
fn then_wireframe_ribbon_file_starts_tab_row(world: &mut BddWorld) {
    step_check(
        world,
        "workspace_layout",
        "wireframe_ribbon.file_starts_tab_row",
    );
}

#[then("the selected View tab is visually distinct from the other tabs")]
fn then_wireframe_ribbon_selected_tab_distinct(world: &mut BddWorld) {
    step_check(
        world,
        "workspace_layout",
        "wireframe_ribbon.selected_tab_distinct",
    );
}

#[then("the View command panels occupy a separate row beneath the tabs")]
fn then_wireframe_ribbon_view_panels_below_tabs(world: &mut BddWorld) {
    step_check(
        world,
        "workspace_layout",
        "wireframe_ribbon.view_panels_below_tabs",
    );
}

#[then("each visible panel title sits below its commands")]
fn then_wireframe_ribbon_panel_titles_below_comma(world: &mut BddWorld) {
    step_check(
        world,
        "workspace_layout",
        "wireframe_ribbon.panel_titles_below_commands",
    );
}

#[when("the user inspects the ribbon navigation row")]
fn when_wireframe_ribbon_inspect_navigation_row(world: &mut BddWorld) {
    step_op(
        world,
        "workspace_layout",
        "wireframe_ribbon.inspect_navigation_row",
    );
}

#[then("File and the command tabs share one row beneath the application bar")]
fn then_wireframe_ribbon_navigation_row_below_bar(world: &mut BddWorld) {
    step_check(
        world,
        "workspace_layout",
        "wireframe_ribbon.navigation_row_below_bar",
    );
}

#[then("the Tools ribbon tab appears once in that row")]
#[then("no separate Tools menu appears before the ribbon tabs")]
fn then_wireframe_ribbon_one_tools_tab(world: &mut BddWorld) {
    step_check(world, "workspace_layout", "wireframe_ribbon.one_tools_tab");
}

#[then("the active part remains displayed")]
fn then_wireframe_ribbon_active_part_remains(world: &mut BddWorld) {
    step_check(
        world,
        "workspace_layout",
        "wireframe_ribbon.active_part_remains",
    );
}

#[given("the ribbon, model browser, viewport, document tabs and status area are visible")]
fn given_wireframe_spacing_regions_are_visible(world: &mut BddWorld) {
    step_op(
        world,
        "workspace_layout",
        "wireframe_spacing.regions_are_visible",
    );
}

#[when("the user inspects the spacing between workspace regions and their controls")]
fn when_wireframe_spacing_inspect_spacing(world: &mut BddWorld) {
    step_op(
        world,
        "workspace_layout",
        "wireframe_spacing.inspect_spacing",
    );
}

#[then("adjacent workspace regions share their intended borders without stray gutters")]
fn then_wireframe_spacing_regions_share_borders(world: &mut BddWorld) {
    step_check(
        world,
        "workspace_layout",
        "wireframe_spacing.regions_share_borders",
    );
}

#[then("controls within each region use a consistent inset from that region's border")]
fn then_wireframe_spacing_controls_stay_inside_reg(world: &mut BddWorld) {
    step_check(
        world,
        "workspace_layout",
        "wireframe_spacing.controls_stay_inside_regions",
    );
}

#[then("the ribbon command groups use even spacing between neighboring groups")]
fn then_wireframe_spacing_command_groups_use_even(world: &mut BddWorld) {
    step_check(
        world,
        "workspace_layout",
        "wireframe_spacing.command_groups_use_even_spacing",
    );
}

#[then("the browser, viewport, document tabs and status area align to their shared edges")]
fn then_wireframe_spacing_align_bottom_rows(world: &mut BddWorld) {
    step_check(
        world,
        "workspace_layout",
        "wireframe_spacing.align_bottom_rows",
    );
}

#[then("no region has an unexplained extra margin or padding")]
fn then_wireframe_spacing_no_extra_shell_margin(world: &mut BddWorld) {
    step_check(
        world,
        "workspace_layout",
        "wireframe_spacing.no_extra_shell_margin",
    );
}

#[given("the ribbon and model browser are visible")]
fn given_wireframe_tabs_ribbon_and_browser_visib(world: &mut BddWorld) {
    step_op(
        world,
        "workspace_layout",
        "wireframe_tabs.ribbon_and_browser_visible",
    );
}

#[when("the user inspects the workspace layout")]
fn when_wireframe_tabs_inspect_layout(world: &mut BddWorld) {
    step_op(world, "workspace_layout", "wireframe_tabs.inspect_layout");
}

#[then("the document tab strip appears below the model browser and viewport")]
fn then_wireframe_tabs_strip_below_workspace(world: &mut BddWorld) {
    step_check(
        world,
        "workspace_layout",
        "wireframe_tabs.strip_below_workspace",
    );
}

#[then("the status area appears below the document tab strip")]
fn then_wireframe_tabs_status_below_strip(world: &mut BddWorld) {
    step_check(
        world,
        "workspace_layout",
        "wireframe_tabs.status_below_strip",
    );
}

#[then("no document tab strip separates the ribbon from the viewport")]
fn then_wireframe_tabs_ribbon_does_not_meet_str(world: &mut BddWorld) {
    step_check(
        world,
        "workspace_layout",
        "wireframe_tabs.ribbon_does_not_meet_strip",
    );
}

#[then("the active document remains visible in the viewport")]
fn then_wireframe_tabs_active_document_visible(world: &mut BddWorld) {
    step_check(
        world,
        "workspace_layout",
        "wireframe_tabs.active_document_visible",
    );
}

#[given("the model browser is docked at the left")]
fn given_wireframe_tabs_model_browser_docked_lef(world: &mut BddWorld) {
    step_op(
        world,
        "workspace_layout",
        "wireframe_tabs.model_browser_docked_left",
    );
}

#[given("the 3D Model ribbon is expanded at the top")]
fn given_wireframe_tabs_model_ribbon_expanded(world: &mut BddWorld) {
    step_op(
        world,
        "workspace_layout",
        "wireframe_tabs.model_ribbon_expanded",
    );
}

#[then("the ribbon shows tabs and grouped commands above the workspace")]
fn then_wireframe_tabs_grouped_ribbon_above_wor(world: &mut BddWorld) {
    step_check(
        world,
        "workspace_layout",
        "wireframe_tabs.grouped_ribbon_above_workspace",
    );
}

#[then("the model browser and viewport occupy the workspace below the ribbon")]
fn then_wireframe_tabs_workspace_below_ribbon(world: &mut BddWorld) {
    step_check(
        world,
        "workspace_layout",
        "wireframe_tabs.workspace_below_ribbon",
    );
}

#[then("the model browser shows the part hierarchy at the left")]
fn then_wireframe_tabs_model_hierarchy_visible(world: &mut BddWorld) {
    step_check(
        world,
        "workspace_layout",
        "wireframe_tabs.model_hierarchy_visible",
    );
}

#[then("the viewport displays the part to the right of the browser")]
fn then_wireframe_tabs_viewport_right_of_browse(world: &mut BddWorld) {
    step_check(
        world,
        "workspace_layout",
        "wireframe_tabs.viewport_right_of_browser",
    );
}

#[then("the document tab strip shows Home and the active part below the workspace")]
fn then_wireframe_tabs_tabs_show_home_and_activ(world: &mut BddWorld) {
    step_check(
        world,
        "workspace_layout",
        "wireframe_tabs.tabs_show_home_and_active",
    );
}

#[then("the status area is visible along the bottom")]
fn then_wireframe_tabs_status_at_bottom(world: &mut BddWorld) {
    step_check(world, "workspace_layout", "wireframe_tabs.status_at_bottom");
}

#[given("the model browser is docked at the left with its default width")]
fn given_wireframe_tabs_default_browser_left(world: &mut BddWorld) {
    step_op(
        world,
        "workspace_layout",
        "wireframe_tabs.default_browser_left",
    );
}

#[when("the user inspects the workspace proportions")]
#[when("the user inspects the workspace boundaries")]
#[when("the user inspects the bottom workspace rows")]
fn when_wireframe_tabs_inspect_workspace_bounda(world: &mut BddWorld) {
    step_op(
        world,
        "workspace_layout",
        "wireframe_tabs.inspect_workspace_boundaries",
    );
}

#[then("the model browser occupies about one quarter of the available workspace width")]
fn then_wireframe_tabs_browser_quarter_width(world: &mut BddWorld) {
    step_check(
        world,
        "workspace_layout",
        "wireframe_tabs.browser_quarter_width",
    );
}

#[then("the viewport occupies the remaining width beside the browser")]
#[then("the viewport begins at the browser's shared divider without an empty gutter")]
fn then_wireframe_tabs_viewport_shares_browser(world: &mut BddWorld) {
    step_check(
        world,
        "workspace_layout",
        "wireframe_tabs.viewport_shares_browser_edge",
    );
}

#[then("the model browser begins at the left content edge directly below the ribbon")]
fn then_wireframe_tabs_browser_starts_at_ribbon(world: &mut BddWorld) {
    step_check(
        world,
        "workspace_layout",
        "wireframe_tabs.browser_starts_at_ribbon_edge",
    );
}

#[then("the viewport fills the remaining content width")]
fn then_wireframe_tabs_viewport_fills_width(world: &mut BddWorld) {
    step_check(
        world,
        "workspace_layout",
        "wireframe_tabs.viewport_fills_width",
    );
}

#[then("the ribbon, browser, viewport and status area use aligned outer edges")]
fn then_wireframe_tabs_workspace_outer_edges(world: &mut BddWorld) {
    step_check(
        world,
        "workspace_layout",
        "wireframe_tabs.workspace_outer_edges",
    );
}
