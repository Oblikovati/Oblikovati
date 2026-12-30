// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for 2D Sketch Rectangular Pattern (part 4) (#4306).

use super::{
    circular_preview::Look,
    ops,
    pattern_panel::{self, RECTANGULAR},
    rectangular_setups::{self as setups, ORIGIN},
    rectangular_tool::{self as tool, Axis, Seed},
};
use crate::{
    steps::{
        expect,
        sketch::{panel_checks, shared},
    },
    world::BddWorld,
};
use cucumber::{given, then, when};

#[then("that occurrence remains suppressed at its redistributed position")]
fn then_remains_suppressed(world: &mut BddWorld) {
    tool::looks(world, ORIGIN, &[[2.0, 0.0]], Look::LeftOut);
    tool::looks(world, ORIGIN, &[[1.0, 0.0]], Look::Copy);
}

#[when("the user select its suppressed outline again")]
fn when_select_suppressed_again(world: &mut BddWorld) {
    tool::click_copy(world, ORIGIN, [2.0, 0.0]);
}

#[then("its continuous preview returns")]
fn then_continuous_preview_returns(world: &mut BddWorld) {
    tool::looks(world, ORIGIN, &[[2.0, 0.0]], Look::Copy);
}

#[when("the user open Edit Pattern and replace Direction 1 count with 4")]
fn when_edit_pattern_dir1_4(world: &mut BddWorld) {
    pattern_panel::edit(world, 1);
    ops::set_field(world, "Columns", "4");
}

#[then("the preview includes an additional column")]
fn then_preview_additional_col(world: &mut BddWorld) {
    tool::looks(world, ORIGIN, &[[3.0, 0.0], [3.0, 0.5]], Look::Copy);
}

#[then("the edit dialog closes")]
fn then_edit_dialog_closes(world: &mut BddWorld) {
    expect::panel_open(world, &[RECTANGULAR], false);
}

#[then("Direction 1 count is 4 ul and spacing is 10 mm")]
fn then_dir1_4_10(world: &mut BddWorld) {
    panel_checks::number_is(world, "Columns", 4.0);
    panel_checks::number_is(world, "Column spacing", 10.0);
}

#[then("Direction 2 count is 2 ul and spacing is 5 mm")]
fn then_dir2_2_5(world: &mut BddWorld) {
    panel_checks::number_is(world, "Rows", 2.0);
    panel_checks::number_is(world, "Row spacing", 5.0);
}

#[then("the accepted pattern remains in the sketch")]
fn then_pattern_remains(world: &mut BddWorld) {
    expect::panel_open(world, &["Rectangular Pattern"], false);
    panel_checks::browser_has(world, "Rectangular Pattern", true);
}

#[when("Rectangular Pattern is opened and the circle is selected as geometry")]
fn when_open_pattern_select_circle(world: &mut BddWorld) {
    tool::open(world);
    tool::pick_seed(world, Seed::Circle(ORIGIN));
}

#[then("both direction count and spacing columns are disabled and OK is unavailable")]
fn then_both_dirs_disabled(world: &mut BddWorld) {
    expect::field_enabled(world, "Columns", false);
    expect::field_enabled(world, "Column spacing", false);
    expect::field_enabled(world, "Rows", false);
    expect::field_enabled(world, "Row spacing", false);
    expect::widget_enabled(world, &["OK"], false);
}

#[when("the straight segment is selected as Direction 1")]
fn when_select_dir1_segment(world: &mut BddWorld) {
    tool::pick_direction(world, 1, Axis::X);
}

#[then("Direction 1 is enabled with count 2 and spacing 10 mm")]
fn then_dir1_enabled_2_10(world: &mut BddWorld) {
    expect::field_enabled(world, "Columns", true);
    expect::field_enabled(world, "Column spacing", true);
    tool::shows(world, 1, [2.0, 10.0]);
}

#[then("one additional circle is previewed and OK is available")]
fn then_one_additional_preview(world: &mut BddWorld) {
    tool::looks(world, ORIGIN, &[[1.0, 0.0]], Look::Copy);
    tool::looks(world, ORIGIN, &[[2.0, 0.0]], Look::Nothing);
    expect::widget_enabled(world, &["OK"], true);
}

#[then("Direction 2 remains unset with its fields disabled")]
fn then_dir2_unset(world: &mut BddWorld) {
    expect::field_enabled(world, "Rows", false);
    expect::field_enabled(world, "Row spacing", false);
}

#[given(
    "the user creates an associative non-fitted pattern of the seed circle with horizontal and vertical directions, counts 4 and 2, and spacings 10 and 5 mm, finishes the sketch, saves and closes the working native document"
)]
fn given_create_4x2_save_close(world: &mut BddWorld) {
    tool::create(world, setups::FOUR_BY_TWO);
    shared::finish_and_save(world);
}

#[given("a document with the edited pattern has been saved and closed")]
fn given_saved_and_closed(world: &mut BddWorld) {
    // The next step closes the document, because it needs the name of the file.
    expect::text_absent(world, &["Finish Sketch"]);
}

#[when("the user reopen the document from disk and edit its sketch")]
fn when_reopen_and_edit(world: &mut BddWorld) {
    shared::close_and_reopen(world, "Sketch1");
}

#[then(
    "the editor shows Direction 1 count 4 ul and spacing 10 mm; Direction 2 count 2 ul and spacing 5 mm; Associative checked and Fitted unchecked"
)]
fn then_editor_4_10_2_5(world: &mut BddWorld) {
    tool::shows(world, 1, [4.0, 10.0]);
    tool::shows(world, 2, [2.0, 5.0]);
    expect::widget_checked(world, &["Associative"], true);
    expect::widget_checked(world, &["Fitted"], false);
}

#[then("the preview shows the four by two circle preview")]
fn then_preview_4x2(world: &mut BddWorld) {
    tool::looks(
        world,
        ORIGIN,
        &[[1.0, 0.0], [2.0, 0.0], [3.0, 0.0]],
        Look::Copy,
    );
    tool::looks(
        world,
        ORIGIN,
        &[[0.0, 0.5], [1.0, 0.5], [2.0, 0.5], [3.0, 0.5]],
        Look::Copy,
    );
}

#[given(
    "the user creates an associative non-fitted pattern of the seed circle with horizontal and vertical directions, counts 4 and 2, and spacings 10 and 5 mm and reopens its editor"
)]
fn given_create_4x2_reopen(world: &mut BddWorld) {
    tool::create(world, setups::FOUR_BY_TWO);
    pattern_panel::edit(world, 1);
}

#[given("the rectangular pattern has counts 4 and 2 with spacings 10 mm and 5 mm")]
#[given("a rectangular pattern has counts 4 and 2 with spacings 10 mm and 5 mm")]
fn given_editor_has_4x2(world: &mut BddWorld) {
    tool::shows(world, 1, [4.0, 10.0]);
    tool::shows(world, 2, [2.0, 5.0]);
}

#[when("the user replace Direction 1 spacing with 0")]
fn when_replace_dir1_spacing_0(world: &mut BddWorld) {
    tool::set_spacing(world, 1, "0");
}

#[then("the spacing field is red and additional preview circles disappear")]
fn then_spacing_red_no_preview(world: &mut BddWorld) {
    ops::value_is_red(world, "Column spacing", true);
    tool::looks(world, ORIGIN, &[[1.0, 0.0], [2.0, 0.0]], Look::Nothing);
}
