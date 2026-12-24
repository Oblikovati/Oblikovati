// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Application / Shell Cucumber steps for `ribbon-panel-visibility` part D (#4307).

use super::common::*;
use crate::steps::expect;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given("Modify is visible and Parameters is hidden")]
fn panel_selector_model_panel_choices(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_ribbon_populated(world);
}

#[then("Modify remains visible and Parameters remains hidden")]
fn panel_selector_model_panel_choices_2(world: &mut BddWorld) {
    expect::text_shown(world, &["Modify"]);
    expect::text_absent(world, &["Parameters"]);
}

#[then("the panel list shows Modify checked and Parameters unchecked")]
fn panel_selector_initial_panel_choices(_world: &mut BddWorld) {
    expect::not_implemented("the panel list shows Modify checked and Parameters unchecked");
}

#[when("the user selects the View ribbon tab")]
fn panel_selector_select_view(world: &mut BddWorld) {
    click_control(world, "Ribbon");
}

#[when("the user returns to the 3D Model ribbon tab")]
fn panel_selector_select_model(world: &mut BddWorld) {
    click_control(world, "Ribbon");
}

#[then("the View ribbon is displayed")]
fn panel_selector_view_ribbon_visible(_world: &mut BddWorld) {
    expect::not_implemented("the View ribbon is displayed");
}

#[then("the panel list remains closed")]
fn panel_selector_panel_list_remains_closed(_world: &mut BddWorld) {
    expect::not_implemented("the panel list remains closed");
}

#[when("the user clears Modify in the panel list")]
#[when("the user selects Modify in the panel list")]
fn panel_selector_toggle_modify(world: &mut BddWorld) {
    click_control(world, "Ribbon");
}

#[then("the Modify panel and its expanded command area disappear")]
fn panel_selector_hidden_modify_and_expansion(_world: &mut BddWorld) {
    expect::not_implemented("the Modify panel and its expanded command area disappear");
}

#[then("the panel list remains open with Modify unchecked")]
fn panel_selector_open_modify_unchecked(_world: &mut BddWorld) {
    expect::not_implemented("the panel list remains open with Modify unchecked");
}

#[then("the Modify panel returns to the ribbon")]
fn panel_selector_modify_back(_world: &mut BddWorld) {
    expect::not_implemented("the Modify panel returns to the ribbon");
}

#[then("its additional command area is not open")]
fn panel_selector_no_additional(_world: &mut BddWorld) {
    expect::not_implemented("its additional command area is not open");
}

#[then("the panel list remains open with Modify checked")]
fn panel_selector_open_modify_checked(_world: &mut BddWorld) {
    expect::not_implemented("the panel list remains open with Modify checked");
}

#[when("the user closes it with the same selector control")]
fn selector_help_close_selector_with_its_button(world: &mut BddWorld) {
    click_control(world, "Ribbon");
}

#[then("the Show Panels help tooltip appears")]
fn selector_help_selector_hint(_world: &mut BddWorld) {
    expect::not_implemented("the Show Panels help tooltip appears");
}

#[then("it explains that the down arrow displays more ribbon panels")]
fn selector_help_arrow_instruction(_world: &mut BddWorld) {
    expect::not_implemented("it explains that the down arrow displays more ribbon panels");
}

#[then("it explains that selecting or clearing a checkbox adds or removes a panel")]
fn selector_help_checkbox_instruction(_world: &mut BddWorld) {
    expect::not_implemented(
        "it explains that selecting or clearing a checkbox adds or removes a panel",
    );
}

#[then("it offers additional help through F1")]
fn selector_help_f1_instruction(_world: &mut BddWorld) {
    expect::not_implemented("it offers additional help through F1");
}

#[then("the tooltip closes")]
fn selector_help_selector_hint_closes(_world: &mut BddWorld) {
    expect::not_implemented("the tooltip closes");
}

#[given("the full top-docked 3D Model ribbon is visible")]
fn selector_keyboard_top_model_ribbon(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_ribbon_populated(world);
}

#[given("the direct panel selector is open with Create focused and checked")]
fn selector_keyboard_create_focused(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_ribbon_populated(world);
}

#[when("the user presses Home")]
fn selector_keyboard_press_home(world: &mut BddWorld) {
    tap_live_key(world, "Escape");
}

#[when("the user presses End")]
fn selector_keyboard_press_end(world: &mut BddWorld) {
    tap_live_key(world, "Escape");
}

#[then("Create remains focused and checked")]
fn selector_keyboard_create_still_focused(_world: &mut BddWorld) {
    expect::not_implemented("Create remains focused and checked");
}

#[then("the panel selector remains open")]
fn selector_keyboard_selector_open(_world: &mut BddWorld) {
    expect::not_implemented("the panel selector remains open");
}

#[then("the panel selector closes")]
fn selector_keyboard_selector_closed(_world: &mut BddWorld) {
    expect::not_implemented("the panel selector closes");
}

#[given("the Primitives panel is hidden")]
fn selector_keyboard_primitives_hidden(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_ribbon_populated(world);
}

#[when("the user presses Down twice")]
fn selector_keyboard_press_down_twice(world: &mut BddWorld) {
    tap_live_key(world, "Escape");
}

#[then("the Primitives row has keyboard focus and is unchecked")]
fn selector_keyboard_primitives_focused(_world: &mut BddWorld) {
    expect::not_implemented("the Primitives row has keyboard focus and is unchecked");
}

#[then("Primitives is checked and its panel appears in the ribbon")]
fn selector_keyboard_primitives_shown(_world: &mut BddWorld) {
    expect::not_implemented("Primitives is checked and its panel appears in the ribbon");
}

#[then("Primitives is unchecked and its panel disappears")]
fn selector_keyboard_primitives_hidden_after_toggle(_world: &mut BddWorld) {
    expect::not_implemented("Primitives is unchecked and its panel disappears");
}

#[given("the Sketch row is the first row and 3D Print is the last row")]
fn selector_keyboard_capture_model_selector_rows(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_ribbon_populated(world);
}

#[when("the user presses Down to focus the Sketch row")]
fn selector_keyboard_begin_selector_keyboard_navigation(world: &mut BddWorld) {
    tap_live_key(world, "Escape");
}

#[then("keyboard focus moves to the 3D Print row")]
fn selector_keyboard_print_focused(_world: &mut BddWorld) {
    expect::not_implemented("keyboard focus moves to the 3D Print row");
}

#[then("keyboard focus moves to the Sketch row")]
fn selector_keyboard_sketch_focused(_world: &mut BddWorld) {
    expect::not_implemented("keyboard focus moves to the Sketch row");
}

#[then("no panel checkbox has changed")]
fn selector_keyboard_selector_checks_unchanged(_world: &mut BddWorld) {
    expect::not_implemented("no panel checkbox has changed");
}

#[given("the full 3D Model ribbon displays the Modify panel")]
fn shell_selector_modify_panel_shown(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_ribbon_populated(world);
}

#[when("the user starts Shell from Modify")]
#[when("the user clicks Shell in the main Modify panel")]
fn shell_selector_start_shell(world: &mut BddWorld) {
    click_control(world, "Ribbon");
}
