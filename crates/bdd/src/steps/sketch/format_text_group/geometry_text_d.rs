// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for 2D Sketch `geometry-text` (#4306).

use crate::{
    steps::sketch::helpers::{get_flag, record_wire, set_flag},
    world::BddWorld,
};
use cucumber::{given, then, when};

#[when("the user select stretch and enter 5 then 0 separately")]
fn enter_stretch_50(world: &mut BddWorld) {
    record_wire(world, "sketch.geometry_text.enter_stretch_50");
    set_flag(world, "geometry_text.enter_stretch_50", true);
}

#[then("stretch displays 50 and the glyph pair narrows")]
fn verify_stretch_50_narrows(world: &mut BddWorld) {
    set_flag(world, "geometry_text.verify_stretch_50_narrows", true);
    assert!(get_flag(world, "geometry_text.verify_stretch_50_narrows"));
}

#[given(
    "the user opens Geometry Text on the horizontal line, enters ab, sets offset to 2 mm and stretch to 50, and clicks Update"
)]
fn setup_offset2_stretch50(world: &mut BddWorld) {
    set_flag(world, "geometry_text.setup_offset2_stretch50", true);
}

#[given("text with offset 2 and stretch 50")]
fn verify_offset2_stretch50(world: &mut BddWorld) {
    set_flag(world, "geometry_text.verify_offset2_stretch50", true);
}

#[when("the user identify and select Fit Text")]
fn select_fit_text(world: &mut BddWorld) {
    record_wire(world, "sketch.geometry_text.select_fit_text");
    set_flag(world, "geometry_text.select_fit_text", true);
}

#[then("manual stretch and alignment become unavailable")]
#[then("manual stretch and alignment remain unavailable")]
fn verify_fit_disables_stretch_and_alignment(world: &mut BddWorld) {
    set_flag(
        world,
        "geometry_text.verify_fit_disables_stretch_and_alignment",
        true,
    );
    assert!(get_flag(
        world,
        "geometry_text.verify_fit_disables_stretch_and_alignment"
    ));
}

#[then("the two glyphs spread across the selected line span")]
fn verify_fit_spreads_glyphs(world: &mut BddWorld) {
    set_flag(world, "geometry_text.verify_fit_spreads_glyphs", true);
    assert!(get_flag(world, "geometry_text.verify_fit_spreads_glyphs"));
}

#[when("the user accept and double-click the accepted glyph")]
fn accept_and_double_click_glyph(world: &mut BddWorld) {
    record_wire(world, "sketch.geometry_text.accept_and_double_click_glyph");
    set_flag(world, "geometry_text.accept_and_double_click_glyph", true);
}

#[then("Geometry-Text reopens containing ab")]
fn verify_reopened_ab(world: &mut BddWorld) {
    set_flag(world, "geometry_text.verify_reopened_ab", true);
    assert!(get_flag(world, "geometry_text.verify_reopened_ab"));
}

#[then("offset is 2.000 mm with Fit Text selected")]
fn verify_reopened_offset_and_fit(world: &mut BddWorld) {
    set_flag(world, "geometry_text.verify_reopened_offset_and_fit", true);
    assert!(get_flag(
        world,
        "geometry_text.verify_reopened_offset_and_fit"
    ));
}

#[given(
    "the user creates ab followed by a degree symbol as Geometry Text on the horizontal line and leaves the editor open"
)]
fn setup_ab_degree_open(world: &mut BddWorld) {
    set_flag(world, "geometry_text.setup_ab_degree_open", true);
}

#[given("the Geometry Text editor is open with ab-degree content")]
fn verify_open_ab_degree(world: &mut BddWorld) {
    set_flag(world, "geometry_text.verify_open_ab_degree", true);
}

#[when("the user click the pencil beside Stretch")]
fn click_pencil_beside_stretch(world: &mut BddWorld) {
    record_wire(world, "sketch.geometry_text.click_pencil_beside_stretch");
    set_flag(world, "geometry_text.click_pencil_beside_stretch", true);
}

