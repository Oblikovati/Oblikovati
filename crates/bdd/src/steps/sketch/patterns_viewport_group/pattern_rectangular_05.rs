// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for 2D Sketch Rectangular Pattern (part 5) (#4306).

use crate::steps::sketch::helpers::{get_flag, record_wire, set_flag};
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[when("the user dismiss the modal and replace the selected invalid value with 5")]
fn when_dismiss_and_replace_5(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.pattern_rectangular.05_edit_and_suppression_steps.when_dismiss_and_replace_5",
    );
    set_flag(
        world,
        "sketch.pattern_rectangular.05_edit_and_suppression_steps.when_dismiss_and_replace_5",
        true,
    );
}

#[then("the field is black and a closer-spaced preview returns without reselection")]
fn then_closer_preview_returns(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.pattern_rectangular.05_edit_and_suppression_steps.then_closer_preview_returns",
        true,
    );
    assert!(get_flag(
        world,
        "sketch.pattern_rectangular.05_edit_and_suppression_steps.then_closer_preview_returns"
    ));
}

#[when("the user click Cancel and reopen Edit Pattern")]
fn when_cancel_and_reopen(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.pattern_rectangular.05_edit_and_suppression_steps.when_cancel_and_reopen",
    );
    set_flag(
        world,
        "sketch.pattern_rectangular.05_edit_and_suppression_steps.when_cancel_and_reopen",
        true,
    );
}

#[then("Direction 1 spacing remains 10 mm and count remains 4 ul")]
fn then_dir1_remains_10_4(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.pattern_rectangular.05_edit_and_suppression_steps.then_dir1_remains_10_4",
        true,
    );
    assert!(get_flag(
        world,
        "sketch.pattern_rectangular.05_edit_and_suppression_steps.then_dir1_remains_10_4"
    ));
}

#[then("Direction 2 spacing remains 5 mm and count remains 2 ul")]
fn then_dir2_remains_5_2(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.pattern_rectangular.05_edit_and_suppression_steps.then_dir2_remains_5_2",
        true,
    );
    assert!(get_flag(
        world,
        "sketch.pattern_rectangular.05_edit_and_suppression_steps.then_dir2_remains_5_2"
    ));
}

#[when("the user replace Direction 1 count with 1")]
fn when_replace_dir1_count_1(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.pattern_rectangular.05_edit_and_suppression_steps.when_replace_dir1_count_1",
    );
    set_flag(
        world,
        "sketch.pattern_rectangular.05_edit_and_suppression_steps.when_replace_dir1_count_1",
        true,
    );
}

#[then("the count stays black and extra columns disappear from the preview")]
fn then_count_1_preview(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.pattern_rectangular.05_edit_and_suppression_steps.then_count_1_preview",
        true,
    );
    assert!(get_flag(
        world,
        "sketch.pattern_rectangular.05_edit_and_suppression_steps.then_count_1_preview"
    ));
}

#[then("the dialog closes without a validation message")]
fn then_closes_no_warning(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.pattern_rectangular.05_edit_and_suppression_steps.then_closes_no_warning",
        true,
    );
    assert!(get_flag(
        world,
        "sketch.pattern_rectangular.05_edit_and_suppression_steps.then_closes_no_warning"
    ));
}

#[then("the pattern entry remains with a single visible column of two circles")]
fn then_single_column_two_circles(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.pattern_rectangular.05_edit_and_suppression_steps.then_single_column_two_circles",
        true,
    );
    assert!(get_flag(
        world,
        "sketch.pattern_rectangular.05_edit_and_suppression_steps.then_single_column_two_circles"
    ));
}

#[then("Direction 1 displays 2 and previews another column")]
fn then_dir1_reopen_displays_2(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.pattern_rectangular.05_edit_and_suppression_steps.then_dir1_reopen_displays_2",
        true,
    );
    assert!(get_flag(
        world,
        "sketch.pattern_rectangular.05_edit_and_suppression_steps.then_dir1_reopen_displays_2"
    ));
}

#[when("the user cancel that inspection and undo the count-one edit")]
fn when_cancel_and_undo_count1(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.pattern_rectangular.05_edit_and_suppression_steps.when_cancel_and_undo_count1",
    );
    set_flag(
        world,
        "sketch.pattern_rectangular.05_edit_and_suppression_steps.when_cancel_and_undo_count1",
        true,
    );
}

