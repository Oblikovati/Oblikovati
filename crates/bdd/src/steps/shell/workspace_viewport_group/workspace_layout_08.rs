// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Application / Shell Cucumber steps for `workspace_layout_08` (#4307).

use super::common::*;
use crate::steps::expect;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[then("the ribbon tabs appear below the application controls")]
fn then_wireframe_ribbon_ribbon_tabs_below(_world: &mut BddWorld) {
    expect::not_implemented("the ribbon tabs appear below the application controls");
}

#[then("the active ribbon tab displays grouped commands below the tab row")]
fn then_wireframe_ribbon_active_panel_row(_world: &mut BddWorld) {
    expect::not_implemented("the active ribbon tab displays grouped commands below the tab row");
}

#[given("the quick access toolbar is configured to appear above the ribbon")]
fn given_wireframe_ribbon_quick_access_above(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_workspace_layout_valid(world);
}

#[given("the ribbon is docked at the top in its expanded Normal appearance")]
fn given_wireframe_ribbon_normal_expanded(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_workspace_layout_valid(world);
}

#[then("quick access remains in the top application bar alongside document context")]
fn then_wireframe_ribbon_application_bar_keeps_co(_world: &mut BddWorld) {
    expect::not_implemented(
        "quick access remains in the top application bar alongside document context",
    );
}

#[then("File appears at the leading edge of the ribbon tab row beneath that bar")]
#[then("the ribbon tabs share that row with File")]
fn then_wireframe_ribbon_file_starts_tab_row(
    _world: &mut BddWorld,
    step: &cucumber::gherkin::Step,
) {
    expect::not_implemented(&step.value);
}

#[then("the selected View tab is visually distinct from the other tabs")]
fn then_wireframe_ribbon_selected_tab_distinct(_world: &mut BddWorld) {
    expect::not_implemented("the selected View tab is visually distinct from the other tabs");
}

#[then("the View command panels occupy a separate row beneath the tabs")]
fn then_wireframe_ribbon_view_panels_below_tabs(_world: &mut BddWorld) {
    expect::not_implemented("the View command panels occupy a separate row beneath the tabs");
}

#[then("each visible panel title sits below its commands")]
fn then_wireframe_ribbon_panel_titles_below_comma(_world: &mut BddWorld) {
    expect::not_implemented("each visible panel title sits below its commands");
}

#[when("the user inspects the ribbon navigation row")]
fn when_wireframe_ribbon_inspect_navigation_row(world: &mut BddWorld) {
    click_control(world, "Model");
}

#[then("File and the command tabs share one row beneath the application bar")]
fn then_wireframe_ribbon_navigation_row_below_bar(_world: &mut BddWorld) {
    expect::not_implemented("File and the command tabs share one row beneath the application bar");
}

#[then("the Tools ribbon tab appears once in that row")]
#[then("no separate Tools menu appears before the ribbon tabs")]
fn then_wireframe_ribbon_one_tools_tab(_world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    expect::not_implemented(&step.value);
}

#[then("the active part remains displayed")]
fn then_wireframe_ribbon_active_part_remains(world: &mut BddWorld) {
    expect::active_document(world, "part");
}

#[given("the ribbon, model browser, viewport, document tabs and status area are visible")]
fn given_wireframe_spacing_regions_are_visible(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_workspace_layout_valid(world);
}

#[when("the user inspects the spacing between workspace regions and their controls")]
fn when_wireframe_spacing_inspect_spacing(world: &mut BddWorld) {
    click_control(world, "Model");
}

#[then("adjacent workspace regions share their intended borders without stray gutters")]
fn then_wireframe_spacing_regions_share_borders(world: &mut BddWorld) {
    assert_workspace_layout_valid(world);
    assert_regions_share_vertical_borders(world);
}

#[then("controls within each region use a consistent inset from that region's border")]
fn then_wireframe_spacing_controls_stay_inside_reg(world: &mut BddWorld) {
    assert_workspace_layout_valid(world);
    assert_controls_contained_within_regions(world);
}

#[then("the ribbon command groups use even spacing between neighboring groups")]
fn then_wireframe_spacing_command_groups_use_even(world: &mut BddWorld) {
    assert_workspace_layout_valid(world);
    assert_ribbon_controls_non_overlapping_gaps(world);
}

#[then("the browser, viewport, document tabs and status area align to their shared edges")]
fn then_wireframe_spacing_align_bottom_rows(world: &mut BddWorld) {
    assert_workspace_layout_valid(world);
    assert_chrome_bands_align_outer_edges(world);
}

#[then("no region has an unexplained extra margin or padding")]
fn then_wireframe_spacing_no_extra_shell_margin(world: &mut BddWorld) {
    assert_workspace_layout_valid(world);
    assert_no_extra_shell_outer_margin(world);
}