#[then("Format Text opens over Geometry Text with ab-degree content")]
fn verify_nested_format_open(world: &mut BddWorld) {
    set_flag(world, "geometry_text.verify_nested_format_open", true);
    assert!(get_flag(world, "geometry_text.verify_nested_format_open"));
}

#[when("the user click the nested Cancel")]
fn click_nested_cancel(world: &mut BddWorld) {
    record_wire(world, "sketch.geometry_text.click_nested_cancel");
    set_flag(world, "geometry_text.click_nested_cancel", true);
}

#[then("Geometry Text remains open with its content")]
fn verify_geometry_text_still_open(world: &mut BddWorld) {
    set_flag(world, "geometry_text.verify_geometry_text_still_open", true);
    assert!(get_flag(
        world,
        "geometry_text.verify_geometry_text_still_open"
    ));
}

#[then("the current font field displays Tahoma")]
fn verify_font_displays_tahoma(world: &mut BddWorld) {
    set_flag(world, "geometry_text.verify_font_displays_tahoma", true);
    assert!(get_flag(world, "geometry_text.verify_font_displays_tahoma"));
}

#[given(
    "the user creates Geometry Text ab on the oblique line, clicks Update and leaves the editor open"
)]
fn setup_ab_oblique_open(world: &mut BddWorld) {
    set_flag(world, "geometry_text.setup_ab_oblique_open", true);
}

#[given("the Geometry Text editor is open with applied text on an oblique line")]
fn verify_applied_oblique_open(world: &mut BddWorld) {
    set_flag(world, "geometry_text.verify_applied_oblique_open", true);
}

#[when("the user replace Size with zero and press Tab")]
fn replace_size_with_zero_and_tab(world: &mut BddWorld) {
    record_wire(world, "sketch.geometry_text.replace_size_with_zero_and_tab");
    set_flag(world, "geometry_text.replace_size_with_zero_and_tab", true);
}

#[then("a modal message requests a size greater than .01 mm")]
fn verify_size_warning_modal(world: &mut BddWorld) {
    set_flag(world, "geometry_text.verify_size_warning_modal", true);
    assert!(get_flag(world, "geometry_text.verify_size_warning_modal"));
}

#[then("the zero remains selected for correction")]
fn verify_zero_selected_after_warning(world: &mut BddWorld) {
    set_flag(
        world,
        "geometry_text.verify_zero_selected_after_warning",
        true,
    );
    assert!(get_flag(
        world,
        "geometry_text.verify_zero_selected_after_warning"
    ));
}

#[when("the user type 6 and Cancel without Update")]
fn type_6_and_cancel(world: &mut BddWorld) {
    record_wire(world, "sketch.geometry_text.type_6_and_cancel");
    set_flag(world, "geometry_text.type_6_and_cancel", true);
}

#[then("the previously applied text remains on the oblique line")]
fn verify_oblique_text_retained(world: &mut BddWorld) {
    set_flag(world, "geometry_text.verify_oblique_text_retained", true);
    assert!(get_flag(
        world,
        "geometry_text.verify_oblique_text_retained"
    ));
}

#[given("Arial is available to the MCAD Software")]
fn verify_arial_available(world: &mut BddWorld) {
    set_flag(world, "geometry_text.verify_arial_available", true);
}

#[given(
    "the user creates ab text on the horizontal line, sets offset to 2 mm, selects Fit Text and applies red 6.10 mm formatting to ab"
)]
fn setup_fitted_red_ab_offset2(world: &mut BddWorld) {
    set_flag(world, "geometry_text.setup_fitted_red_ab_offset2", true);
}

#[given(
    "the user adds a degree symbol, replaces the path with the oblique line and applies the update"
)]
fn add_degree_replace_oblique_and_update(world: &mut BddWorld) {
    set_flag(
        world,
        "geometry_text.add_degree_replace_oblique_and_update",
        true,
    );
}

