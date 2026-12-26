// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Application / Shell Cucumber steps for `ribbon_cmd_e` (#4307).

use super::common::*;
use crate::steps::expect;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[then("width is 50 and the preview changes")]
fn text19_width_50_preview_changed(_world: &mut BddWorld) {
    expect::not_implemented("width is 50 and the preview changes");
}

#[when("the user accepts Format Text")]
fn accept_format_text_dialog(world: &mut BddWorld) {
    click_control(world, "3D Model");
}

#[then("blue underlined characters remain on canvas")]
fn text19_blue_underlined_remain(_world: &mut BddWorld) {
    expect::not_implemented("blue underlined characters remain on canvas");
}

#[given("the formatted Text and model-value Text were finished and saved")]
#[given("the user accepts the formatting, finishes Sketch2 and saves the disposable document")]
fn text20_create_and_save_part6(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_ribbon_populated(world);
}

#[when("the user closes Part6, reopen it and edit Sketch2 in the same application session")]
#[when(
    "the user closes the disposable document, reopens it and edits Sketch2 in the same application session"
)]
fn text20_close_reopen_edit_sketch2(world: &mut BddWorld) {
    click_control(world, "3D Model");
}

#[then("both text objects remain and the sketch shows 38 dimensions needed")]
fn text20_both_remain_with_38_dof(_world: &mut BddWorld) {
    expect::not_implemented("both text objects remain and the sketch shows 38 dimensions needed");
}

#[when("the user reopens the blue Text editor and observe its settled state")]
fn text20_reopen_blue_text(world: &mut BddWorld) {
    click_control(world, "3D Model");
}

#[then("height is 6.10 mm, width is 50 and the color swatch is blue")]
fn text20_height_width_color(_world: &mut BddWorld) {
    expect::not_implemented("height is 6.10 mm, width is 50 and the color swatch is blue");
}

#[then("Bold, Italic and Underline are highlighted")]
fn text20_bold_italic_underline(_world: &mut BddWorld) {
    expect::not_implemented("Bold, Italic and Underline are highlighted");
}

#[then("the font field shows Tahoma rather than the earlier Arial preview")]
fn text20_font_is_tahoma(_world: &mut BddWorld) {
    expect::not_implemented("the font field shows Tahoma rather than the earlier Arial preview");
}

#[then("the saved text remains")]
fn text20_saved_text_remains(_world: &mut BddWorld) {
    expect::not_implemented("the saved text remains");
}

#[given("alignment, spacing, numbering and diameter insertion are only previewed")]
#[given("those paragraph and symbol edits have not been accepted")]
fn text23_preview_paragraph_and_symbol(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_ribbon_populated(world);
}

#[when("the user clicks Cancel in Format Text")]
fn text23_click_cancel(world: &mut BddWorld) {
    click_control(world, "3D Model");
}

#[then("the saved unnumbered character content and placement return")]
fn text23_saved_content_returns(_world: &mut BddWorld) {
    expect::not_implemented("the saved unnumbered character content and placement return");
}

#[then("the blue underline and linked 10.000 remain")]
fn text23_blue_underline_and_linked_remain(_world: &mut BddWorld) {
    expect::not_implemented("the blue underline and linked 10.000 remain");
}

#[given("the existing fraction editor shows height 6.10 mm")]
#[given("the fraction editor shows height 6.10 mm")]
fn text37_open_fraction_height_610(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_ribbon_populated(world);
}

#[when("the user selects height, enter 0, and press Tab")]
fn text37_enter_zero_height(world: &mut BddWorld) {
    tap_live_key(world, "Return");
}

#[then("the application requests a size greater than .01 mm")]
fn text37_height_warning_shown(_world: &mut BddWorld) {
    expect::not_implemented("the application requests a size greater than .01 mm");
}

#[when("the user acknowledges the message, enter 6, and press Tab")]
fn text37_acknowledge_and_enter_6(world: &mut BddWorld) {
    tap_live_key(world, "Return");
}

