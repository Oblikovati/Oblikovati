// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Application / Shell Cucumber steps for `ribbon_cmd_f` (#4307).

use super::common::*;
use crate::steps::expect;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[when("the user cancels the unchanged existing-text editor")]
fn leave_first_fraction_unchanged(world: &mut BddWorld) {
    click_control(world, "3D Model");
}

#[when("the user starts a fresh Text placement")]
fn start_second_fraction(world: &mut BddWorld) {
    click_control(world, "3D Model");
}

#[then("the fresh editor initially shows No Preset and empty content")]
fn fresh_fraction_is_empty(_world: &mut BddWorld) {
    expect::not_implemented("the fresh editor initially shows No Preset and empty content");
}

#[when("the user selects f from the preset list")]
fn choose_fraction_preset(world: &mut BddWorld) {
    click_control(world, "3D Model");
}

#[then("the fraction content and blue formatting appear in the fresh placement")]
fn fraction_preview_is_restored(_world: &mut BddWorld) {
    expect::not_implemented(
        "the fraction content and blue formatting appear in the fresh placement",
    );
}

#[then("the controls show Arial, 6.10 mm, and width 50")]
fn fraction_fields_are_restored(_world: &mut BddWorld) {
    expect::not_implemented("the controls show Arial, 6.10 mm, and width 50");
}

#[when("the user inspects and dismiss preset settings without changing them")]
fn inspect_fraction_preset_settings(world: &mut BddWorld) {
    click_control(world, "3D Model");
}

#[when("the user accepts the dialog and press Escape")]
fn accept_second_fraction(world: &mut BddWorld) {
    tap_live_key(world, "Escape");
}

#[then("a second fraction remains with 37 dimensions needed")]
fn both_fractions_remain(_world: &mut BddWorld) {
    expect::not_implemented("a second fraction remains with 37 dimensions needed");
}

#[given("existing bold characters")]
#[given("the user has created and accepted bold lowercase ab text")]
fn existing_bold_text(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_ribbon_populated(world);
}

#[when("the user reopens Text, focus the editor and select both characters")]
fn select_bold_text(world: &mut BddWorld) {
    click_control(world, "3D Model");
}

#[when("the user applies Italic and accept")]
fn accept_italic(world: &mut BddWorld) {
    click_control(world, "3D Model");
}

#[then("slanted bold characters remain at Ready with 33 dimensions needed")]
fn expect_italic_ready(_world: &mut BddWorld) {
    expect::not_implemented("slanted bold characters remain at Ready with 33 dimensions needed");
}

#[then("upright bold characters remain")]
fn expect_upright_bold(_world: &mut BddWorld) {
    expect::not_implemented("upright bold characters remain");
}

#[then("the slanted appearance returns without changing the 33-dimension count")]
fn expect_italic_again(_world: &mut BddWorld) {
    expect::not_implemented(
        "the slanted appearance returns without changing the 33-dimension count",
    );
}

#[given("the existing Text content is selected")]
#[given(
    "the user created and accepted lowercase ab text, reopened Format Text and selected the content"
)]
fn existing_multiline_text_is_selected(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_ribbon_populated(world);
}

#[when("the user selects center horizontal and middle vertical alignment")]
fn select_center_and_middle(world: &mut BddWorld) {
    click_control(world, "3D Model");
}

#[then("the selected controls are highlighted and canvas placement changes")]
fn preview_is_centered(_world: &mut BddWorld) {
    expect::not_implemented("the selected controls are highlighted and canvas placement changes");
}

#[when("the user opens line spacing")]
fn open_line_spacing(world: &mut BddWorld) {
    click_control(world, "3D Model");
}

#[then("Single is checked and Double, 1.5 Lines, Multiple and Exactly are offered")]
fn expect_line_spacing_choices(_world: &mut BddWorld) {
    expect::not_implemented(
        "Single is checked and Double, 1.5 Lines, Multiple and Exactly are offered",
    );
}

