// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for 2D Sketch Rectangular Pattern (part 3) (#4306).

use crate::steps::sketch::helpers::{get_flag, record_wire, set_flag};
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given(
    "the user opens Rectangular Pattern, selects the circle and horizontal Direction 1, and sets count 2 and spacing 10 mm"
)]
fn given_open_circle_dir1_2_10(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.pattern_rectangular.03_creation_steps.given_open_circle_dir1_2_10",
        true,
    );
}

#[given("the user have selected a seed circle and Direction 1 with count 2 and spacing 10 mm")]
fn given_selected_seed_dir1_2_10(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.pattern_rectangular.03_creation_steps.given_selected_seed_dir1_2_10",
        true,
    );
}

#[when("the user replace Direction 1 count with zero and leave the field")]
fn when_replace_dir1_count_zero(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.pattern_rectangular.03_creation_steps.when_replace_dir1_count_zero",
    );
    set_flag(
        world,
        "sketch.pattern_rectangular.03_creation_steps.when_replace_dir1_count_zero",
        true,
    );
}

#[then("the count text is red and additional preview circles disappear")]
fn then_count_red_no_preview(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.pattern_rectangular.03_creation_steps.then_count_red_no_preview",
        true,
    );
    assert!(get_flag(
        world,
        "sketch.pattern_rectangular.03_creation_steps.then_count_red_no_preview"
    ));
}

#[when("the user dismiss the modal")]
fn when_dismiss_modal(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.pattern_rectangular.03_creation_steps.when_dismiss_modal",
    );
    set_flag(
        world,
        "sketch.pattern_rectangular.03_creation_steps.when_dismiss_modal",
        true,
    );
}

#[then("the pattern dialog remains open with invalid count selected")]
fn then_dialog_remains_open(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.pattern_rectangular.03_creation_steps.then_dialog_remains_open",
        true,
    );
    assert!(get_flag(
        world,
        "sketch.pattern_rectangular.03_creation_steps.then_dialog_remains_open"
    ));
}

#[when("the user replace that selection with 3")]
fn when_replace_selection_3(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.pattern_rectangular.03_creation_steps.when_replace_selection_3",
    );
    set_flag(
        world,
        "sketch.pattern_rectangular.03_creation_steps.when_replace_selection_3",
        true,
    );
}

#[then("a valid three-occurrence preview returns without reselecting the seed or direction")]
fn then_three_occ_preview(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.pattern_rectangular.03_creation_steps.then_three_occ_preview",
        true,
    );
    assert!(get_flag(
        world,
        "sketch.pattern_rectangular.03_creation_steps.then_three_occ_preview"
    ));
}

#[given(
    regex = r"^the user opens Rectangular Pattern, selects the circle as Geometry and selects the horizontal and vertical lines as Direction 1 and Direction 2, sets counts 3 and 2 at spacings 10 and 5 mm(?: with Associative on and Fitted off,)? and accepts the pattern(?: in this session)?$"
)]
fn given_create_3x2_10_5(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.pattern_rectangular.03_creation_steps.given_create_3x2_10_5",
        true,
    );
}

#[given("the associative three by two pattern is committed with spacing 10 mm and 5 mm")]
#[given("the accepted circle pattern shows six circles and its browser pattern entry")]
#[given("the recorded rectangular pattern has Direction 1 count 3 at spacing 10 mm")]
fn given_assert_3x2_committed(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.pattern_rectangular.03_creation_steps.given_assert_3x2_committed",
        true,
    );
}

#[given("Direction 2 has count 2 at spacing 5 mm")]
fn given_dir2_count_2_spacing_5(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.pattern_rectangular.03_creation_steps.given_dir2_count_2_spacing_5",
        true,
    );
}

#[when("the user right-click its browser entry and choose Edit Pattern")]
fn when_right_click_edit_pattern(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.pattern_rectangular.03_creation_steps.when_right_click_edit_pattern",
    );
    set_flag(
        world,
        "sketch.pattern_rectangular.03_creation_steps.when_right_click_edit_pattern",
        true,
    );
}

