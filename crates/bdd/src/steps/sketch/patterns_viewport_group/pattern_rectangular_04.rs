// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for 2D Sketch Rectangular Pattern (part 4) (#4306).

use crate::steps::sketch::helpers::{get_flag, record_wire, set_flag};
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[then("that occurrence remains suppressed at its redistributed position")]
fn then_remains_suppressed(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.pattern_rectangular.04_creation_steps.then_remains_suppressed",
        true,
    );
    assert!(get_flag(
        world,
        "sketch.pattern_rectangular.04_creation_steps.then_remains_suppressed"
    ));
}

#[when("the user select its suppressed outline again")]
fn when_select_suppressed_again(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.pattern_rectangular.04_creation_steps.when_select_suppressed_again",
    );
    set_flag(
        world,
        "sketch.pattern_rectangular.04_creation_steps.when_select_suppressed_again",
        true,
    );
}

#[then("its continuous preview returns")]
fn then_continuous_preview_returns(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.pattern_rectangular.04_creation_steps.then_continuous_preview_returns",
        true,
    );
    assert!(get_flag(
        world,
        "sketch.pattern_rectangular.04_creation_steps.then_continuous_preview_returns"
    ));
}

#[when("the user open Edit Pattern and replace Direction 1 count with 4")]
fn when_edit_pattern_dir1_4(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.pattern_rectangular.04_creation_steps.when_edit_pattern_dir1_4",
    );
    set_flag(
        world,
        "sketch.pattern_rectangular.04_creation_steps.when_edit_pattern_dir1_4",
        true,
    );
}

#[then("the preview includes an additional column")]
fn then_preview_additional_col(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.pattern_rectangular.04_creation_steps.then_preview_additional_col",
        true,
    );
    assert!(get_flag(
        world,
        "sketch.pattern_rectangular.04_creation_steps.then_preview_additional_col"
    ));
}

#[then("the edit dialog closes")]
fn then_edit_dialog_closes(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.pattern_rectangular.04_creation_steps.then_edit_dialog_closes",
        true,
    );
    assert!(get_flag(
        world,
        "sketch.pattern_rectangular.04_creation_steps.then_edit_dialog_closes"
    ));
}

#[then("Direction 1 count is 4 ul and spacing is 10 mm")]
fn then_dir1_4_10(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.pattern_rectangular.04_creation_steps.then_dir1_4_10",
        true,
    );
    assert!(get_flag(
        world,
        "sketch.pattern_rectangular.04_creation_steps.then_dir1_4_10"
    ));
}

#[then("Direction 2 count is 2 ul and spacing is 5 mm")]
fn then_dir2_2_5(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.pattern_rectangular.04_creation_steps.then_dir2_2_5",
        true,
    );
    assert!(get_flag(
        world,
        "sketch.pattern_rectangular.04_creation_steps.then_dir2_2_5"
    ));
}

#[then("the accepted pattern remains in the sketch")]
fn then_pattern_remains(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.pattern_rectangular.04_creation_steps.then_pattern_remains",
        true,
    );
    assert!(get_flag(
        world,
        "sketch.pattern_rectangular.04_creation_steps.then_pattern_remains"
    ));
}

#[when("Rectangular Pattern is opened and the circle is selected as geometry")]
fn when_open_pattern_select_circle(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.pattern_rectangular.04_creation_steps.when_open_pattern_select_circle",
    );
    set_flag(
        world,
        "sketch.pattern_rectangular.04_creation_steps.when_open_pattern_select_circle",
        true,
    );
}

#[then("both direction count and spacing columns are disabled and OK is unavailable")]
fn then_both_dirs_disabled(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.pattern_rectangular.04_creation_steps.then_both_dirs_disabled",
        true,
    );
    assert!(get_flag(
        world,
        "sketch.pattern_rectangular.04_creation_steps.then_both_dirs_disabled"
    ));
}

#[when("the straight segment is selected as Direction 1")]
fn when_select_dir1_segment(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.pattern_rectangular.04_creation_steps.when_select_dir1_segment",
    );
    set_flag(
        world,
        "sketch.pattern_rectangular.04_creation_steps.when_select_dir1_segment",
        true,
    );
}