#[given("the ribbon and model browser are visible")]
fn given_wireframe_tabs_ribbon_and_browser_visib(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_workspace_layout_valid(world);
}

#[when("the user inspects the workspace layout")]
fn when_wireframe_tabs_inspect_layout(world: &mut BddWorld) {
    roundtrip_workspace_layout(world);
}

#[then("the document tab strip appears below the model browser and viewport")]
fn then_wireframe_tabs_strip_below_workspace(_world: &mut BddWorld) {
    expect::not_implemented("the document tab strip appears below the model browser and viewport");
}

#[then("the status area appears below the document tab strip")]
fn then_wireframe_tabs_status_below_strip(_world: &mut BddWorld) {
    expect::not_implemented("the status area appears below the document tab strip");
}

#[then("no document tab strip separates the ribbon from the viewport")]
fn then_wireframe_tabs_ribbon_does_not_meet_str(_world: &mut BddWorld) {
    expect::not_implemented("no document tab strip separates the ribbon from the viewport");
}

#[then("the active document remains visible in the viewport")]
fn then_wireframe_tabs_active_document_visible(_world: &mut BddWorld) {
    expect::not_implemented("the active document remains visible in the viewport");
}

#[given("the model browser is docked at the left")]
fn given_wireframe_tabs_model_browser_docked_lef(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_workspace_layout_valid(world);
}

#[given("the 3D Model ribbon is expanded at the top")]
fn given_wireframe_tabs_model_ribbon_expanded(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_workspace_layout_valid(world);
}

#[then("the ribbon shows tabs and grouped commands above the workspace")]
fn then_wireframe_tabs_grouped_ribbon_above_wor(_world: &mut BddWorld) {
    expect::not_implemented("the ribbon shows tabs and grouped commands above the workspace");
}

#[then("the model browser and viewport occupy the workspace below the ribbon")]
fn then_wireframe_tabs_workspace_below_ribbon(_world: &mut BddWorld) {
    expect::not_implemented("the model browser and viewport occupy the workspace below the ribbon");
}

#[then("the model browser shows the part hierarchy at the left")]
fn then_wireframe_tabs_model_hierarchy_visible(_world: &mut BddWorld) {
    expect::not_implemented("the model browser shows the part hierarchy at the left");
}

#[then("the viewport displays the part to the right of the browser")]
fn then_wireframe_tabs_viewport_right_of_browse(_world: &mut BddWorld) {
    expect::not_implemented("the viewport displays the part to the right of the browser");
}

#[then("the document tab strip shows Home and the active part below the workspace")]
fn then_wireframe_tabs_tabs_show_home_and_activ(_world: &mut BddWorld) {
    expect::not_implemented(
        "the document tab strip shows Home and the active part below the workspace",
    );
}

#[then("the status area is visible along the bottom")]
fn then_wireframe_tabs_status_at_bottom(_world: &mut BddWorld) {
    expect::not_implemented("the status area is visible along the bottom");
}

#[given("the model browser is docked at the left with its default width")]
fn given_wireframe_tabs_default_browser_left(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_workspace_layout_valid(world);
}

#[when("the user inspects the workspace proportions")]
#[when("the user inspects the workspace boundaries")]
#[when("the user inspects the bottom workspace rows")]
fn when_wireframe_tabs_inspect_workspace_bounda(world: &mut BddWorld) {
    click_control(world, "Model");
}

#[then("the model browser occupies about one quarter of the available workspace width")]
fn then_wireframe_tabs_browser_quarter_width(_world: &mut BddWorld) {
    expect::not_implemented(
        "the model browser occupies about one quarter of the available workspace width",
    );
}

#[then("the viewport occupies the remaining width beside the browser")]
#[then("the viewport begins at the browser's shared divider without an empty gutter")]
fn then_wireframe_tabs_viewport_shares_browser(
    _world: &mut BddWorld,
    step: &cucumber::gherkin::Step,
) {
    expect::not_implemented(&step.value);
}

#[then("the model browser begins at the left content edge directly below the ribbon")]
fn then_wireframe_tabs_browser_starts_at_ribbon(_world: &mut BddWorld) {
    expect::not_implemented(
        "the model browser begins at the left content edge directly below the ribbon",
    );
}

#[then("the viewport fills the remaining content width")]
fn then_wireframe_tabs_viewport_fills_width(_world: &mut BddWorld) {
    expect::not_implemented("the viewport fills the remaining content width");
}

#[then("the ribbon, browser, viewport and status area use aligned outer edges")]
fn then_wireframe_tabs_workspace_outer_edges(_world: &mut BddWorld) {
    expect::not_implemented(
        "the ribbon, browser, viewport and status area use aligned outer edges",
    );
}
