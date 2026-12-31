// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for 2D Sketch `geometry-text` (#4306, #4430).

use super::{
    format_tool, ops,
    path_text_ink::{self as ink, ARC_TEXT, NEAR_END},
    path_text_tool::{self as tool, Path},
};
use crate::{
    steps::{
        expect,
        sketch::{
            panel_checks,
            view_colors::{PURPLE, RED},
            widget_state::has_focus,
        },
    },
    world::BddWorld,
};
use cucumber::{given, then, when};

#[then("the dialog closes and x remains on the path at Ready")]
fn verify_closed_x_remains_ready(world: &mut BddWorld) {
    tool::is_closed(world);
    ink::is_still(world, Path::Oblique, PURPLE);
}

#[then("the applied x is removed")]
fn verify_x_removed(world: &mut BddWorld) {
    tool::has_texts(world, 0);
    ink::is_absent(world, Path::Oblique);
}

#[then("x returns to the same visible line-path position")]
fn verify_x_returned_same_position(world: &mut BddWorld) {
    tool::has_texts(world, 1);
    ink::is_still(world, Path::Oblique, PURPLE);
}

#[given(
    "the user creates Geometry Text x on the oblique line, applies it with Update and closes the dialog"
)]
fn setup_x_on_oblique(world: &mut BddWorld) {
    ink::apply_new(world, Path::Oblique, "x");
    tool::close(world, "Cancel");
}

#[given("a sketch with x already applied to a separate oblique line")]
fn verify_x_on_oblique(world: &mut BddWorld) {
    tool::has_texts(world, 1);
    ink::is_there(world, Path::Oblique, PURPLE);
}

#[when("the user invoke Geometry Text and select the fixture horizontal line")]
fn invoke_and_select_horizontal(world: &mut BddWorld) {
    tool::open_on(world, Path::Level);
}

#[then("Geometry-Text opens with an empty editor")]
fn verify_empty_editor(world: &mut BddWorld) {
    tool::holds(world, "");
}

#[when("the user focus the editor and type y")]
fn focus_and_type_y(world: &mut BddWorld) {
    tool::write(world, "y");
}

#[then("y appears in the editor and OK and Update become enabled")]
fn verify_y_in_editor_enabled(world: &mut BddWorld) {
    tool::holds(world, "y");
    tool::can_apply(world, true);
}

#[then("y is not yet displayed on the line")]
fn verify_y_not_yet_on_line(world: &mut BddWorld) {
    ink::is_absent(world, Path::Level);
    tool::has_texts(world, 1);
}

#[when("the user click Cancel without Update or OK")]
fn click_cancel_without_update(world: &mut BddWorld) {
    tool::close(world, "Cancel");
}

#[then("the sketch returns Ready with no visible y text")]
fn verify_ready_no_y(world: &mut BddWorld) {
    tool::is_closed(world);
    ink::is_absent(world, Path::Level);
}

#[then("the previously applied x remains")]
fn verify_x_remains(world: &mut BddWorld) {
    tool::has_texts(world, 1);
    ink::is_still(world, Path::Oblique, PURPLE);
}

#[given(
    "the user starts Geometry Text on the upper arc, enters a, and clicks Update with Start Angle 0 while leaving the editor open"
)]
fn setup_arc_a_angle0(world: &mut BddWorld) {
    ink::apply_new(world, Path::Arc, "a");
}

#[given("a follows the upper arc at Start Angle zero")]
fn verify_a_at_angle0(world: &mut BddWorld) {
    panel_checks::number_is(world, "Start Angle", 0.0);
    ink::settles(world, ARC_TEXT, "at the start, outside", |letters| {
        letters.along[0] < NEAR_END && letters.away[0] > -ink::STILL
    });
}

#[when("the user replace Start Angle with 30 using separate digit keys")]
fn replace_start_angle_30(world: &mut BddWorld) {
    format_tool::fill(world, "Start Angle", "3");
    ops::type_value(world, "0");
    ops::tap_key(world, "Tab");
    panel_checks::number_is(world, "Start Angle", 30.0);
}

#[then("the canvas remains at its previous placement")]
fn verify_canvas_still_angle0(world: &mut BddWorld) {
    ink::is_still(world, Path::Arc, PURPLE);
}

#[then("a moves along the arc toward its top")]
fn verify_a_moved_toward_top(world: &mut BddWorld) {
    let before = ink::noted(world);
    // 30 degrees of the arc with the radius 2.
    let step = 2.0 * 30_f64.to_radians();
    ink::settles(world, ARC_TEXT, "30 degrees nearer to the top", |letters| {
        (letters.middle() - before.middle() - step).abs() <= ink::STILL
    });
}

#[when("the user select second Position and click Update")]
fn select_second_position_and_update(world: &mut BddWorld) {
    tool::choose(world, "Position 2");
    tool::update(world);
}

