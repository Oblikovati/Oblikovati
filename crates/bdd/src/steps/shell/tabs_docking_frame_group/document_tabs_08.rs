// SPDX-License-Identifier: GPL-2.0-only
//! Document tabs black-box Cucumber steps (part 8 of 10) (#4307).

use crate::steps::shell::helpers::{set_flag, step_check, step_op};
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given("a part has two numbered windows in the MCAD Software")]
fn given_second_windows_given_two_windows(world: &mut BddWorld) {
    set_flag(
        world,
        "document_tabs.given_second_windows_given_two_windows",
        true,
    );
}

#[given("two numbered windows of one part are open in the MCAD Software")]
fn given_second_windows_given_two_windows_2(world: &mut BddWorld) {
    set_flag(
        world,
        "document_tabs.given_second_windows_given_two_windows_2",
        true,
    );
}

#[given("the first window displays the sketch in an orthogonal view")]
fn given_second_windows_first_orthogonal(world: &mut BddWorld) {
    set_flag(
        world,
        "document_tabs.given_second_windows_first_orthogonal",
        true,
    );
}

#[given("the second window displays the part in an isometric view")]
fn given_second_windows_second_isometric(world: &mut BddWorld) {
    set_flag(
        world,
        "document_tabs.given_second_windows_second_isometric",
        true,
    );
}

#[given("the first window is active")]
fn given_second_windows_first_window_active(world: &mut BddWorld) {
    set_flag(
        world,
        "document_tabs.given_second_windows_first_window_active",
        true,
    );
}

#[when("I switch to the second window through Home")]
fn when_second_windows_second_through_home(world: &mut BddWorld) {
    step_op(
        world,
        "document_tabs",
        "when_second_windows_second_through_home",
    );
}

#[when("the user switches to the second window through Home")]
fn when_second_windows_second_through_home_2(world: &mut BddWorld) {
    step_op(
        world,
        "document_tabs",
        "when_second_windows_second_through_home_2",
    );
}

#[then("the second window displays its isometric view")]
fn then_second_windows_shows_isometric(world: &mut BddWorld) {
    step_check(
        world,
        "document_tabs",
        "then_second_windows_shows_isometric",
    );
}

#[when("I switch back to the first window through Home")]
fn when_second_windows_first_through_home(world: &mut BddWorld) {
    step_op(
        world,
        "document_tabs",
        "when_second_windows_first_through_home",
    );
}

#[when("the user switches back to the first window through Home")]
fn when_second_windows_first_through_home_2(world: &mut BddWorld) {
    step_op(
        world,
        "document_tabs",
        "when_second_windows_first_through_home_2",
    );
}

#[then("the first window displays its orthogonal sketch view")]
fn then_second_windows_shows_orthogonal(world: &mut BddWorld) {
    step_check(
        world,
        "document_tabs",
        "then_second_windows_shows_orthogonal",
    );
}

#[given("the first window has an active sketch editing environment")]
fn given_second_windows_first_has_edit(world: &mut BddWorld) {
    set_flag(
        world,
        "document_tabs.given_second_windows_first_has_edit",
        true,
    );
}

#[given("the second window is active after switching from Home")]
fn given_second_windows_second_from_home(world: &mut BddWorld) {
    set_flag(
        world,
        "document_tabs.given_second_windows_second_from_home",
        true,
    );
}

#[when("I press Control+F4")]
fn when_second_windows_control_f4(world: &mut BddWorld) {
    step_op(world, "document_tabs", "when_second_windows_control_f4");
}

#[when("the user presses Control+F4")]
fn when_second_windows_control_f4_2(world: &mut BddWorld) {
    step_op(world, "document_tabs", "when_second_windows_control_f4_2");
}

#[then("the second window closes without a save prompt")]
fn then_second_windows_closed_without_prompt(world: &mut BddWorld) {
    step_check(
        world,
        "document_tabs",
        "then_second_windows_closed_without_prompt",
    );
}

#[then("the remaining part tab no longer has a window number")]
fn then_second_windows_no_number(world: &mut BddWorld) {
    step_check(world, "document_tabs", "then_second_windows_no_number");
}

