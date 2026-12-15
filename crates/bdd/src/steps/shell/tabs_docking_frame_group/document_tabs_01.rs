// SPDX-License-Identifier: GPL-2.0-only
//! Document tabs black-box Cucumber steps (part 1 of 10) (#4307).

use crate::steps::shell::helpers::{set_flag, step_check, step_op};
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[when("I click the close button on the second part's document tab")]
fn when_closing_close_second_mark(world: &mut BddWorld) {
    step_op(world, "document_tabs", "when_closing_close_second_mark");
}

#[when("the user clicks the close button on the second part's document tab")]
fn when_closing_close_second_mark_2(world: &mut BddWorld) {
    step_op(world, "document_tabs", "when_closing_close_second_mark_2");
}

#[then("the second part's tab disappears")]
fn then_closing_second_tab_gone(world: &mut BddWorld) {
    step_check(world, "document_tabs", "then_closing_second_tab_gone");
}

#[then("no save prompt is displayed")]
fn then_closing_no_prompt(world: &mut BddWorld) {
    step_check(world, "document_tabs", "then_closing_no_prompt");
}

#[given("other documents are also open")]
fn given_closing_others_open(world: &mut BddWorld) {
    set_flag(world, "document_tabs.given_closing_others_open", true);
}

#[when("I create a new empty part from a standard metric template")]
fn when_closing_create_from_template(world: &mut BddWorld) {
    step_op(world, "document_tabs", "when_closing_create_from_template");
}

#[when("the user creates a new empty part from a standard metric template")]
fn when_closing_create_from_template_2(world: &mut BddWorld) {
    step_op(
        world,
        "document_tabs",
        "when_closing_create_from_template_2",
    );
}

#[then("the new part becomes active and has its own document tab")]
fn then_closing_new_part_active(world: &mut BddWorld) {
    step_check(world, "document_tabs", "then_closing_new_part_active");
}

#[when("I click the close button on the new part's tab without editing it")]
fn when_closing_close_active_mark(world: &mut BddWorld) {
    step_op(world, "document_tabs", "when_closing_close_active_mark");
}

#[when("the user clicks the close button on the new part's tab without editing it")]
fn when_closing_close_active_mark_2(world: &mut BddWorld) {
    step_op(world, "document_tabs", "when_closing_close_active_mark_2");
}

#[when("I click the close button on the new part's document tab")]
fn when_closing_close_active_mark_3(world: &mut BddWorld) {
    step_op(world, "document_tabs", "when_closing_close_active_mark_3");
}

#[when("the user clicks the close button on the new part's document tab")]
fn when_closing_close_active_mark_4(world: &mut BddWorld) {
    step_op(world, "document_tabs", "when_closing_close_active_mark_4");
}

#[when("I click the close button on the part's document tab")]
fn when_closing_close_active_mark_5(world: &mut BddWorld) {
    step_op(world, "document_tabs", "when_closing_close_active_mark_5");
}

#[when("the user clicks the close button on the part's document tab")]
fn when_closing_close_active_mark_6(world: &mut BddWorld) {
    step_op(world, "document_tabs", "when_closing_close_active_mark_6");
}

#[then("the new part's tab disappears without a save prompt")]
fn then_closing_new_part_gone(world: &mut BddWorld) {
    step_check(world, "document_tabs", "then_closing_new_part_gone");
}

#[then("the previously active part is displayed again")]
fn then_closing_previous_again(world: &mut BddWorld) {
    step_check(world, "document_tabs", "then_closing_previous_again");
}

#[then("the previously active part is displayed")]
fn then_closing_previous_again_2(world: &mut BddWorld) {
    step_check(world, "document_tabs", "then_closing_previous_again_2");
}

#[then("its model browser and viewport are restored")]
fn then_closing_restored(world: &mut BddWorld) {
    step_check(world, "document_tabs", "then_closing_restored");
}

#[given("a new part is open in the MCAD Software")]
fn given_closing_new_part_open(world: &mut BddWorld) {
    set_flag(world, "document_tabs.given_closing_new_part_open", true);
}

#[given("I am editing a sketch in the part")]
fn given_closing_editing_sketch(world: &mut BddWorld) {
    set_flag(world, "document_tabs.given_closing_editing_sketch", true);
}

#[given("the user is editing a sketch in the part")]
fn given_closing_editing_sketch_2(world: &mut BddWorld) {
    set_flag(world, "document_tabs.given_closing_editing_sketch_2", true);
}

#[given("I am editing that sketch")]
fn given_closing_editing_sketch_3(world: &mut BddWorld) {
    set_flag(world, "document_tabs.given_closing_editing_sketch_3", true);
}

#[given("the user is editing that sketch")]
fn given_closing_editing_sketch_4(world: &mut BddWorld) {
    set_flag(world, "document_tabs.given_closing_editing_sketch_4", true);
}

#[given("the environment-exit message is enabled")]
fn given_closing_exit_enabled(world: &mut BddWorld) {
    set_flag(world, "document_tabs.given_closing_exit_enabled", true);
}

#[then("a dialog asks whether to exit the sketch environment and continue")]
fn then_closing_exit_asked(world: &mut BddWorld) {
    step_check(world, "document_tabs", "then_closing_exit_asked");
}

#[then("the part remains open")]
fn then_closing_part_open(world: &mut BddWorld) {
    step_check(world, "document_tabs", "then_closing_part_open");
}

#[then("the sketch editing environment remains active")]
fn then_closing_sketch_remains(world: &mut BddWorld) {
    step_check(world, "document_tabs", "then_closing_sketch_remains");
}

#[given("a new part contains an unsaved sketch in the MCAD Software")]
fn given_closing_part_with_open_sketch(world: &mut BddWorld) {
    set_flag(
        world,
        "document_tabs.given_closing_part_with_open_sketch",
        true,
    );
}

#[given("the user creates a new unsaved metric part and starts a sketch on its XY plane")]
fn given_closing_part_with_open_sketch_2(world: &mut BddWorld) {
    set_flag(
        world,
        "document_tabs.given_closing_part_with_open_sketch_2",
        true,
    );
}

#[when("I choose OK to exit the sketch environment and continue")]
fn when_closing_exit_ok(world: &mut BddWorld) {
    step_op(world, "document_tabs", "when_closing_exit_ok");
}

#[when("the user chooses OK to exit the sketch environment and continue")]
fn when_closing_exit_ok_2(world: &mut BddWorld) {
    step_op(world, "document_tabs", "when_closing_exit_ok_2");
}

#[then("a save-changes prompt identifies the part")]
fn then_closing_prompt_names_part(world: &mut BddWorld) {
    step_check(world, "document_tabs", "then_closing_prompt_names_part");
}

#[then("the prompt offers Yes, No and Cancel")]
fn then_closing_yes_no_cancel(world: &mut BddWorld) {
    step_check(world, "document_tabs", "then_closing_yes_no_cancel");
}

#[then("the prompt offers Yes, No and cancels")]
fn then_closing_yes_no_cancel_2(world: &mut BddWorld) {
    step_check(world, "document_tabs", "then_closing_yes_no_cancel_2");
}

#[then("its sketch remains listed in the model browser")]
fn then_closing_sketch_listed(world: &mut BddWorld) {
    step_check(world, "document_tabs", "then_closing_sketch_listed");
}

#[then("its sketch is listed in the model browser")]
fn then_closing_sketch_listed_2(world: &mut BddWorld) {
    step_check(world, "document_tabs", "then_closing_sketch_listed_2");
}
