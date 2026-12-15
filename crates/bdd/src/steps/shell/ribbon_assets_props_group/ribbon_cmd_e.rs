// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Application / Shell Cucumber steps for `ribbon_cmd_e` (#4307).

use crate::{
    steps::shell::helpers::{step_check, step_op},
    world::BddWorld,
};
use cucumber::{given, then, when};

#[then("width is 50 and the preview changes")]
fn text19_width_50_preview_changed(world: &mut BddWorld) {
    step_check(world, "ribbon_cmd", "text19_width_50_preview_changed");
}

#[when("the user accepts Format Text")]
fn accept_format_text_dialog(world: &mut BddWorld) {
    step_op(world, "ribbon_cmd", "accept_format_text_dialog");
}

#[then("blue underlined characters remain on canvas")]
fn text19_blue_underlined_remain(world: &mut BddWorld) {
    step_check(world, "ribbon_cmd", "text19_blue_underlined_remain");
}

#[given("the formatted Text and model-value Text were finished and saved")]
#[given("the user accepts the formatting, finishes Sketch2 and saves the disposable document")]
fn text20_create_and_save_part6(world: &mut BddWorld) {
    step_op(world, "ribbon_cmd", "text20_create_and_save_part6");
}

#[when("the user closes Part6, reopen it and edit Sketch2 in the same application session")]
#[when(
    "the user closes the disposable document, reopens it and edits Sketch2 in the same application session"
)]
fn text20_close_reopen_edit_sketch2(world: &mut BddWorld) {
    step_op(world, "ribbon_cmd", "text20_close_reopen_edit_sketch2");
}

#[then("both text objects remain and the sketch shows 38 dimensions needed")]
fn text20_both_remain_with_38_dof(world: &mut BddWorld) {
    step_check(world, "ribbon_cmd", "text20_both_remain_with_38_dof");
}

#[when("the user reopens the blue Text editor and observe its settled state")]
fn text20_reopen_blue_text(world: &mut BddWorld) {
    step_op(world, "ribbon_cmd", "text20_reopen_blue_text");
}

#[then("height is 6.10 mm, width is 50 and the color swatch is blue")]
fn text20_height_width_color(world: &mut BddWorld) {
    step_check(world, "ribbon_cmd", "text20_height_width_color");
}

#[then("Bold, Italic and Underline are highlighted")]
fn text20_bold_italic_underline(world: &mut BddWorld) {
    step_check(world, "ribbon_cmd", "text20_bold_italic_underline");
}

#[then("the font field shows Tahoma rather than the earlier Arial preview")]
fn text20_font_is_tahoma(world: &mut BddWorld) {
    step_check(world, "ribbon_cmd", "text20_font_is_tahoma");
}

#[then("the saved text remains")]
fn text20_saved_text_remains(world: &mut BddWorld) {
    step_check(world, "ribbon_cmd", "text20_saved_text_remains");
}

#[given("alignment, spacing, numbering and diameter insertion are only previewed")]
#[given("those paragraph and symbol edits have not been accepted")]
fn text23_preview_paragraph_and_symbol(world: &mut BddWorld) {
    step_op(world, "ribbon_cmd", "text23_preview_paragraph_and_symbol");
}

#[when("the user clicks Cancel in Format Text")]
fn text23_click_cancel(world: &mut BddWorld) {
    step_op(world, "ribbon_cmd", "text23_click_cancel");
}

#[then("the saved unnumbered character content and placement return")]
fn text23_saved_content_returns(world: &mut BddWorld) {
    step_check(world, "ribbon_cmd", "text23_saved_content_returns");
}

#[then("the blue underline and linked 10.000 remain")]
fn text23_blue_underline_and_linked_remain(world: &mut BddWorld) {
    step_check(
        world,
        "ribbon_cmd",
        "text23_blue_underline_and_linked_remain",
    );
}

#[given("the existing fraction editor shows height 6.10 mm")]
#[given("the fraction editor shows height 6.10 mm")]
fn text37_open_fraction_height_610(world: &mut BddWorld) {
    step_op(world, "ribbon_cmd", "text37_open_fraction_height_610");
}

#[when("the user selects height, enter 0, and press Tab")]
fn text37_enter_zero_height(world: &mut BddWorld) {
    step_op(world, "ribbon_cmd", "text37_enter_zero_height");
}

#[then("the application requests a size greater than .01 mm")]
fn text37_height_warning_shown(world: &mut BddWorld) {
    step_check(world, "ribbon_cmd", "text37_height_warning_shown");
}