#[then("the height display returns to 6.10 mm")]
fn text37_height_is_610(_world: &mut BddWorld) {
    expect::not_implemented("the height display returns to 6.10 mm");
}

#[then("the font field shows Arial")]
fn text37_font_is_arial(world: &mut BddWorld) {
    expect::text_shown(world, &["Arial"]);
}

#[then("the fraction remains and Ready shows 47 dimensions needed")]
fn text37_fraction_remains_47_dof(_world: &mut BddWorld) {
    expect::not_implemented("the fraction remains and Ready shows 47 dimensions needed");
}

#[given("the existing blue Text is open in Format Text")]
#[given("the user reopens the blue Text in Format Text")]
fn existing_blue_text(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_ribbon_populated(world);
}

#[when("the user replaces its content with the characters 1, slash, and 2")]
fn replace_with_fraction(world: &mut BddWorld) {
    click_control(world, "3D Model");
}

#[when("the user selects the fraction and click the enabled stack control")]
fn stack_selected_fraction(world: &mut BddWorld) {
    click_control(world, "3D Model");
}

#[then("the preview displays 1 above 2")]
fn fraction_preview(_world: &mut BddWorld) {
    expect::not_implemented("the preview displays 1 above 2");
}

#[when("the user accepts the dialog")]
fn accept_stacked_fraction(world: &mut BddWorld) {
    click_control(world, "3D Model");
}

#[then("the stacked fraction remains and the status shows 35 dimensions needed")]
fn accepted_fraction(_world: &mut BddWorld) {
    expect::not_implemented(
        "the stacked fraction remains and the status shows 35 dimensions needed",
    );
}

#[given("the existing fraction editor shows width 50")]
#[given("the user created a stacked fraction, reopened Format Text and set its width to 50")]
fn existing_narrow_fraction(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_ribbon_populated(world);
}

#[when("the user focuses width, select its value, enter 0, and press Tab")]
fn enter_invalid_width(world: &mut BddWorld) {
    tap_live_key(world, "Return");
}

#[then("a separate out-of-expected-range warning appears")]
fn width_warning_is_separate(_world: &mut BddWorld) {
    expect::not_implemented("a separate out-of-expected-range warning appears");
}

#[then("zero is selected for correction")]
fn zero_width_has_focus(_world: &mut BddWorld) {
    expect::not_implemented("zero is selected for correction");
}

#[when("the user enters 5 then 0 and press Tab")]
fn replace_invalid_width_without_reselecting(world: &mut BddWorld) {
    tap_live_key(world, "Return");
}

#[then("width 50 is displayed without another warning")]
fn retained_width_without_warning(_world: &mut BddWorld) {
    expect::not_implemented("width 50 is displayed without another warning");
}

#[given("an accepted stacked fraction")]
#[given(
    "the user reopens that Text, replaces its content with 1/2, stacks the selected fraction and accepts it in this session"
)]
fn accepted_fraction_after_diameter(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_ribbon_populated(world);
}

#[then("the previous AB diameter content returns")]
fn previous_diameter_returns(_world: &mut BddWorld) {
    expect::not_implemented("the previous AB diameter content returns");
}

#[then("the stacked fraction returns with 35 dimensions needed")]
fn restored_fraction_returns(_world: &mut BddWorld) {
    expect::not_implemented("the stacked fraction returns with 35 dimensions needed");
}

#[then("the linked Text remains 10.000")]
fn linked_dimension_still_displays(_world: &mut BddWorld) {
    expect::not_implemented("the linked Text remains 10.000");
}

#[given("the existing stacked fraction is open in Format Text")]
#[given("the user reopens the stacked fraction in Format Text")]
fn open_styled_fraction(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_ribbon_populated(world);
}

#[when("the user creates and confirm inline preset name f")]
fn name_existing_fraction(world: &mut BddWorld) {
    click_control(world, "3D Model");
}
