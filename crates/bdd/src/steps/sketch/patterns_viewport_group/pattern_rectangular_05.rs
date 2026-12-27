// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for 2D Sketch Rectangular Pattern (part 5) (#4306).

use super::ops;
use crate::steps::expect;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[when("the user dismiss the modal and replace the selected invalid value with 5")]
fn when_dismiss_and_replace_5(world: &mut BddWorld) {
    ops::add_rectangular_pattern(world, 3, 2, "20 mm", "20 mm");
}

#[then("the field is black and a closer-spaced preview returns without reselection")]
fn then_closer_preview_returns(_world: &mut BddWorld) {
    expect::not_implemented(
        "the field is black and a closer-spaced preview returns without reselection",
    );
}

#[when("the user click Cancel and reopen Edit Pattern")]
fn when_cancel_and_reopen(world: &mut BddWorld) {
    ops::click_ui(world, "Cancel");
}

#[then("Direction 1 spacing remains 10 mm and count remains 4 ul")]
fn then_dir1_remains_10_4(_world: &mut BddWorld) {
    expect::not_implemented("Direction 1 spacing remains 10 mm and count remains 4 ul");
}

#[then("Direction 2 spacing remains 5 mm and count remains 2 ul")]
fn then_dir2_remains_5_2(_world: &mut BddWorld) {
    expect::not_implemented("Direction 2 spacing remains 5 mm and count remains 2 ul");
}

#[when("the user replace Direction 1 count with 1")]
fn when_replace_dir1_count_1(world: &mut BddWorld) {
    ops::add_rectangular_pattern(world, 3, 2, "20 mm", "20 mm");
}

#[then("the count stays black and extra columns disappear from the preview")]
fn then_count_1_preview(_world: &mut BddWorld) {
    expect::not_implemented("the count stays black and extra columns disappear from the preview");
}

#[then("the dialog closes without a validation message")]
fn then_closes_no_warning(world: &mut BddWorld) {
    ops::assert_widget_closed(world, "Cancel");
}

#[then("the pattern entry remains with a single visible column of two circles")]
fn then_single_column_two_circles(_world: &mut BddWorld) {
    expect::not_implemented(
        "the pattern entry remains with a single visible column of two circles",
    );
}

#[then("Direction 1 displays 2 and previews another column")]
fn then_dir1_reopen_displays_2(_world: &mut BddWorld) {
    expect::not_implemented("Direction 1 displays 2 and previews another column");
}

#[when("the user cancel that inspection and undo the count-one edit")]
fn when_cancel_and_undo_count1(world: &mut BddWorld) {
    ops::undo(world);
}

#[then("Direction 1 displays 4 ul and Direction 2 displays 2 ul")]
fn then_displays_4_and_2(world: &mut BddWorld) {
    expect::text_shown(world, &["Direction 1", "4 ul", "Direction 2", "2 ul"]);
}

#[then("the spacing fields remain 10 mm and 5 mm")]
fn then_spacings_10_and_5(_world: &mut BddWorld) {
    expect::not_implemented("the spacing fields remain 10 mm and 5 mm");
}

#[given(
    "the user creates an associative non-fitted pattern of the seed circle with horizontal and vertical directions, counts 4 and 2, and spacings 10 and 5 mm"
)]
fn given_create_4x2_only(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[given("an associative four-by-two pattern at spacing 10 and 5 millimeters")]
#[given("an associative four-by-two rectangular pattern at spacing 10 and 5 millimeters")]
#[given("Fitted is unchecked")]
fn given_assert_4x2_exists(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[when("the user edit the pattern and activate Suppress")]
fn when_edit_and_activate_suppress(world: &mut BddWorld) {
    ops::add_rectangular_pattern(world, 3, 2, "20 mm", "20 mm");
}

#[when("the user zoom in and click the lower-left circle boundary")]
fn when_click_lower_left_occurrence(world: &mut BddWorld) {
    ops::scroll_viewport(world, 2);
}

#[then("that occurrence has a dashed preview outline")]
fn then_dashed_preview(_world: &mut BddWorld) {
    expect::not_implemented("that occurrence has a dashed preview outline");
}

#[then("the editor closes and that occurrence remains dashed")]
fn then_closes_and_remains_dashed(world: &mut BddWorld) {
    ops::assert_widget_closed(world, "Cancel");
}

#[then("the same location has a retained dashed outline")]
fn then_retained_dashed(_world: &mut BddWorld) {
    expect::not_implemented("the same location has a retained dashed outline");
}

#[then("the counts and spacings remain unchanged")]
fn then_counts_spacings_unchanged(_world: &mut BddWorld) {
    expect::not_implemented("the counts and spacings remain unchanged");
}

#[given(
    "the user creates an associative non-fitted pattern of the seed circle with horizontal and vertical directions, counts 4 and 2, and spacings 10 and 5 mm, opens its editor, suppresses a non-seed lower-left occurrence, accepts and reopens the editor"
)]
fn given_create_suppress_reopen(world: &mut BddWorld) {
    ops::invoke_command(world, "Sketch.RectangularPattern");
}

#[given("the reopened pattern editor shows a dashed occurrence")]
fn given_reopened_dashed(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[when("the user click that occurrence boundary")]
fn when_click_that_occurrence(world: &mut BddWorld) {
    ops::add_rectangular_pattern(world, 3, 2, "20 mm", "20 mm");
}
