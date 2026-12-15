// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Application / Shell Cucumber steps for `ribbon-panel-visibility` part D (#4307).

use crate::{
    steps::shell::helpers::{step_check, step_op},
    world::BddWorld,
};
use cucumber::{given, then, when};

#[given("Modify is visible and Parameters is hidden")]
#[then("Modify remains visible and Parameters remains hidden")]
fn panel_selector_model_panel_choices(world: &mut BddWorld) {
    step_op(
        world,
        "ribbon_panel_visibility",
        "panel_selector_model_panel_choices",
    );
}

#[then("the panel list shows Modify checked and Parameters unchecked")]
fn panel_selector_initial_panel_choices(world: &mut BddWorld) {
    step_check(
        world,
        "ribbon_panel_visibility",
        "panel_selector_initial_panel_choices",
    );
}

#[when("the user selects the View ribbon tab")]
fn panel_selector_select_view(world: &mut BddWorld) {
    step_op(
        world,
        "ribbon_panel_visibility",
        "panel_selector_select_view",
    );
}

#[when("the user returns to the 3D Model ribbon tab")]
fn panel_selector_select_model(world: &mut BddWorld) {
    step_op(
        world,
        "ribbon_panel_visibility",
        "panel_selector_select_model",
    );
}

#[then("the View ribbon is displayed")]
fn panel_selector_view_ribbon_visible(world: &mut BddWorld) {
    step_check(
        world,
        "ribbon_panel_visibility",
        "panel_selector_view_ribbon_visible",
    );
}

#[then("the panel list remains closed")]
fn panel_selector_panel_list_remains_closed(world: &mut BddWorld) {
    step_check(
        world,
        "ribbon_panel_visibility",
        "panel_selector_panel_list_remains_closed",
    );
}

#[when("the user clears Modify in the panel list")]
#[when("the user selects Modify in the panel list")]
fn panel_selector_toggle_modify(world: &mut BddWorld) {
    step_op(
        world,
        "ribbon_panel_visibility",
        "panel_selector_toggle_modify",
    );
}

#[then("the Modify panel and its expanded command area disappear")]
fn panel_selector_hidden_modify_and_expansion(world: &mut BddWorld) {
    step_check(
        world,
        "ribbon_panel_visibility",
        "panel_selector_hidden_modify_and_expansion",
    );
}

#[then("the panel list remains open with Modify unchecked")]
fn panel_selector_open_modify_unchecked(world: &mut BddWorld) {
    step_check(
        world,
        "ribbon_panel_visibility",
        "panel_selector_open_modify_unchecked",
    );
}

#[then("the Modify panel returns to the ribbon")]
fn panel_selector_modify_back(world: &mut BddWorld) {
    step_check(
        world,
        "ribbon_panel_visibility",
        "panel_selector_modify_back",
    );
}

#[then("its additional command area is not open")]
fn panel_selector_no_additional(world: &mut BddWorld) {
    step_check(
        world,
        "ribbon_panel_visibility",
        "panel_selector_no_additional",
    );
}

#[then("the panel list remains open with Modify checked")]
fn panel_selector_open_modify_checked(world: &mut BddWorld) {
    step_check(
        world,
        "ribbon_panel_visibility",
        "panel_selector_open_modify_checked",
    );
}

#[when("the user closes it with the same selector control")]
fn selector_help_close_selector_with_its_button(world: &mut BddWorld) {
    step_op(
        world,
        "ribbon_panel_visibility",
        "selector_help_close_selector_with_its_button",
    );
}

#[then("the Show Panels help tooltip appears")]
fn selector_help_selector_hint(world: &mut BddWorld) {
    step_check(
        world,
        "ribbon_panel_visibility",
        "selector_help_selector_hint",
    );
}

#[then("it explains that the down arrow displays more ribbon panels")]
fn selector_help_arrow_instruction(world: &mut BddWorld) {
    step_check(
        world,
        "ribbon_panel_visibility",
        "selector_help_arrow_instruction",
    );
}

#[then("it explains that selecting or clearing a checkbox adds or removes a panel")]
fn selector_help_checkbox_instruction(world: &mut BddWorld) {
    step_check(
        world,
        "ribbon_panel_visibility",
        "selector_help_checkbox_instruction",
    );
}

#[then("it offers additional help through F1")]
fn selector_help_f1_instruction(world: &mut BddWorld) {
    step_check(
        world,
        "ribbon_panel_visibility",
        "selector_help_f1_instruction",
    );
}

#[then("the tooltip closes")]
fn selector_help_selector_hint_closes(world: &mut BddWorld) {
    step_check(
        world,
        "ribbon_panel_visibility",
        "selector_help_selector_hint_closes",
    );
}

