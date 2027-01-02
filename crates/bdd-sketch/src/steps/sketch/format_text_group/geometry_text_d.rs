// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for 2D Sketch `geometry-text` (#4306, #4430).

use super::{
    format_tool, ops,
    path_text_ink::{self as ink, LEVEL_LENGTH, LEVEL_TEXT, NEAR_END},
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

#[when("the user select stretch and enter 5 then 0 separately")]
fn enter_stretch_50(world: &mut BddWorld) {
    format_tool::fill(world, "Stretch", "5");
    ops::type_value(world, "0");
    ops::tap_key(world, "Tab");
}

#[then("stretch displays 50 and the glyph pair narrows")]
fn verify_stretch_50_narrows(world: &mut BddWorld) {
    panel_checks::number_is(world, "Stretch", 50.0);
    let before = ink::noted(world);
    ink::settles(world, LEVEL_TEXT, "half of the width", |letters| {
        (letters.width() - 0.5 * before.width()).abs() <= ink::STILL
    });
}

#[given(
    "the user opens Geometry Text on the horizontal line, enters ab, sets offset to 2 mm and stretch to 50, and clicks Update"
)]
fn setup_offset2_stretch50(world: &mut BddWorld) {
    tool::open_on(world, Path::Level);
    tool::write(world, "ab");
    tool::fill(world, "Offset", "2");
    tool::fill(world, "Stretch", "50");
    tool::update(world);
}

#[given("text with offset 2 and stretch 50")]
fn verify_offset2_stretch50(world: &mut BddWorld) {
    tool::has_layout(world, 2.0, 50.0);
    ink::is_there(world, Path::Level, PURPLE);
}

#[when("the user identify and select Fit Text")]
fn select_fit_text(world: &mut BddWorld) {
    tool::turn_on(world, "Fit Text");
}

#[then("manual stretch and alignment become unavailable")]
#[then("manual stretch and alignment remain unavailable")]
fn verify_fit_disables_stretch_and_alignment(world: &mut BddWorld) {
    tool::fits_text(world);
}

#[then("the two glyphs spread across the selected line span")]
fn verify_fit_spreads_glyphs(world: &mut BddWorld) {
    ink::settles(world, LEVEL_TEXT, "along the full line", |letters| {
        letters.along[0] < NEAR_END && letters.along[1] > LEVEL_LENGTH - NEAR_END
    });
}

#[when("the user accept and double-click the accepted glyph")]
fn accept_and_double_click_glyph(world: &mut BddWorld) {
    tool::close(world, "OK");
    let letters = ink::noted(world);
    tool::reopen_at(world, letters.place);
}

#[then("Geometry-Text reopens containing ab")]
fn verify_reopened_ab(world: &mut BddWorld) {
    tool::holds(world, "ab");
}

#[then("offset is 2.000 mm with Fit Text selected")]
fn verify_reopened_offset_and_fit(world: &mut BddWorld) {
    expect::field_value(world, "Offset", "2.000 mm");
    expect::widget_checked(world, &["Fit Text"], true);
}

#[given(
    "the user creates ab followed by a degree symbol as Geometry Text on the horizontal line and leaves the editor open"
)]
fn setup_ab_degree_open(world: &mut BddWorld) {
    tool::open_on(world, Path::Level);
    tool::write(world, "ab");
    tool::add_degree(world, "ab");
}

#[given("the Geometry Text editor is open with ab-degree content")]
fn verify_open_ab_degree(world: &mut BddWorld) {
    tool::holds(world, tool::AB_DEGREE);
}

#[when("the user click the pencil beside Stretch")]
fn click_pencil_beside_stretch(world: &mut BddWorld) {
    ops::click_ui(world, "Edit Format");
}

#[then("Format Text opens over Geometry Text with ab-degree content")]
fn verify_nested_format_open(world: &mut BddWorld) {
    expect::panel_open(world, &[tool::NESTED], true);
    expect::field_value(world, "Text", tool::AB_DEGREE);
}

#[when("the user click the nested Cancel")]
fn click_nested_cancel(world: &mut BddWorld) {
    format_tool::click_front(world, "Cancel");
    expect::panel_open(world, &[tool::NESTED], false);
}

#[then("Geometry Text remains open with its content")]
fn verify_geometry_text_still_open(world: &mut BddWorld) {
    tool::holds(world, tool::AB_DEGREE);
}

#[then("the current font field displays Tahoma")]
fn verify_font_displays_tahoma(world: &mut BddWorld) {
    expect::field_value(world, "Font", "Tahoma");
}

#[given(
    "the user creates Geometry Text ab on the oblique line, clicks Update and leaves the editor open"
)]
fn setup_ab_oblique_open(world: &mut BddWorld) {
    ink::apply_new(world, Path::Oblique, "ab");
}

#[given("the Geometry Text editor is open with applied text on an oblique line")]
fn verify_applied_oblique_open(world: &mut BddWorld) {
    tool::holds(world, "ab");
    ink::is_there(world, Path::Oblique, PURPLE);
}

#[when("the user replace Size with zero and press Tab")]
fn replace_size_with_zero_and_tab(world: &mut BddWorld) {
    tool::fill(world, "Size", "0");
}