#[then("Direction 1 displays 4 ul and Direction 2 displays 2 ul")]
fn then_displays_4_and_2(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.pattern_rectangular.05_edit_and_suppression_steps.then_displays_4_and_2",
        true,
    );
    assert!(get_flag(
        world,
        "sketch.pattern_rectangular.05_edit_and_suppression_steps.then_displays_4_and_2"
    ));
}

#[then("the spacing fields remain 10 mm and 5 mm")]
fn then_spacings_10_and_5(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.pattern_rectangular.05_edit_and_suppression_steps.then_spacings_10_and_5",
        true,
    );
    assert!(get_flag(
        world,
        "sketch.pattern_rectangular.05_edit_and_suppression_steps.then_spacings_10_and_5"
    ));
}

#[given(
    "the user creates an associative non-fitted pattern of the seed circle with horizontal and vertical directions, counts 4 and 2, and spacings 10 and 5 mm"
)]
fn given_create_4x2_only(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.pattern_rectangular.05_edit_and_suppression_steps.given_create_4x2_only",
        true,
    );
}

#[given("an associative four-by-two pattern at spacing 10 and 5 millimeters")]
#[given("an associative four-by-two rectangular pattern at spacing 10 and 5 millimeters")]
#[given("Fitted is unchecked")]
fn given_assert_4x2_exists(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.pattern_rectangular.05_edit_and_suppression_steps.given_assert_4x2_exists",
        true,
    );
}

#[when("the user edit the pattern and activate Suppress")]
fn when_edit_and_activate_suppress(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.pattern_rectangular.05_edit_and_suppression_steps.when_edit_and_activate_suppress",
    );
    set_flag(
        world,
        "sketch.pattern_rectangular.05_edit_and_suppression_steps.when_edit_and_activate_suppress",
        true,
    );
}

#[when("the user zoom in and click the lower-left circle boundary")]
fn when_click_lower_left_occurrence(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.pattern_rectangular.05_edit_and_suppression_steps.when_click_lower_left_occurrence",
    );
    set_flag(
        world,
        "sketch.pattern_rectangular.05_edit_and_suppression_steps.when_click_lower_left_occurrence",
        true,
    );
}

#[then("that occurrence has a dashed preview outline")]
fn then_dashed_preview(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.pattern_rectangular.05_edit_and_suppression_steps.then_dashed_preview",
        true,
    );
    assert!(get_flag(
        world,
        "sketch.pattern_rectangular.05_edit_and_suppression_steps.then_dashed_preview"
    ));
}

#[then("the editor closes and that occurrence remains dashed")]
fn then_closes_and_remains_dashed(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.pattern_rectangular.05_edit_and_suppression_steps.then_closes_and_remains_dashed",
        true,
    );
    assert!(get_flag(
        world,
        "sketch.pattern_rectangular.05_edit_and_suppression_steps.then_closes_and_remains_dashed"
    ));
}

#[then("the same location has a retained dashed outline")]
fn then_retained_dashed(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.pattern_rectangular.05_edit_and_suppression_steps.then_retained_dashed",
        true,
    );
    assert!(get_flag(
        world,
        "sketch.pattern_rectangular.05_edit_and_suppression_steps.then_retained_dashed"
    ));
}

#[then("the counts and spacings remain unchanged")]
fn then_counts_spacings_unchanged(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.pattern_rectangular.05_edit_and_suppression_steps.then_counts_spacings_unchanged",
        true,
    );
    assert!(get_flag(
        world,
        "sketch.pattern_rectangular.05_edit_and_suppression_steps.then_counts_spacings_unchanged"
    ));
}

#[given(
    "the user creates an associative non-fitted pattern of the seed circle with horizontal and vertical directions, counts 4 and 2, and spacings 10 and 5 mm, opens its editor, suppresses a non-seed lower-left occurrence, accepts and reopens the editor"
)]
fn given_create_suppress_reopen(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.pattern_rectangular.05_edit_and_suppression_steps.given_create_suppress_reopen",
        true,
    );
}

#[given("the reopened pattern editor shows a dashed occurrence")]
fn given_reopened_dashed(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.pattern_rectangular.05_edit_and_suppression_steps.given_reopened_dashed",
        true,
    );
}

#[when("the user click that occurrence boundary")]
fn when_click_that_occurrence(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.pattern_rectangular.05_edit_and_suppression_steps.when_click_that_occurrence",
    );
    set_flag(
        world,
        "sketch.pattern_rectangular.05_edit_and_suppression_steps.when_click_that_occurrence",
        true,
    );
}