#[given("the full top-docked 3D Model ribbon is visible")]
fn selector_keyboard_top_model_ribbon(world: &mut BddWorld) {
    step_op(
        world,
        "ribbon_panel_visibility",
        "selector_keyboard_top_model_ribbon",
    );
}

#[given("the direct panel selector is open with Create focused and checked")]
fn selector_keyboard_create_focused(world: &mut BddWorld) {
    step_op(
        world,
        "ribbon_panel_visibility",
        "selector_keyboard_create_focused",
    );
}

#[when("the user presses Home")]
fn selector_keyboard_press_home(world: &mut BddWorld) {
    step_op(
        world,
        "ribbon_panel_visibility",
        "selector_keyboard_press_home",
    );
}

#[when("the user presses End")]
fn selector_keyboard_press_end(world: &mut BddWorld) {
    step_op(
        world,
        "ribbon_panel_visibility",
        "selector_keyboard_press_end",
    );
}

#[then("Create remains focused and checked")]
fn selector_keyboard_create_still_focused(world: &mut BddWorld) {
    step_check(
        world,
        "ribbon_panel_visibility",
        "selector_keyboard_create_still_focused",
    );
}

#[then("the panel selector remains open")]
fn selector_keyboard_selector_open(world: &mut BddWorld) {
    step_check(
        world,
        "ribbon_panel_visibility",
        "selector_keyboard_selector_open",
    );
}

#[then("the panel selector closes")]
fn selector_keyboard_selector_closed(world: &mut BddWorld) {
    step_check(
        world,
        "ribbon_panel_visibility",
        "selector_keyboard_selector_closed",
    );
}

#[given("the Primitives panel is hidden")]
fn selector_keyboard_primitives_hidden(world: &mut BddWorld) {
    step_op(
        world,
        "ribbon_panel_visibility",
        "selector_keyboard_primitives_hidden",
    );
}

#[when("the user presses Down twice")]
fn selector_keyboard_press_down_twice(world: &mut BddWorld) {
    step_op(
        world,
        "ribbon_panel_visibility",
        "selector_keyboard_press_down_twice",
    );
}

#[then("the Primitives row has keyboard focus and is unchecked")]
fn selector_keyboard_primitives_focused(world: &mut BddWorld) {
    step_check(
        world,
        "ribbon_panel_visibility",
        "selector_keyboard_primitives_focused",
    );
}

#[then("Primitives is checked and its panel appears in the ribbon")]
fn selector_keyboard_primitives_shown(world: &mut BddWorld) {
    step_check(
        world,
        "ribbon_panel_visibility",
        "selector_keyboard_primitives_shown",
    );
}

#[then("Primitives is unchecked and its panel disappears")]
fn selector_keyboard_primitives_hidden_after_toggle(world: &mut BddWorld) {
    step_check(
        world,
        "ribbon_panel_visibility",
        "selector_keyboard_primitives_hidden_after_toggle",
    );
}

#[given("the Sketch row is the first row and 3D Print is the last row")]
fn selector_keyboard_capture_model_selector_rows(world: &mut BddWorld) {
    step_op(
        world,
        "ribbon_panel_visibility",
        "selector_keyboard_capture_model_selector_rows",
    );
}

#[when("the user presses Down to focus the Sketch row")]
fn selector_keyboard_begin_selector_keyboard_navigation(world: &mut BddWorld) {
    step_op(
        world,
        "ribbon_panel_visibility",
        "selector_keyboard_begin_selector_keyboard_navigation",
    );
}

#[then("keyboard focus moves to the 3D Print row")]
fn selector_keyboard_print_focused(world: &mut BddWorld) {
    step_check(
        world,
        "ribbon_panel_visibility",
        "selector_keyboard_print_focused",
    );
}

#[then("keyboard focus moves to the Sketch row")]
fn selector_keyboard_sketch_focused(world: &mut BddWorld) {
    step_check(
        world,
        "ribbon_panel_visibility",
        "selector_keyboard_sketch_focused",
    );
}

#[then("no panel checkbox has changed")]
fn selector_keyboard_selector_checks_unchanged(world: &mut BddWorld) {
    step_check(
        world,
        "ribbon_panel_visibility",
        "selector_keyboard_selector_checks_unchanged",
    );
}

#[given("the full 3D Model ribbon displays the Modify panel")]
fn shell_selector_modify_panel_shown(world: &mut BddWorld) {
    step_op(
        world,
        "ribbon_panel_visibility",
        "shell_selector_modify_panel_shown",
    );
}

#[when("the user starts Shell from Modify")]
#[when("the user clicks Shell in the main Modify panel")]
fn shell_selector_start_shell(world: &mut BddWorld) {
    step_op(
        world,
        "ribbon_panel_visibility",
        "shell_selector_start_shell",
    );
}