#[when("the user acknowledges the message, enter 6, and press Tab")]
fn text37_acknowledge_and_enter_6(world: &mut BddWorld) {
    step_op(world, "ribbon_cmd", "text37_acknowledge_and_enter_6");
}

#[then("the height display returns to 6.10 mm")]
fn text37_height_is_610(world: &mut BddWorld) {
    step_check(world, "ribbon_cmd", "text37_height_is_610");
}

#[then("the font field shows Arial")]
fn text37_font_is_arial(world: &mut BddWorld) {
    step_check(world, "ribbon_cmd", "text37_font_is_arial");
}

#[then("the fraction remains and Ready shows 47 dimensions needed")]
fn text37_fraction_remains_47_dof(world: &mut BddWorld) {
    step_check(world, "ribbon_cmd", "text37_fraction_remains_47_dof");
}

#[given("the existing blue Text is open in Format Text")]
#[given("the user reopens the blue Text in Format Text")]
fn existing_blue_text(world: &mut BddWorld) {
    step_op(world, "ribbon_cmd", "existing_blue_text");
}

#[when("the user replaces its content with the characters 1, slash, and 2")]
fn replace_with_fraction(world: &mut BddWorld) {
    step_op(world, "ribbon_cmd", "replace_with_fraction");
}

#[when("the user selects the fraction and click the enabled stack control")]
fn stack_selected_fraction(world: &mut BddWorld) {
    step_op(world, "ribbon_cmd", "stack_selected_fraction");
}

#[then("the preview displays 1 above 2")]
fn fraction_preview(world: &mut BddWorld) {
    step_check(world, "ribbon_cmd", "fraction_preview");
}

#[when("the user accepts the dialog")]
fn accept_stacked_fraction(world: &mut BddWorld) {
    step_op(world, "ribbon_cmd", "accept_stacked_fraction");
}

#[then("the stacked fraction remains and the status shows 35 dimensions needed")]
fn accepted_fraction(world: &mut BddWorld) {
    step_check(world, "ribbon_cmd", "accepted_fraction");
}

#[given("the existing fraction editor shows width 50")]
#[given("the user created a stacked fraction, reopened Format Text and set its width to 50")]
fn existing_narrow_fraction(world: &mut BddWorld) {
    step_op(world, "ribbon_cmd", "existing_narrow_fraction");
}

#[when("the user focuses width, select its value, enter 0, and press Tab")]
fn enter_invalid_width(world: &mut BddWorld) {
    step_op(world, "ribbon_cmd", "enter_invalid_width");
}

#[then("a separate out-of-expected-range warning appears")]
fn width_warning_is_separate(world: &mut BddWorld) {
    step_check(world, "ribbon_cmd", "width_warning_is_separate");
}

#[then("zero is selected for correction")]
fn zero_width_has_focus(world: &mut BddWorld) {
    step_check(world, "ribbon_cmd", "zero_width_has_focus");
}

#[when("the user enters 5 then 0 and press Tab")]
fn replace_invalid_width_without_reselecting(world: &mut BddWorld) {
    step_op(
        world,
        "ribbon_cmd",
        "replace_invalid_width_without_reselecting",
    );
}

#[then("width 50 is displayed without another warning")]
fn retained_width_without_warning(world: &mut BddWorld) {
    step_check(world, "ribbon_cmd", "retained_width_without_warning");
}

#[given("an accepted stacked fraction")]
#[given(
    "the user reopens that Text, replaces its content with 1/2, stacks the selected fraction and accepts it in this session"
)]
fn accepted_fraction_after_diameter(world: &mut BddWorld) {
    step_op(world, "ribbon_cmd", "accepted_fraction_after_diameter");
}

#[then("the previous AB diameter content returns")]
fn previous_diameter_returns(world: &mut BddWorld) {
    step_check(world, "ribbon_cmd", "previous_diameter_returns");
}

#[then("the stacked fraction returns with 35 dimensions needed")]
fn restored_fraction_returns(world: &mut BddWorld) {
    step_check(world, "ribbon_cmd", "restored_fraction_returns");
}

#[then("the linked Text remains 10.000")]
fn linked_dimension_still_displays(world: &mut BddWorld) {
    step_check(world, "ribbon_cmd", "linked_dimension_still_displays");
}

#[given("the existing stacked fraction is open in Format Text")]
#[given("the user reopens the stacked fraction in Format Text")]
fn open_styled_fraction(world: &mut BddWorld) {
    step_op(world, "ribbon_cmd", "open_styled_fraction");
}

#[when("the user creates and confirm inline preset name f")]
fn name_existing_fraction(world: &mut BddWorld) {
    step_op(world, "ribbon_cmd", "name_existing_fraction");
}
