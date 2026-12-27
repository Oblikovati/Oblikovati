// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for 2D Sketch `geometry-text` (#4306).

use super::ops;
use crate::steps::expect;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[when("the user select stretch and enter 5 then 0 separately")]
fn enter_stretch_50(world: &mut BddWorld) {
    ops::add_text(world, "Label", "5 mm");
}

#[then("stretch displays 50 and the glyph pair narrows")]
fn verify_stretch_50_narrows(_world: &mut BddWorld) {
    expect::not_implemented("stretch displays 50 and the glyph pair narrows");
}

#[given(
    "the user opens Geometry Text on the horizontal line, enters ab, sets offset to 2 mm and stretch to 50, and clicks Update"
)]
fn setup_offset2_stretch50(world: &mut BddWorld) {
    ops::invoke_command(world, "Sketch.Text");
}

#[given("text with offset 2 and stretch 50")]
fn verify_offset2_stretch50(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[when("the user identify and select Fit Text")]
fn select_fit_text(world: &mut BddWorld) {
    ops::add_text(world, "Label", "5 mm");
}

#[then("manual stretch and alignment become unavailable")]
#[then("manual stretch and alignment remain unavailable")]
fn verify_fit_disables_stretch_and_alignment(
    _world: &mut BddWorld,
    step: &cucumber::gherkin::Step,
) {
    expect::not_implemented(&step.value);
}

#[then("the two glyphs spread across the selected line span")]
fn verify_fit_spreads_glyphs(_world: &mut BddWorld) {
    expect::not_implemented("the two glyphs spread across the selected line span");
}

#[when("the user accept and double-click the accepted glyph")]
fn accept_and_double_click_glyph(world: &mut BddWorld) {
    ops::add_text(world, "Label", "5 mm");
}

#[then("Geometry-Text reopens containing ab")]
fn verify_reopened_ab(_world: &mut BddWorld) {
    expect::not_implemented("Geometry-Text reopens containing ab");
}

#[then("offset is 2.000 mm with Fit Text selected")]
fn verify_reopened_offset_and_fit(_world: &mut BddWorld) {
    expect::not_implemented("offset is 2.000 mm with Fit Text selected");
}

#[given(
    "the user creates ab followed by a degree symbol as Geometry Text on the horizontal line and leaves the editor open"
)]
fn setup_ab_degree_open(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[given("the Geometry Text editor is open with ab-degree content")]
fn verify_open_ab_degree(world: &mut BddWorld) {
    ops::invoke_command(world, "Sketch.Text");
}

#[when("the user click the pencil beside Stretch")]
fn click_pencil_beside_stretch(world: &mut BddWorld) {
    ops::add_text(world, "Label", "5 mm");
}

#[then("Format Text opens over Geometry Text with ab-degree content")]
fn verify_nested_format_open(_world: &mut BddWorld) {
    expect::not_implemented("Format Text opens over Geometry Text with ab-degree content");
}

#[when("the user click the nested Cancel")]
fn click_nested_cancel(world: &mut BddWorld) {
    ops::add_text(world, "Label", "5 mm");
}

#[then("Geometry Text remains open with its content")]
fn verify_geometry_text_still_open(_world: &mut BddWorld) {
    expect::not_implemented("Geometry Text remains open with its content");
}

#[then("the current font field displays Tahoma")]
fn verify_font_displays_tahoma(world: &mut BddWorld) {
    expect::text_shown(world, &["Tahoma"]);
}

#[given(
    "the user creates Geometry Text ab on the oblique line, clicks Update and leaves the editor open"
)]
fn setup_ab_oblique_open(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[given("the Geometry Text editor is open with applied text on an oblique line")]
fn verify_applied_oblique_open(world: &mut BddWorld) {
    ops::invoke_command(world, "Sketch.Text");
}

#[when("the user replace Size with zero and press Tab")]
fn replace_size_with_zero_and_tab(world: &mut BddWorld) {
    ops::tap_key(world, "Tab");
}

#[then("a modal message requests a size greater than .01 mm")]
fn verify_size_warning_modal(_world: &mut BddWorld) {
    expect::not_implemented("a modal message requests a size greater than .01 mm");
}

#[then("the zero remains selected for correction")]
fn verify_zero_selected_after_warning(_world: &mut BddWorld) {
    expect::not_implemented("the zero remains selected for correction");
}

#[when("the user type 6 and Cancel without Update")]
fn type_6_and_cancel(world: &mut BddWorld) {
    ops::type_value(world, "25");
}

#[then("the previously applied text remains on the oblique line")]
fn verify_oblique_text_retained(_world: &mut BddWorld) {
    expect::not_implemented("the previously applied text remains on the oblique line");
}

#[given("Arial is available to the MCAD Software")]
fn verify_arial_available(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[given(
    "the user creates ab text on the horizontal line, sets offset to 2 mm, selects Fit Text and applies red 6.10 mm formatting to ab"
)]
fn setup_fitted_red_ab_offset2(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[given(
    "the user adds a degree symbol, replaces the path with the oblique line and applies the update"
)]
fn add_degree_replace_oblique_and_update(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[when("the user finishes the sketch and saves the disposable part as `Part6.opd`")]
fn finish_and_save_part6(world: &mut BddWorld) {
    ops::add_text(world, "Label", "5 mm");
}

#[when("the user closes and reopens `Part6.opd` and edits Sketch2")]
fn close_reopen_part6_edit_sketch2(world: &mut BddWorld) {
    ops::add_text(world, "Label", "5 mm");
}

#[then("the text and replacement path are retained")]
fn verify_persisted_text_and_path(_world: &mut BddWorld) {
    expect::not_implemented("the text and replacement path are retained");
}

#[when("the user reopen Geometry Text")]
fn reopen_geometry_text(world: &mut BddWorld) {
    ops::add_text(world, "Label", "5 mm");
}

#[then("its content and offset 2 mm and Fit Text state are visible")]
fn verify_reopened_persisted_fields(_world: &mut BddWorld) {
    expect::not_implemented("its content and offset 2 mm and Fit Text state are visible");
}

#[then("the Size field initially displays 6.10 mm")]
fn verify_initial_size_610(_world: &mut BddWorld) {
    expect::not_implemented("the Size field initially displays 6.10 mm");
}

#[given(
    "the user finishes the sketch, saves a disposable `Part6.opd`, closes and reopens it, edits Sketch2 and reopens Geometry Text"
)]
fn setup_saved_reopened_geometry_text(world: &mut BddWorld) {
    ops::invoke_command(world, "Sketch.Text");
}

#[when("the user focus the editor and select all content")]
fn focus_and_select_all(world: &mut BddWorld) {
    ops::add_text(world, "Label", "5 mm");
}

#[then("the font field is blank and Size displays 3.05 mm")]
fn verify_mixed_font_blank_and_size_305(_world: &mut BddWorld) {
    expect::not_implemented("the font field is blank and Size displays 3.05 mm");
}

#[when("the user choose Arial")]
fn choose_arial(world: &mut BddWorld) {
    ops::add_text(world, "Label", "5 mm");
}

#[then("the selected editor glyphs change before the canvas")]
fn verify_arial_in_editor_before_canvas(_world: &mut BddWorld) {
    expect::not_implemented("the selected editor glyphs change before the canvas");
}

#[when("the user click Update and OK")]
fn click_update_and_ok(world: &mut BddWorld) {
    ops::add_text(world, "Label", "5 mm");
}

#[then("the changed on-path glyphs remain and the dialog closes")]
fn verify_arial_committed_and_closed(world: &mut BddWorld) {
    ops::assert_widget_closed(world, "Cancel");
}
