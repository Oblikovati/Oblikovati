// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for 2D Sketch Rectangular Pattern (part 5) (#4306).

use super::{
    circular_preview::Look,
    ops,
    pattern_panel::{self, RECTANGULAR},
    rectangular_setups::{self as setups, ORIGIN},
    rectangular_tool::{self as tool},
};
use crate::{
    steps::{
        expect,
        sketch::{panel_checks, shared_asserts::assert_entity_kind_count},
    },
    world::BddWorld,
};
use cucumber::{given, then, when};

#[when("the user dismiss the modal and replace the selected invalid value with 5")]
fn when_dismiss_and_replace_5(world: &mut BddWorld) {
    setups::dismiss_warning(world);
    tool::set_spacing(world, 1, "5");
}

#[then("the field is black and a closer-spaced preview returns without reselection")]
fn then_closer_preview_returns(world: &mut BddWorld) {
    ops::value_is_red(world, "Column spacing", false);
    tool::looks(
        world,
        ORIGIN,
        &[[0.5, 0.0], [1.0, 0.0], [1.5, 0.0]],
        Look::Copy,
    );
    tool::looks(world, ORIGIN, &[[3.0, 0.0]], Look::Nothing);
}

#[when("the user click Cancel and reopen Edit Pattern")]
fn when_cancel_and_reopen(world: &mut BddWorld) {
    pattern_panel::cancel(world);
    pattern_panel::edit(world, 1);
}

#[then("Direction 1 spacing remains 10 mm and count remains 4 ul")]
fn then_dir1_remains_10_4(world: &mut BddWorld) {
    panel_checks::number_is(world, "Column spacing", 10.0);
    panel_checks::number_is(world, "Columns", 4.0);
}

#[then("Direction 2 spacing remains 5 mm and count remains 2 ul")]
fn then_dir2_remains_5_2(world: &mut BddWorld) {
    panel_checks::number_is(world, "Row spacing", 5.0);
    panel_checks::number_is(world, "Rows", 2.0);
}

#[when("the user replace Direction 1 count with 1")]
fn when_replace_dir1_count_1(world: &mut BddWorld) {
    ops::set_field(world, "Columns", "1");
}

#[then("the count stays black and extra columns disappear from the preview")]
fn then_count_1_preview(world: &mut BddWorld) {
    ops::value_is_red(world, "Columns", false);
    panel_checks::number_is(world, "Columns", 1.0);
    tool::looks(world, ORIGIN, &[[1.0, 0.0]], Look::Nothing);
    tool::looks(world, ORIGIN, &[[0.0, 0.5]], Look::Copy);
}

#[then("the dialog closes without a validation message")]
fn then_closes_no_warning(world: &mut BddWorld) {
    expect::panel_open(world, &[RECTANGULAR], false);
    expect::text_absent(world, &["expected range"]);
}

#[then("the pattern entry remains with a single visible column of two circles")]
fn then_single_column_two_circles(world: &mut BddWorld) {
    assert_entity_kind_count(world, "circle", 2);
    tool::has_circle(world, [0.0, 0.5]);
    expect::browser_rows(world, &["Rectangular Pattern1"], true);
}

#[then("Direction 1 displays 2 and previews another column")]
fn then_dir1_reopen_displays_2(world: &mut BddWorld) {
    panel_checks::number_is(world, "Columns", 2.0);
    tool::looks(world, ORIGIN, &[[1.0, 0.0]], Look::Copy);
}

#[when("the user cancel that inspection and undo the count-one edit")]
fn when_cancel_and_undo_count1(world: &mut BddWorld) {
    pattern_panel::cancel(world);
    ops::undo(world);
}

#[then("Direction 1 displays 4 ul and Direction 2 displays 2 ul")]
fn then_displays_4_and_2(world: &mut BddWorld) {
    panel_checks::number_is(world, "Columns", 4.0);
    panel_checks::number_is(world, "Rows", 2.0);
}

#[then("the spacing fields remain 10 mm and 5 mm")]
fn then_spacings_10_and_5(world: &mut BddWorld) {
    panel_checks::number_is(world, "Column spacing", 10.0);
    panel_checks::number_is(world, "Row spacing", 5.0);
}

#[given(
    "the user creates an associative non-fitted pattern of the seed circle with horizontal and vertical directions, counts 4 and 2, and spacings 10 and 5 mm"
)]
fn given_create_4x2_only(world: &mut BddWorld) {
    tool::create(world, setups::FOUR_BY_TWO);
}

#[given("an associative four-by-two pattern at spacing 10 and 5 millimeters")]
#[given("an associative four-by-two rectangular pattern at spacing 10 and 5 millimeters")]
#[given("Fitted is unchecked")]
fn given_assert_4x2_exists(world: &mut BddWorld) {
    assert_entity_kind_count(world, "circle", 8);
    expect::browser_rows(world, &["Rectangular Pattern1"], true);
    tool::has_circle(world, [3.0, 0.5]);
}

#[when("the user edit the pattern and activate Suppress")]
fn when_edit_and_activate_suppress(world: &mut BddWorld) {
    pattern_panel::edit(world, 1);
    ops::click_ui(world, "Suppress");
}

#[when("the user zoom in and click the lower-left circle boundary")]
fn when_click_lower_left_occurrence(world: &mut BddWorld) {
    tool::click_copy(world, ORIGIN, [1.0, 0.0]);
}

#[then("that occurrence has a dashed preview outline")]
fn then_dashed_preview(world: &mut BddWorld) {
    tool::looks(world, ORIGIN, &[[1.0, 0.0]], Look::LeftOut);
}

#[then("the editor closes and that occurrence remains dashed")]
fn then_closes_and_remains_dashed(world: &mut BddWorld) {
    expect::panel_open(world, &[RECTANGULAR], false);
    assert_entity_kind_count(world, "circle", 7);
    tool::looks(world, ORIGIN, &[[1.0, 0.0]], Look::LeftOut);
}

#[then("the same location has a retained dashed outline")]
fn then_retained_dashed(world: &mut BddWorld) {
    tool::looks(world, ORIGIN, &[[1.0, 0.0]], Look::LeftOut);
}

#[then("the counts and spacings remain unchanged")]
fn then_counts_spacings_unchanged(world: &mut BddWorld) {
    panel_checks::number_is(world, "Columns", 4.0);
    panel_checks::number_is(world, "Rows", 2.0);
    panel_checks::number_is(world, "Column spacing", 10.0);
    panel_checks::number_is(world, "Row spacing", 5.0);
}

#[given(
    "the user creates an associative non-fitted pattern of the seed circle with horizontal and vertical directions, counts 4 and 2, and spacings 10 and 5 mm, opens its editor, suppresses a non-seed lower-left occurrence, accepts and reopens the editor"
)]
fn given_create_suppress_reopen(world: &mut BddWorld) {
    tool::create(world, setups::FOUR_BY_TWO);
    pattern_panel::edit(world, 1);
    ops::click_ui(world, "Suppress");
    tool::click_copy(world, ORIGIN, [1.0, 0.0]);
    pattern_panel::accept(world);
    pattern_panel::edit(world, 1);
}

#[given("the reopened pattern editor shows a dashed occurrence")]
fn given_reopened_dashed(world: &mut BddWorld) {
    expect::panel_open(world, &[RECTANGULAR], true);
    tool::looks(world, ORIGIN, &[[1.0, 0.0]], Look::LeftOut);
}

#[when("the user click that occurrence boundary")]
fn when_click_that_occurrence(world: &mut BddWorld) {
    tool::click_copy(world, ORIGIN, [1.0, 0.0]);
}