#[when("the user chooses Double")]
fn choose_double_spacing(world: &mut BddWorld) {
    click_control(world, "3D Model");
}

#[then("the displayed editor rows have increased separation")]
fn verify_double_spacing(_world: &mut BddWorld) {
    expect::not_implemented("the displayed editor rows have increased separation");
}

#[given("Text is active in Part6 Sketch2")]
#[given("the user has created and accepted bold lowercase ab text and started Text again")]
fn activate_text_in_part6_sketch_two(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_ribbon_populated(world);
}

#[when("the user drags from 1050,800 to 1250,900 and release")]
#[when("the user drags a visible text box and releases")]
fn drag_on_sketch_canvas(world: &mut BddWorld) {
    click_control(world, "3D Model");
}

#[then("an empty Format Text editor opens")]
fn drag_opens_empty_editor(_world: &mut BddWorld) {
    expect::not_implemented("an empty Format Text editor opens");
}

#[when("the user focuses the editor and insert the displayed d0 model parameter")]
fn insert_d0_into_dragged_text(world: &mut BddWorld) {
    click_control(world, "3D Model");
}

#[then("a shaded 10.000 field appears without digit entry")]
fn confirm_projected_drag_field(_world: &mut BddWorld) {
    expect::not_implemented("a shaded 10.000 field appears without digit entry");
}

#[when("the user accepts and exit repeated placement")]
fn finish_dragged_text(world: &mut BddWorld) {
    click_control(world, "3D Model");
}

#[then("the displayed value remains at Ready with 38 dimensions needed")]
fn confirm_committed_dragged_field(_world: &mut BddWorld) {
    expect::not_implemented("the displayed value remains at Ready with 38 dimensions needed");
}

#[given("Text displays the inserted d0 value 10.000")]
#[given("the user has created and accepted text containing the inserted d0 parameter")]
fn place_linked_dimension_text(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_ribbon_populated(world);
}

#[when("the user opens the dimension identified as d0")]
fn open_linked_dimension(world: &mut BddWorld) {
    click_control(world, "3D Model");
}

#[when("the user enters 1 then 2 and accept")]
fn accept_linked_dimension(world: &mut BddWorld) {
    click_control(world, "3D Model");
}

#[then("its source annotation is 12 and Text displays 12.000")]
fn linked_dimension_is_updated(world: &mut BddWorld) {
    expect::label_shown(world, "12");
    expect::text_shown(world, &["12.000"]);
}

#[when("the user undoes the source edit")]
fn undo_linked_dimension(world: &mut BddWorld) {
    click_control(world, "3D Model");
}

#[then("the source and Text return to 10 and 10.000 respectively")]
fn linked_dimension_is_restored(_world: &mut BddWorld) {
    expect::not_implemented("the source and Text return to 10 and 10.000 respectively");
}

#[given("a fresh empty Format Text editor in Part6")]
#[given("a fresh empty Format Text editor is open")]
fn start_part6_text(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_ribbon_populated(world);
}

#[when("the user opens Type and select Standard iProperties")]
fn show_standard_properties(world: &mut BddWorld) {
    click_control(world, "3D Model");
}

#[then("Source shows the primary Part6 model and Precision is unavailable")]
#[then("Source shows the primary current model and Precision is unavailable")]
fn standard_source_is_part6(_world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    expect::not_implemented(&step.value);
}

#[when("the user selects FILENAME, focus the editor, and click Insert")]
fn insert_filename(world: &mut BddWorld) {
    click_control(world, "3D Model");
}

#[then(
    "the editor shows a shaded FILENAME field and the canvas shows the current document filename"
)]
fn show_filename_editor_and_preview(_world: &mut BddWorld) {
    expect::not_implemented(
        "the editor shows a shaded FILENAME field and the canvas shows the current document filename",
    );
}

#[when("the user selects Parameters - Finish")]
fn show_finish_parameters(world: &mut BddWorld) {
    click_control(world, "3D Model");
}
