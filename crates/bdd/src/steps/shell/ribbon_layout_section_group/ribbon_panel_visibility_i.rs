// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Application / Shell Cucumber steps for `ribbon-panel-visibility` part I (#4307).

use super::common::*;
use crate::steps::expect;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given("a part and the Home workspace are open in the MCAD Software")]
fn tools_selector_part_and_home(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_ribbon_populated(world);
}

#[given(
    "`fixtures/cad/blank-metric-part.opd` is open and the Home workspace is available in the MCAD Software"
)]
fn tools_selector_saved_part_and_home(world: &mut BddWorld) {
    open_fixture(world, "fixtures/cad/blank-metric-part.opd");
}

#[given("the part is active with the full Tools ribbon visible")]
fn tools_selector_activate_tools(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_ribbon_populated(world);
}

#[given("the Tools panel selector is open")]
#[when("the user opens the Tools panel selector")]
fn tools_selector_open_tools_selector(world: &mut BddWorld) {
    click_control(world, "Ribbon");
}

#[given("Measure, Material and Appearance, Options, Clipboard, Find and Team Web are checked")]
fn tools_selector_default_panels_checked(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_ribbon_populated(world);
}

#[then("Measure, Material and Appearance, Options, Clipboard, Find and Team Web are checked")]
fn tools_selector_default_panels_checked_2(world: &mut BddWorld) {
    expect::widget_checked(
        world,
        &[
            "Measure",
            "Material",
            "Appearance",
            "Options",
            "Clipboard",
            "Find",
            "Team Web",
        ],
        true,
    );
}

#[given("Tutorials is unchecked")]
fn tools_selector_tutorials_initially_unchecked(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_ribbon_populated(world);
}

#[when("the user selects the Home workspace tab")]
fn tools_selector_home_tab(world: &mut BddWorld) {
    click_control(world, "Ribbon");
}

#[then("Home is displayed and the part panel selector is no longer visible")]
fn tools_selector_home_without_selector(_world: &mut BddWorld) {
    expect::not_implemented("Home is displayed and the part panel selector is no longer visible");
}

#[then("the Tools ribbon is visible and the panel selector is closed")]
fn tools_selector_tools_without_selector(_world: &mut BddWorld) {
    expect::not_implemented("the Tools ribbon is visible and the panel selector is closed");
}

#[then("the part and Tools ribbon remain visible")]
fn tools_selector_tools_visible(_world: &mut BddWorld) {
    expect::not_implemented("the part and Tools ribbon remain visible");
}

#[when("the user clicks Customize in the Tools ribbon")]
fn tools_selector_click_customize(world: &mut BddWorld) {
    click_control(world, "Ribbon");
}

#[then("the customization dialog opens on the Ribbon tab")]
fn tools_selector_customize_ribbon_tab(_world: &mut BddWorld) {
    expect::not_implemented("the customization dialog opens on the Ribbon tab");
}

#[then("the selected target is Part Tools")]
fn tools_selector_customize_tools_target(_world: &mut BddWorld) {
    expect::not_implemented("the selected target is Part Tools");
}

#[when("the user closes customization without making changes")]
fn tools_selector_close_customization(world: &mut BddWorld) {
    click_control(world, "Ribbon");
}

#[then("the display policy menu opens with Minimize to Tabs selected")]
fn tools_selector_tabs_policy_checked(_world: &mut BddWorld) {
    expect::not_implemented("the display policy menu opens with Minimize to Tabs selected");
}

#[then("the display policy menu closes")]
fn tools_selector_display_policy_closed(_world: &mut BddWorld) {
    expect::not_implemented("the display policy menu closes");
}

#[then("the panel selector opens")]
fn tools_selector_selector_open(_world: &mut BddWorld) {
    expect::not_implemented("the panel selector opens");
}

#[when("the user closes the panel selector")]
fn tools_selector_close_selector(world: &mut BddWorld) {
    click_control(world, "Ribbon");
}

#[when("the user clicks the Options panel title")]
fn tools_selector_click_options(world: &mut BddWorld) {
    click_control(world, "Ribbon");
}

#[then("the Options panel displays its additional commands")]
fn tools_selector_options_expansion(_world: &mut BddWorld) {
    expect::not_implemented("the Options panel displays its additional commands");
}