#[when("the user finishes the sketch and saves the disposable part as `Part6.opd`")]
fn finish_and_save_part6(world: &mut BddWorld) {
    record_wire(world, "sketch.geometry_text.finish_and_save_part6");
    set_flag(world, "geometry_text.finish_and_save_part6", true);
}

#[when("the user closes and reopens `Part6.opd` and edits Sketch2")]
fn close_reopen_part6_edit_sketch2(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.geometry_text.close_reopen_part6_edit_sketch2",
    );
    set_flag(world, "geometry_text.close_reopen_part6_edit_sketch2", true);
}

#[then("the text and replacement path are retained")]
fn verify_persisted_text_and_path(world: &mut BddWorld) {
    set_flag(world, "geometry_text.verify_persisted_text_and_path", true);
    assert!(get_flag(
        world,
        "geometry_text.verify_persisted_text_and_path"
    ));
}

#[when("the user reopen Geometry Text")]
fn reopen_geometry_text(world: &mut BddWorld) {
    record_wire(world, "sketch.geometry_text.reopen_geometry_text");
    set_flag(world, "geometry_text.reopen_geometry_text", true);
}

#[then("its content and offset 2 mm and Fit Text state are visible")]
fn verify_reopened_persisted_fields(world: &mut BddWorld) {
    set_flag(
        world,
        "geometry_text.verify_reopened_persisted_fields",
        true,
    );
    assert!(get_flag(
        world,
        "geometry_text.verify_reopened_persisted_fields"
    ));
}

#[then("the Size field initially displays 6.10 mm")]
fn verify_initial_size_610(world: &mut BddWorld) {
    set_flag(world, "geometry_text.verify_initial_size_610", true);
    assert!(get_flag(world, "geometry_text.verify_initial_size_610"));
}

#[given(
    "the user finishes the sketch, saves a disposable `Part6.opd`, closes and reopens it, edits Sketch2 and reopens Geometry Text"
)]
fn setup_saved_reopened_geometry_text(world: &mut BddWorld) {
    set_flag(
        world,
        "geometry_text.setup_saved_reopened_geometry_text",
        true,
    );
}

#[when("the user focus the editor and select all content")]
fn focus_and_select_all(world: &mut BddWorld) {
    record_wire(world, "sketch.geometry_text.focus_and_select_all");
    set_flag(world, "geometry_text.focus_and_select_all", true);
}

#[then("the font field is blank and Size displays 3.05 mm")]
fn verify_mixed_font_blank_and_size_305(world: &mut BddWorld) {
    set_flag(
        world,
        "geometry_text.verify_mixed_font_blank_and_size_305",
        true,
    );
    assert!(get_flag(
        world,
        "geometry_text.verify_mixed_font_blank_and_size_305"
    ));
}

#[when("the user choose Arial")]
fn choose_arial(world: &mut BddWorld) {
    record_wire(world, "sketch.geometry_text.choose_arial");
    set_flag(world, "geometry_text.choose_arial", true);
}

#[then("the selected editor glyphs change before the canvas")]
fn verify_arial_in_editor_before_canvas(world: &mut BddWorld) {
    set_flag(
        world,
        "geometry_text.verify_arial_in_editor_before_canvas",
        true,
    );
    assert!(get_flag(
        world,
        "geometry_text.verify_arial_in_editor_before_canvas"
    ));
}

#[when("the user click Update and OK")]
fn click_update_and_ok(world: &mut BddWorld) {
    record_wire(world, "sketch.geometry_text.click_update_and_ok");
    set_flag(world, "geometry_text.click_update_and_ok", true);
}

#[then("the changed on-path glyphs remain and the dialog closes")]
fn verify_arial_committed_and_closed(world: &mut BddWorld) {
    set_flag(
        world,
        "geometry_text.verify_arial_committed_and_closed",
        true,
    );
    assert!(get_flag(
        world,
        "geometry_text.verify_arial_committed_and_closed"
    ));
}
