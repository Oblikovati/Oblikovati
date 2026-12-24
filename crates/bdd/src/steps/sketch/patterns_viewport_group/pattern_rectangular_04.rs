// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for 2D Sketch Rectangular Pattern (part 4) (#4306).

use super::ops;
use crate::steps::expect;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[then("that occurrence remains suppressed at its redistributed position")]
fn then_remains_suppressed(_world: &mut BddWorld) {
    expect::not_implemented("that occurrence remains suppressed at its redistributed position");
}

#[when("the user select its suppressed outline again")]
fn when_select_suppressed_again(world: &mut BddWorld) {
    ops::add_rectangular_pattern(world, 3, 2, "20 mm", "20 mm");
}

#[then("its continuous preview returns")]
fn then_continuous_preview_returns(_world: &mut BddWorld) {
    expect::not_implemented("its continuous preview returns");
}

#[when("the user open Edit Pattern and replace Direction 1 count with 4")]
fn when_edit_pattern_dir1_4(world: &mut BddWorld) {
    ops::add_rectangular_pattern(world, 3, 2, "20 mm", "20 mm");
}

#[then("the preview includes an additional column")]
fn then_preview_additional_col(_world: &mut BddWorld) {
    expect::not_implemented("the preview includes an additional column");
}

#[then("the edit dialog closes")]
fn then_edit_dialog_closes(world: &mut BddWorld) {
    ops::assert_widget_closed(world, "Cancel");
}

#[then("Direction 1 count is 4 ul and spacing is 10 mm")]
fn then_dir1_4_10(_world: &mut BddWorld) {
    expect::not_implemented("Direction 1 count is 4 ul and spacing is 10 mm");
}

#[then("Direction 2 count is 2 ul and spacing is 5 mm")]
fn then_dir2_2_5(_world: &mut BddWorld) {
    expect::not_implemented("Direction 2 count is 2 ul and spacing is 5 mm");
}

#[then("the accepted pattern remains in the sketch")]
fn then_pattern_remains(_world: &mut BddWorld) {
    expect::not_implemented("the accepted pattern remains in the sketch");
}

#[when("Rectangular Pattern is opened and the circle is selected as geometry")]
fn when_open_pattern_select_circle(world: &mut BddWorld) {
    ops::add_rectangular_pattern(world, 3, 2, "20 mm", "20 mm");
}

#[then("both direction count and spacing columns are disabled and OK is unavailable")]
fn then_both_dirs_disabled(_world: &mut BddWorld) {
    expect::not_implemented(
        "both direction count and spacing columns are disabled and OK is unavailable",
    );
}

#[when("the straight segment is selected as Direction 1")]
fn when_select_dir1_segment(world: &mut BddWorld) {
    ops::add_rectangular_pattern(world, 3, 2, "20 mm", "20 mm");
}

#[then("Direction 1 is enabled with count 2 and spacing 10 mm")]
fn then_dir1_enabled_2_10(world: &mut BddWorld) {
    expect::widget_enabled(world, &["Direction 1"], true);
    expect::text_shown(world, &["count", "2", "spacing", "10 mm"]);
}

#[then("one additional circle is previewed and OK is available")]
fn then_one_additional_preview(_world: &mut BddWorld) {
    expect::not_implemented("one additional circle is previewed and OK is available");
}

#[then("Direction 2 remains unset with its fields disabled")]
fn then_dir2_unset(_world: &mut BddWorld) {
    expect::not_implemented("Direction 2 remains unset with its fields disabled");
}

#[given(
    "the user creates an associative non-fitted pattern of the seed circle with horizontal and vertical directions, counts 4 and 2, and spacings 10 and 5 mm, finishes the sketch, saves and closes the working native document"
)]
fn given_create_4x2_save_close(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[given("a document with the edited pattern has been saved and closed")]
fn given_saved_and_closed(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[when("the user reopen the document from disk and edit its sketch")]
fn when_reopen_and_edit(world: &mut BddWorld) {
    ops::add_rectangular_pattern(world, 3, 2, "20 mm", "20 mm");
}

#[then(
    "the editor shows Direction 1 count 4 ul and spacing 10 mm; Direction 2 count 2 ul and spacing 5 mm; Associative checked and Fitted unchecked"
)]
fn then_editor_4_10_2_5(_world: &mut BddWorld) {
    expect::not_implemented(
        "the editor shows Direction 1 count 4 ul and spacing 10 mm; Direction 2 count 2 ul and spacing 5 mm; Associative checked and Fitted unchecked",
    );
}

#[then("the preview shows the four by two circle preview")]
fn then_preview_4x2(_world: &mut BddWorld) {
    expect::not_implemented("the preview shows the four by two circle preview");
}

#[given(
    "the user creates an associative non-fitted pattern of the seed circle with horizontal and vertical directions, counts 4 and 2, and spacings 10 and 5 mm and reopens its editor"
)]
fn given_create_4x2_reopen(world: &mut BddWorld) {
    ops::invoke_command(world, "Sketch.RectangularPattern");
}

#[given("the rectangular pattern has counts 4 and 2 with spacings 10 mm and 5 mm")]
#[given("a rectangular pattern has counts 4 and 2 with spacings 10 mm and 5 mm")]
fn given_editor_has_4x2(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[when("the user replace Direction 1 spacing with 0")]
fn when_replace_dir1_spacing_0(world: &mut BddWorld) {
    ops::add_rectangular_pattern(world, 3, 2, "20 mm", "20 mm");
}

#[then("the spacing field is red and additional preview circles disappear")]
fn then_spacing_red_no_preview(_world: &mut BddWorld) {
    expect::not_implemented("the spacing field is red and additional preview circles disappear");
}