#[then("a modal message requests a size greater than .01 mm")]
fn verify_size_warning_modal(world: &mut BddWorld) {
    expect::text_shown(world, &["greater than .01 mm"]);
}

#[then("the zero remains selected for correction")]
fn verify_zero_selected_after_warning(world: &mut BddWorld) {
    expect::text_absent(world, &["greater than .01 mm"]);
    has_focus(world, "Size");
    format_tool::text_is(world, "Size", "0");
}

#[when("the user type 6 and Cancel without Update")]
fn type_6_and_cancel(world: &mut BddWorld) {
    ops::type_value(world, "6");
    // The zero was selected, thus the new digit replaced it.
    format_tool::text_is(world, "Size", "6");
    tool::close(world, "Cancel");
}

#[then("the previously applied text remains on the oblique line")]
fn verify_oblique_text_retained(world: &mut BddWorld) {
    tool::has_texts(world, 1);
    ink::is_still(world, Path::Oblique, PURPLE);
}

#[given("Arial is available to the MCAD Software")]
fn verify_arial_available(_world: &mut BddWorld) {
    let fonts = std::process::Command::new("fc-list").arg("Arial").output();
    let fonts = fonts.expect("the list of the fonts of the computer");
    assert!(
        !fonts.stdout.is_empty(),
        "fonts: expected Arial on this computer"
    );
}

#[given(
    "the user creates ab text on the horizontal line, sets offset to 2 mm, selects Fit Text and applies red 6.10 mm formatting to ab"
)]
fn setup_fitted_red_ab_offset2(world: &mut BddWorld) {
    tool::open_on(world, Path::Level);
    tool::write(world, "ab");
    tool::fill(world, "Offset", "2");
    tool::turn_on(world, "Fit Text");
    tool::select_all(world);
    tool::choose_row(world, "Size", "6.10 mm");
    tool::make_red(world);
}

#[given(
    "the user adds a degree symbol, replaces the path with the oblique line and applies the update"
)]
fn add_degree_replace_oblique_and_update(world: &mut BddWorld) {
    tool::add_degree(world, "ab");
    tool::replace_path(world, Path::Oblique);
    tool::update(world);
    ink::is_there(world, Path::Oblique, RED);
}

#[when("the user finishes the sketch and saves the disposable part as `Part6.opd`")]
fn finish_and_save_part6(world: &mut BddWorld) {
    tool::close(world, "OK");
    ops::finish_and_save_as(world, "Part6.opd");
}

#[when("the user closes and reopens `Part6.opd` and edits Sketch2")]
fn close_reopen_part6_edit_sketch2(world: &mut BddWorld) {
    ops::close_and_reopen(world, "Sketch2");
    tool::look(world);
}

#[then("the text and replacement path are retained")]
fn verify_persisted_text_and_path(world: &mut BddWorld) {
    tool::has_texts(world, 1);
    ink::is_still(world, Path::Oblique, RED);
    ink::is_absent(world, Path::Level);
}

#[when("the user reopen Geometry Text")]
fn reopen_geometry_text(world: &mut BddWorld) {
    let letters = ink::noted(world);
    tool::reopen_at(world, letters.place);
}

#[then("its content and offset 2 mm and Fit Text state are visible")]
fn verify_reopened_persisted_fields(world: &mut BddWorld) {
    tool::holds(world, tool::AB_DEGREE);
    expect::field_value(world, "Offset", "2.000 mm");
    expect::widget_checked(world, &["Fit Text"], true);
}

#[then("the Size field initially displays 6.10 mm")]
fn verify_initial_size_610(world: &mut BddWorld) {
    expect::field_value(world, "Size", "6.10 mm");
}

#[given(
    "the user finishes the sketch, saves a disposable `Part6.opd`, closes and reopens it, edits Sketch2 and reopens Geometry Text"
)]
fn setup_saved_reopened_geometry_text(world: &mut BddWorld) {
    finish_and_save_part6(world);
    close_reopen_part6_edit_sketch2(world);
    reopen_geometry_text(world);
}

#[when("the user focus the editor and select all content")]
fn focus_and_select_all(world: &mut BddWorld) {
    tool::select_all(world);
}

#[then("the font field is blank and Size displays 3.05 mm")]
fn verify_mixed_font_blank_and_size_305(world: &mut BddWorld) {
    format_tool::text_is(world, "Font", "");
    expect::field_value(world, "Size", "3.05 mm");
}

#[when("the user choose Arial")]
fn choose_arial(world: &mut BddWorld) {
    tool::choose_row(world, "Font", "Arial");
}

#[then("the selected editor glyphs change before the canvas")]
fn verify_arial_in_editor_before_canvas(world: &mut BddWorld) {
    expect::field_value(world, "Font", "Arial");
    ink::is_still(world, Path::Oblique, RED);
}

#[when("the user click Update and OK")]
fn click_update_and_ok(world: &mut BddWorld) {
    tool::update(world);
    tool::close(world, "OK");
}

#[then("the changed on-path glyphs remain and the dialog closes")]
fn verify_arial_committed_and_closed(world: &mut BddWorld) {
    tool::is_closed(world);
    tool::has_texts(world, 1);
    ink::is_there(world, Path::Oblique, RED);
}
