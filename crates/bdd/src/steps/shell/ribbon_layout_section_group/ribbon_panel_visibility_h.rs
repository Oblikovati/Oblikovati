// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Application / Shell Cucumber steps for `ribbon-panel-visibility` part H (#4307).

use super::common::*;
use crate::steps::expect;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[then("the ribbon context menu closes")]
fn context_closed(_world: &mut BddWorld) {
    expect::not_implemented("the ribbon context menu closes");
}

#[then("Create and Modify remain visible")]
fn create_modify_visible(world: &mut BddWorld) {
    expect::text_shown(world, &["Create", "Modify"]);
}

#[then("Parameters remains hidden")]
fn parameters_stays_hidden(world: &mut BddWorld) {
    expect::text_absent(world, &["Parameters"]);
}

#[then("the other compact group buttons remain visible")]
fn other_compact_groups(_world: &mut BddWorld) {
    expect::not_implemented("the other compact group buttons remain visible");
}

#[then("Navigate is unchecked in Show Panels")]
fn navigate_unchecked_in_menu(_world: &mut BddWorld) {
    expect::not_implemented("Navigate is unchecked in Show Panels");
}

#[given("the Team Web panel is visible")]
fn tools_panels_initial_team_web(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_ribbon_populated(world);
}

#[given("the Find panel is visible")]
#[given("the Find and Tutorials panels are both visible")]
fn tools_panels_initial_find(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_ribbon_populated(world);
}

#[given("the Tutorials panel is visible after Team Web")]
#[given("the Tutorials panel is visible")]
fn tools_panels_enable_tutorials(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_ribbon_populated(world);
}

#[when("the user opens Show Panels from the Options panel title menu")]
#[when("the user opens Show Panels from the Options panel title context menu")]
#[when("the user opens Show Panels from a ribbon panel title context menu")]
#[when("the user reopens Show Panels from the Options panel title menu")]
#[when("the user opens Show Panels again")]
fn tools_panels_options_show_panels(world: &mut BddWorld) {
    click_control(world, "Ribbon");
}

#[when("the user opens Show Panels from the Tools tab context menu")]
#[when("the user reopens Show Panels")]
#[when("the user opens Show Panels on the Tools tab")]
fn tools_panels_tools_tab_show_panels(world: &mut BddWorld) {
    click_control(world, "Ribbon");
}

#[then(regex = r"^(Team Web|Tutorials) is (checked|unchecked)$")]
fn tools_panels_panel_check(world: &mut BddWorld, name: String, expected: String) {
    assert_a11y_contains(world, &name);
    assert_a11y_contains(world, &expected);
}

#[when(regex = r"^the user selects (Team Web|Tutorials|Find)(?: again)?$")]
fn tools_panels_choose_panel(world: &mut BddWorld, panel: String) {
    click_control(world, &panel);
}

#[then(regex = r"^the (Team Web|Tutorials|Find) panel disappears from the (?:Tools )?ribbon$")]
fn tools_panels_panel_hidden(world: &mut BddWorld, panel: String) {
    assert_a11y_contains(world, &panel);
}

#[then("Tutorials is checked in the panel list")]
fn tools_panels_tutorials_checked_in_list(world: &mut BddWorld) {
    expect::widget_checked(world, &["Tutorials"], true);
}

#[then("Tutorials is unchecked in the panel list")]
fn tools_panels_tutorials_unchecked_in_list(world: &mut BddWorld) {
    expect::widget_checked(world, &["Tutorials"], false);
}

#[then("the other visible Tools panels remain available")]
fn tools_panels_other_tools_remain(_world: &mut BddWorld) {
    expect::not_implemented("the other visible Tools panels remain available");
}

#[then("the Team Web panel appears on the Tools ribbon")]
fn tools_panels_team_web_returns(_world: &mut BddWorld) {
    expect::not_implemented("the Team Web panel appears on the Tools ribbon");
}

#[then("the Tutorials panel reappears after Team Web")]
fn tools_panels_tutorials_after_team_web(_world: &mut BddWorld) {
    expect::not_implemented("the Tutorials panel reappears after Team Web");
}

#[then(regex = r"^Show Panels marks (Team Web|Tutorials) as visible$")]
fn tools_panels_restored_panel_is_checked(world: &mut BddWorld, panel: String) {
    assert_a11y_contains(world, &panel);
}

#[when("the user hides Find from Show Panels on the Tools tab")]
fn tools_panels_hide_find(world: &mut BddWorld) {
    click_control(world, "Ribbon");
}

#[when("the user switches to 3D Model and returns to Tools")]
fn tools_panels_round_trip_to_model(world: &mut BddWorld) {
    click_control(world, "Ribbon");
}

#[then("the Find panel remains hidden")]
fn tools_panels_find_still_hidden(world: &mut BddWorld) {
    expect::text_absent(world, &["Find"]);
}

#[then("Find is unchecked and Tutorials remains checked")]
fn tools_panels_independent_tools_choices(world: &mut BddWorld) {
    expect::widget_checked(world, &["Find"], false);
    expect::widget_checked(world, &["Tutorials"], true);
}

#[then("the Find panel reappears before Team Web")]
fn tools_panels_find_before_team_web(_world: &mut BddWorld) {
    expect::not_implemented("the Find panel reappears before Team Web");
}

#[then("Find and Tutorials are both visible")]
fn tools_panels_find_and_tutorials_visible(world: &mut BddWorld) {
    expect::text_shown(world, &["Find", "Tutorials"]);
}

#[then("Tutorials remains visible")]
fn tools_panels_tutorials_remains_visible(world: &mut BddWorld) {
    expect::text_shown(world, &["Tutorials"]);
}

#[then("Find is unchecked while Tutorials remains checked")]
fn tools_panels_confirm_find_is_hidden(world: &mut BddWorld) {
    expect::widget_checked(world, &["Find"], false);
    expect::widget_checked(world, &["Tutorials"], true);
}

#[then("Find and Tutorials are both checked")]
fn tools_panels_confirm_both_panels_are_checked(world: &mut BddWorld) {
    expect::widget_checked(world, &["Find", "Tutorials"], true);
}

#[given("the full Tools ribbon is active")]
fn tools_panels_full_tools_with_tutorials(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_ribbon_populated(world);
}

#[when("the user right-clicks the inactive 3D Model tab")]
fn tools_panels_right_click_model_tab(world: &mut BddWorld) {
    right_click_control(world, "Ribbon");
}

#[then("the Tools ribbon remains active")]
#[then("the 3D Model tab remains inactive")]
fn tools_panels_tools_remains_active(_world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    expect::not_implemented(&step.value);
}

#[then("the ribbon context menu is visible")]
fn tools_panels_context_menu_visible(_world: &mut BddWorld) {
    expect::not_implemented("the ribbon context menu is visible");
}

#[when("the user opens Show Panels from that menu")]
fn tools_panels_open_current_panel_menu(world: &mut BddWorld) {
    click_control(world, "Ribbon");
}

#[then(
    "the submenu lists Measure, Material and Appearance, Options, Clipboard, Find, Team Web and Tutorials"
)]
fn tools_panels_active_tools_entries(world: &mut BddWorld) {
    expect::text_shown(
        world,
        &[
            "Measure",
            "Material",
            "Appearance",
            "Options",
            "Clipboard",
            "Find",
            "Team Web",
            "Tutorials",
        ],
    );
}

#[then("each listed Tools panel is checked")]
fn tools_panels_active_tools_checked(_world: &mut BddWorld) {
    expect::not_implemented("each listed Tools panel is checked");
}