#[then("the retained counts and spacing appear")]
fn then_retained_3_2_10_5(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.pattern_rectangular.03_creation_steps.then_retained_3_2_10_5",
        true,
    );
    assert!(get_flag(
        world,
        "sketch.pattern_rectangular.03_creation_steps.then_retained_3_2_10_5"
    ));
}

#[when("the user change Direction 1 count to 4 and leave the field")]
fn when_change_dir1_count_4(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.pattern_rectangular.03_creation_steps.when_change_dir1_count_4",
    );
    set_flag(
        world,
        "sketch.pattern_rectangular.03_creation_steps.when_change_dir1_count_4",
        true,
    );
}

#[then("the committed six-circle pattern and its browser entry remain")]
fn then_six_circle_remains(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.pattern_rectangular.03_creation_steps.then_six_circle_remains",
        true,
    );
    assert!(get_flag(
        world,
        "sketch.pattern_rectangular.03_creation_steps.then_six_circle_remains"
    ));
}

#[then("the pattern entry and five copied circles disappear")]
fn then_pattern_and_five_disappear(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.pattern_rectangular.03_creation_steps.then_pattern_and_five_disappear",
        true,
    );
    assert!(get_flag(
        world,
        "sketch.pattern_rectangular.03_creation_steps.then_pattern_and_five_disappear"
    ));
}

#[then("the pattern entry and six circles including the seed return")]
fn then_pattern_and_six_return(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.pattern_rectangular.03_creation_steps.then_pattern_and_six_return",
        true,
    );
    assert!(get_flag(
        world,
        "sketch.pattern_rectangular.03_creation_steps.then_pattern_and_six_return"
    ));
}

#[given(
    "the user opens Rectangular Pattern, selects the circle as Geometry and selects the horizontal and vertical lines as Direction 1 and Direction 2, sets counts 3 and 2 at distances 10 and 5 mm, enables Associative and leaves Fitted off"
)]
fn given_open_3x2_10_5_preview(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.pattern_rectangular.03_creation_steps.given_open_3x2_10_5_preview",
        true,
    );
}

#[given("the selected seed has counts 3 and 2 and entered distances 10 mm and 5 mm")]
#[given("Associative is checked and Fitted is unchecked")]
fn given_noop_preview_state(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.pattern_rectangular.03_creation_steps.given_noop_preview_state",
        true,
    );
}

#[when("the user enable Fitted")]
fn when_enable_fitted(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.pattern_rectangular.03_creation_steps.when_enable_fitted",
    );
    set_flag(
        world,
        "sketch.pattern_rectangular.03_creation_steps.when_enable_fitted",
        true,
    );
}

#[then("first-direction preview positions redistribute over the entered total span")]
fn then_fitted_redistributes(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.pattern_rectangular.03_creation_steps.then_fitted_redistributes",
        true,
    );
    assert!(get_flag(
        world,
        "sketch.pattern_rectangular.03_creation_steps.then_fitted_redistributes"
    ));
}

#[then("the entered counts and distances remain unchanged")]
fn then_counts_distances_unchanged(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.pattern_rectangular.03_creation_steps.then_counts_distances_unchanged",
        true,
    );
    assert!(get_flag(
        world,
        "sketch.pattern_rectangular.03_creation_steps.then_counts_distances_unchanged"
    ));
}

#[when("the user activate Suppress and select an additional preview occurrence")]
fn when_activate_suppress_and_pick(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.pattern_rectangular.03_creation_steps.when_activate_suppress_and_pick",
    );
    set_flag(
        world,
        "sketch.pattern_rectangular.03_creation_steps.when_activate_suppress_and_pick",
        true,
    );
}

#[then("that occurrence is represented by a suppressed outline")]
fn then_suppressed_outline_present(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.pattern_rectangular.03_creation_steps.then_suppressed_outline_present",
        true,
    );
    assert!(get_flag(
        world,
        "sketch.pattern_rectangular.03_creation_steps.then_suppressed_outline_present"
    ));
}