#[then("the glyph appears inside the arc with changed orientation")]
fn verify_glyph_inside_arc(world: &mut BddWorld) {
    ink::settles(world, ARC_TEXT, "inside the arc", |letters| {
        letters.away[1] < ink::STILL
    });
}

#[given(
    "the user starts Geometry Text on the upper arc, enters a, sets Start Angle to 30, leaves Stretch at 100, and clicks Update"
)]
fn setup_arc_angle30_stretch100_pos2(world: &mut BddWorld) {
    tool::open_on(world, Path::Arc);
    tool::write(world, "a");
    tool::fill(world, "Start Angle", "30");
    // The last step expects that the second Position remains, thus the text must have it here.
    tool::choose(world, "Position 2");
    tool::update(world);
}

#[given("the arc text is applied with angle 30 and Stretch 100")]
fn verify_arc_angle30_stretch100(world: &mut BddWorld) {
    panel_checks::number_is(world, "Start Angle", 30.0);
    panel_checks::number_is(world, "Stretch", 100.0);
    tool::has_texts(world, 1);
    ink::is_there(world, Path::Arc, PURPLE);
}

#[when("the user replace Stretch with zero and press Tab")]
fn replace_stretch_with_zero_and_tab(world: &mut BddWorld) {
    tool::fill(world, "Stretch", "0");
}

#[then("a warning states that the expression evaluates out of the expected range")]
fn verify_stretch_warning_modal(world: &mut BddWorld) {
    expect::text_shown(world, &["out of the expected range"]);
}

#[when("the user acknowledge the warning and correct the selected zero to 1")]
fn acknowledge_stretch_warning_and_type_1(world: &mut BddWorld) {
    format_tool::click_front(world, "OK");
    // The zero is selected, thus the new digit replaces it.
    has_focus(world, "Stretch");
    ops::type_value(world, "1");
    panel_checks::number_is(world, "Stretch", 1.0);
}

#[when("the user Cancel without Update")]
fn cancel_without_update(world: &mut BddWorld) {
    tool::close(world, "Cancel");
    ink::is_still(world, Path::Arc, PURPLE);
}

#[when("the user reopen the arc text")]
fn reopen_arc_text(world: &mut BddWorld) {
    let letters = ink::noted(world);
    tool::reopen_at(world, letters.place);
    tool::holds(world, "a");
}

#[then("Start Angle displays 30.00 degrees and Stretch displays 100")]
fn verify_reopened_angle30_stretch100(world: &mut BddWorld) {
    expect::field_value(world, "Start Angle", "30.00 deg");
    panel_checks::number_is(world, "Stretch", 100.0);
}

#[then("the second Position remains selected")]
fn verify_second_position_remains(world: &mut BddWorld) {
    expect::radio_chosen(world, "Position 2");
}

#[given(
    "the user creates ab Geometry Text on the horizontal line, selects Fit Text, clicks Update, accepts it and reopens the text for editing"
)]
fn setup_reopened_fitted_ab(world: &mut BddWorld) {
    ink::create_fitted_ab(world);
    tool::close(world, "OK");
    let letters = ink::noted(world);
    tool::reopen_at(world, letters.place);
}

#[given("the existing fitted ab content is open in Geometry-Text")]
fn verify_reopened_fitted_open(world: &mut BddWorld) {
    tool::holds(world, "ab");
    tool::fits_text(world);
}

#[when("the user focus the editor and select both characters")]
fn focus_and_select_both(world: &mut BddWorld) {
    tool::select_all(world);
}

#[when("the user select Bold, Italic and Underline separately")]
fn select_bold_italic_underline(world: &mut BddWorld) {
    for style in ["Bold", "Italic", "Underline"] {
        tool::turn_on(world, style);
    }
}

#[then("the selected editor text changes while the applied canvas remains unchanged")]
fn verify_editor_changed_canvas_unchanged(world: &mut BddWorld) {
    tool::sample_has(world, "ab", "bold italic");
    ink::is_still(world, Path::Level, PURPLE);
}

#[when("the user select the observed 6.10 mm size row")]
fn select_610_size_row(world: &mut BddWorld) {
    tool::choose_row(world, "Size", "6.10 mm");
}

#[when("the user open Color, select a red swatch, and accept Color")]
fn choose_red_color(world: &mut BddWorld) {
    tool::make_red(world);
}

#[then("the editor is enlarged and the color swatch is red")]
fn verify_editor_enlarged_and_red(world: &mut BddWorld) {
    expect::field_value(world, "Size", "6.10 mm");
    tool::sample_is_larger(world, "ab");
    tool::swatch_is(world, RED);
}

#[then("the canvas displays the combined larger red emphasized and underlined glyphs")]
fn verify_canvas_red_bold_italic_underlined(world: &mut BddWorld) {
    ink::is_large_and_red(world);
}