#[given("the first window displays an active sketch")]
fn given_second_windows_first_active_sketch(world: &mut BddWorld) {
    set_flag(
        world,
        "document_tabs.given_second_windows_first_active_sketch",
        true,
    );
}

#[given("the second window is active")]
fn given_second_windows_second_is_active_window(world: &mut BddWorld) {
    set_flag(
        world,
        "document_tabs.given_second_windows_second_is_active_window",
        true,
    );
}

#[when("I zoom in within the second window")]
fn when_second_windows_zoom_second(world: &mut BddWorld) {
    step_op(world, "document_tabs", "when_second_windows_zoom_second");
}

#[when("I scroll to zoom in within the second window")]
fn when_second_windows_zoom_second_2(world: &mut BddWorld) {
    step_op(world, "document_tabs", "when_second_windows_zoom_second_2");
}

#[when("the user scrolls to zoom in within the second window")]
fn when_second_windows_zoom_second_3(world: &mut BddWorld) {
    step_op(world, "document_tabs", "when_second_windows_zoom_second_3");
}

#[then("its displayed geometry appears enlarged")]
fn then_second_windows_zoomed_geometry_visible(world: &mut BddWorld) {
    step_check(
        world,
        "document_tabs",
        "then_second_windows_zoomed_geometry_visible",
    );
}

#[when("I select the first window from the View tab's Switch menu")]
fn when_second_windows_first_from_switch(world: &mut BddWorld) {
    step_op(
        world,
        "document_tabs",
        "when_second_windows_first_from_switch",
    );
}

#[when("the user selects the first window from the View tab's Switch menu")]
fn when_second_windows_first_from_switch_2(world: &mut BddWorld) {
    step_op(
        world,
        "document_tabs",
        "when_second_windows_first_from_switch_2",
    );
}

#[then("the first window retains its previous sketch view and scale")]
fn then_second_windows_first_retained(world: &mut BddWorld) {
    step_check(world, "document_tabs", "then_second_windows_first_retained");
}

#[when("I return to the second window")]
fn when_second_windows_return_second(world: &mut BddWorld) {
    step_op(world, "document_tabs", "when_second_windows_return_second");
}

#[when("the user returns to the second window")]
fn when_second_windows_return_second_2(world: &mut BddWorld) {
    step_op(
        world,
        "document_tabs",
        "when_second_windows_return_second_2",
    );
}

#[then("the second window retains its zoomed-in view")]
fn then_second_windows_second_retained(world: &mut BddWorld) {
    step_check(
        world,
        "document_tabs",
        "then_second_windows_second_retained",
    );
}

#[given("the MCAD Software has two open part documents")]
fn given_steps_open_two(world: &mut BddWorld) {
    set_flag(world, "document_tabs.given_steps_open_two", true);
}

#[given("multiple documents are open in the MCAD Software")]
fn given_steps_open_two_2(world: &mut BddWorld) {
    set_flag(world, "document_tabs.given_steps_open_two_2", true);
}

#[given("multiple part documents are open in the MCAD Software")]
fn given_steps_open_two_3(world: &mut BddWorld) {
    set_flag(world, "document_tabs.given_steps_open_two_3", true);
}

#[given("the first part contains an empty sketch")]
fn given_steps_first_has_sketch(world: &mut BddWorld) {
    set_flag(world, "document_tabs.given_steps_first_has_sketch", true);
}

#[given("the second part contains a rectangular sketch profile")]
fn given_steps_second_has_rectangle(world: &mut BddWorld) {
    set_flag(
        world,
        "document_tabs.given_steps_second_has_rectangle",
        true,
    );
}

#[given("the first part is active")]
fn given_steps_first_active(world: &mut BddWorld) {
    set_flag(world, "document_tabs.given_steps_first_active", true);
}

#[when("I select the second part's document tab")]
fn when_steps_select_second(world: &mut BddWorld) {
    step_op(world, "document_tabs", "when_steps_select_second");
}
