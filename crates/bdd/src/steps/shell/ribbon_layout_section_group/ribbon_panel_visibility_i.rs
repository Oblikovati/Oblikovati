// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Application / Shell Cucumber steps for `ribbon-panel-visibility` part I (#4307).

use crate::{
    steps::shell::helpers::{step_check, step_op},
    world::BddWorld,
};
use cucumber::{given, then, when};

#[given("a part and the Home workspace are open in the MCAD Software")]
fn tools_selector_part_and_home(world: &mut BddWorld) {
    step_op(
        world,
        "ribbon_panel_visibility",
        "tools_selector_part_and_home",
    );
}

#[given(
    "`fixtures/cad/blank-metric-part.opd` is open and the Home workspace is available in the MCAD Software"
)]
fn tools_selector_saved_part_and_home(world: &mut BddWorld) {
    step_op(
        world,
        "ribbon_panel_visibility",
        "tools_selector_saved_part_and_home",
    );
}

#[given("the part is active with the full Tools ribbon visible")]
fn tools_selector_activate_tools(world: &mut BddWorld) {
    step_op(
        world,
        "ribbon_panel_visibility",
        "tools_selector_activate_tools",
    );
}

#[given("the Tools panel selector is open")]
#[when("the user opens the Tools panel selector")]
fn tools_selector_open_tools_selector(world: &mut BddWorld) {
    step_op(
        world,
        "ribbon_panel_visibility",
        "tools_selector_open_tools_selector",
    );
}

#[given("Measure, Material and Appearance, Options, Clipboard, Find and Team Web are checked")]
#[then("Measure, Material and Appearance, Options, Clipboard, Find and Team Web are checked")]
fn tools_selector_default_panels_checked(world: &mut BddWorld) {
    step_op(
        world,
        "ribbon_panel_visibility",
        "tools_selector_default_panels_checked",
    );
}

#[given("Tutorials is unchecked")]
fn tools_selector_tutorials_initially_unchecked(world: &mut BddWorld) {
    step_op(
        world,
        "ribbon_panel_visibility",
        "tools_selector_tutorials_initially_unchecked",
    );
}

#[when("the user selects the Home workspace tab")]
fn tools_selector_home_tab(world: &mut BddWorld) {
    step_op(world, "ribbon_panel_visibility", "tools_selector_home_tab");
}

#[then("Home is displayed and the part panel selector is no longer visible")]
fn tools_selector_home_without_selector(world: &mut BddWorld) {
    step_check(
        world,
        "ribbon_panel_visibility",
        "tools_selector_home_without_selector",
    );
}

#[then("the Tools ribbon is visible and the panel selector is closed")]
fn tools_selector_tools_without_selector(world: &mut BddWorld) {
    step_check(
        world,
        "ribbon_panel_visibility",
        "tools_selector_tools_without_selector",
    );
}

#[then("the part and Tools ribbon remain visible")]
fn tools_selector_tools_visible(world: &mut BddWorld) {
    step_check(
        world,
        "ribbon_panel_visibility",
        "tools_selector_tools_visible",
    );
}

#[when("the user clicks Customize in the Tools ribbon")]
fn tools_selector_click_customize(world: &mut BddWorld) {
    step_op(
        world,
        "ribbon_panel_visibility",
        "tools_selector_click_customize",
    );
}

#[then("the customization dialog opens on the Ribbon tab")]
fn tools_selector_customize_ribbon_tab(world: &mut BddWorld) {
    step_check(
        world,
        "ribbon_panel_visibility",
        "tools_selector_customize_ribbon_tab",
    );
}

#[then("the selected target is Part Tools")]
fn tools_selector_customize_tools_target(world: &mut BddWorld) {
    step_check(
        world,
        "ribbon_panel_visibility",
        "tools_selector_customize_tools_target",
    );
}

#[when("the user closes customization without making changes")]
fn tools_selector_close_customization(world: &mut BddWorld) {
    step_op(
        world,
        "ribbon_panel_visibility",
        "tools_selector_close_customization",
    );
}

#[then("the display policy menu opens with Minimize to Tabs selected")]
fn tools_selector_tabs_policy_checked(world: &mut BddWorld) {
    step_check(
        world,
        "ribbon_panel_visibility",
        "tools_selector_tabs_policy_checked",
    );
}

#[then("the display policy menu closes")]
fn tools_selector_display_policy_closed(world: &mut BddWorld) {
    step_check(
        world,
        "ribbon_panel_visibility",
        "tools_selector_display_policy_closed",
    );
}

#[then("the panel selector opens")]
fn tools_selector_selector_open(world: &mut BddWorld) {
    step_check(
        world,
        "ribbon_panel_visibility",
        "tools_selector_selector_open",
    );
}

#[when("the user closes the panel selector")]
fn tools_selector_close_selector(world: &mut BddWorld) {
    step_op(
        world,
        "ribbon_panel_visibility",
        "tools_selector_close_selector",
    );
}

#[when("the user clicks the Options panel title")]
fn tools_selector_click_options(world: &mut BddWorld) {
    step_op(
        world,
        "ribbon_panel_visibility",
        "tools_selector_click_options",
    );
}

#[then("the Options panel displays its additional commands")]
fn tools_selector_options_expansion(world: &mut BddWorld) {
    step_check(
        world,
        "ribbon_panel_visibility",
        "tools_selector_options_expansion",
    );
}