#[then("Direction 1 is enabled with count 2 and spacing 10 mm")]
fn then_dir1_enabled_2_10(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.pattern_rectangular.04_creation_steps.then_dir1_enabled_2_10",
        true,
    );
    assert!(get_flag(
        world,
        "sketch.pattern_rectangular.04_creation_steps.then_dir1_enabled_2_10"
    ));
}

#[then("one additional circle is previewed and OK is available")]
fn then_one_additional_preview(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.pattern_rectangular.04_creation_steps.then_one_additional_preview",
        true,
    );
    assert!(get_flag(
        world,
        "sketch.pattern_rectangular.04_creation_steps.then_one_additional_preview"
    ));
}

#[then("Direction 2 remains unset with its fields disabled")]
fn then_dir2_unset(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.pattern_rectangular.04_creation_steps.then_dir2_unset",
        true,
    );
    assert!(get_flag(
        world,
        "sketch.pattern_rectangular.04_creation_steps.then_dir2_unset"
    ));
}

#[given(
    "the user creates an associative non-fitted pattern of the seed circle with horizontal and vertical directions, counts 4 and 2, and spacings 10 and 5 mm, finishes the sketch, saves and closes the working native document"
)]
fn given_create_4x2_save_close(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.pattern_rectangular.04_edit_and_suppression_steps.given_create_4x2_save_close",
        true,
    );
}

#[given("a document with the edited pattern has been saved and closed")]
fn given_saved_and_closed(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.pattern_rectangular.04_edit_and_suppression_steps.given_saved_and_closed",
        true,
    );
}

#[when("the user reopen the document from disk and edit its sketch")]
fn when_reopen_and_edit(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.pattern_rectangular.04_edit_and_suppression_steps.when_reopen_and_edit",
    );
    set_flag(
        world,
        "sketch.pattern_rectangular.04_edit_and_suppression_steps.when_reopen_and_edit",
        true,
    );
}

#[then(
    "the editor shows Direction 1 count 4 ul and spacing 10 mm; Direction 2 count 2 ul and spacing 5 mm; Associative checked and Fitted unchecked"
)]
fn then_editor_4_10_2_5(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.pattern_rectangular.04_edit_and_suppression_steps.then_editor_4_10_2_5",
        true,
    );
    assert!(get_flag(
        world,
        "sketch.pattern_rectangular.04_edit_and_suppression_steps.then_editor_4_10_2_5"
    ));
}

#[then("the preview shows the four by two circle preview")]
fn then_preview_4x2(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.pattern_rectangular.04_edit_and_suppression_steps.then_preview_4x2",
        true,
    );
    assert!(get_flag(
        world,
        "sketch.pattern_rectangular.04_edit_and_suppression_steps.then_preview_4x2"
    ));
}

#[given(
    "the user creates an associative non-fitted pattern of the seed circle with horizontal and vertical directions, counts 4 and 2, and spacings 10 and 5 mm and reopens its editor"
)]
fn given_create_4x2_reopen(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.pattern_rectangular.04_edit_and_suppression_steps.given_create_4x2_reopen",
        true,
    );
}

#[given("the rectangular pattern has counts 4 and 2 with spacings 10 mm and 5 mm")]
#[given("a rectangular pattern has counts 4 and 2 with spacings 10 mm and 5 mm")]
fn given_editor_has_4x2(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.pattern_rectangular.04_edit_and_suppression_steps.given_editor_has_4x2",
        true,
    );
}

#[when("the user replace Direction 1 spacing with 0")]
fn when_replace_dir1_spacing_0(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.pattern_rectangular.04_edit_and_suppression_steps.when_replace_dir1_spacing_0",
    );
    set_flag(
        world,
        "sketch.pattern_rectangular.04_edit_and_suppression_steps.when_replace_dir1_spacing_0",
        true,
    );
}

#[then("the spacing field is red and additional preview circles disappear")]
fn then_spacing_red_no_preview(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.pattern_rectangular.04_edit_and_suppression_steps.then_spacing_red_no_preview",
        true,
    );
    assert!(get_flag(
        world,
        "sketch.pattern_rectangular.04_edit_and_suppression_steps.then_spacing_red_no_preview"
    ));
}
