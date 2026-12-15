// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Application / Shell Cucumber steps for `ribbon_cmd_f` (#4307).

use crate::{
    steps::shell::helpers::{step_check, step_op},
    world::BddWorld,
};
use cucumber::{given, then, when};

#[when("the user cancels the unchanged existing-text editor")]
fn leave_first_fraction_unchanged(world: &mut BddWorld) {
    step_op(world, "ribbon_cmd", "leave_first_fraction_unchanged");
}

#[when("the user starts a fresh Text placement")]
fn start_second_fraction(world: &mut BddWorld) {
    step_op(world, "ribbon_cmd", "start_second_fraction");
}

#[then("the fresh editor initially shows No Preset and empty content")]
fn fresh_fraction_is_empty(world: &mut BddWorld) {
    step_check(world, "ribbon_cmd", "fresh_fraction_is_empty");
}

#[when("the user selects f from the preset list")]
fn choose_fraction_preset(world: &mut BddWorld) {
    step_op(world, "ribbon_cmd", "choose_fraction_preset");
}

#[then("the fraction content and blue formatting appear in the fresh placement")]
fn fraction_preview_is_restored(world: &mut BddWorld) {
    step_check(world, "ribbon_cmd", "fraction_preview_is_restored");
}

#[then("the controls show Arial, 6.10 mm, and width 50")]
fn fraction_fields_are_restored(world: &mut BddWorld) {
    step_check(world, "ribbon_cmd", "fraction_fields_are_restored");
}

#[when("the user inspects and dismiss preset settings without changing them")]
fn inspect_fraction_preset_settings(world: &mut BddWorld) {
    step_op(world, "ribbon_cmd", "inspect_fraction_preset_settings");
}

#[when("the user accepts the dialog and press Escape")]
fn accept_second_fraction(world: &mut BddWorld) {
    step_op(world, "ribbon_cmd", "accept_second_fraction");
}

#[then("a second fraction remains with 37 dimensions needed")]
fn both_fractions_remain(world: &mut BddWorld) {
    step_check(world, "ribbon_cmd", "both_fractions_remain");
}

#[given("existing bold characters")]
#[given("the user has created and accepted bold lowercase ab text")]
fn existing_bold_text(world: &mut BddWorld) {
    step_op(world, "ribbon_cmd", "existing_bold_text");
}

#[when("the user reopens Text, focus the editor and select both characters")]
fn select_bold_text(world: &mut BddWorld) {
    step_op(world, "ribbon_cmd", "select_bold_text");
}

#[when("the user applies Italic and accept")]
fn accept_italic(world: &mut BddWorld) {
    step_op(world, "ribbon_cmd", "accept_italic");
}

#[then("slanted bold characters remain at Ready with 33 dimensions needed")]
fn expect_italic_ready(world: &mut BddWorld) {
    step_check(world, "ribbon_cmd", "expect_italic_ready");
}

#[then("upright bold characters remain")]
fn expect_upright_bold(world: &mut BddWorld) {
    step_check(world, "ribbon_cmd", "expect_upright_bold");
}

#[then("the slanted appearance returns without changing the 33-dimension count")]
fn expect_italic_again(world: &mut BddWorld) {
    step_check(world, "ribbon_cmd", "expect_italic_again");
}

#[given("the existing Text content is selected")]
#[given(
    "the user created and accepted lowercase ab text, reopened Format Text and selected the content"
)]
fn existing_multiline_text_is_selected(world: &mut BddWorld) {
    step_op(world, "ribbon_cmd", "existing_multiline_text_is_selected");
}

#[when("the user selects center horizontal and middle vertical alignment")]
fn select_center_and_middle(world: &mut BddWorld) {
    step_op(world, "ribbon_cmd", "select_center_and_middle");
}

#[then("the selected controls are highlighted and canvas placement changes")]
fn preview_is_centered(world: &mut BddWorld) {
    step_check(world, "ribbon_cmd", "preview_is_centered");
}

#[when("the user opens line spacing")]
fn open_line_spacing(world: &mut BddWorld) {
    step_op(world, "ribbon_cmd", "open_line_spacing");
}

#[then("Single is checked and Double, 1.5 Lines, Multiple and Exactly are offered")]
fn expect_line_spacing_choices(world: &mut BddWorld) {
    step_check(world, "ribbon_cmd", "expect_line_spacing_choices");
}

#[when("the user chooses Double")]
fn choose_double_spacing(world: &mut BddWorld) {
    step_op(world, "ribbon_cmd", "choose_double_spacing");
}

#[then("the displayed editor rows have increased separation")]
fn verify_double_spacing(world: &mut BddWorld) {
    step_check(world, "ribbon_cmd", "verify_double_spacing");
}

#[given("Text is active in Part6 Sketch2")]
#[given("the user has created and accepted bold lowercase ab text and started Text again")]
fn activate_text_in_part6_sketch_two(world: &mut BddWorld) {
    step_op(world, "ribbon_cmd", "activate_text_in_part6_sketch_two");
}

#[when("the user drags from 1050,800 to 1250,900 and release")]
#[when("the user drags a visible text box and releases")]
fn drag_on_sketch_canvas(world: &mut BddWorld) {
    step_op(world, "ribbon_cmd", "drag_on_sketch_canvas");
}

#[then("an empty Format Text editor opens")]
fn drag_opens_empty_editor(world: &mut BddWorld) {
    step_check(world, "ribbon_cmd", "drag_opens_empty_editor");
}

#[when("the user focuses the editor and insert the displayed d0 model parameter")]
fn insert_d0_into_dragged_text(world: &mut BddWorld) {
    step_op(world, "ribbon_cmd", "insert_d0_into_dragged_text");
}

#[then("a shaded 10.000 field appears without digit entry")]
fn confirm_projected_drag_field(world: &mut BddWorld) {
    step_check(world, "ribbon_cmd", "confirm_projected_drag_field");
}

#[when("the user accepts and exit repeated placement")]
fn finish_dragged_text(world: &mut BddWorld) {
    step_op(world, "ribbon_cmd", "finish_dragged_text");
}

#[then("the displayed value remains at Ready with 38 dimensions needed")]
fn confirm_committed_dragged_field(world: &mut BddWorld) {
    step_check(world, "ribbon_cmd", "confirm_committed_dragged_field");
}

#[given("Text displays the inserted d0 value 10.000")]
#[given("the user has created and accepted text containing the inserted d0 parameter")]
fn place_linked_dimension_text(world: &mut BddWorld) {
    step_op(world, "ribbon_cmd", "place_linked_dimension_text");
}

#[when("the user opens the dimension identified as d0")]
fn open_linked_dimension(world: &mut BddWorld) {
    step_op(world, "ribbon_cmd", "open_linked_dimension");
}

#[when("the user enters 1 then 2 and accept")]
fn accept_linked_dimension(world: &mut BddWorld) {
    step_op(world, "ribbon_cmd", "accept_linked_dimension");
}

#[then("its source annotation is 12 and Text displays 12.000")]
fn linked_dimension_is_updated(world: &mut BddWorld) {
    step_check(world, "ribbon_cmd", "linked_dimension_is_updated");
}

#[when("the user undoes the source edit")]
fn undo_linked_dimension(world: &mut BddWorld) {
    step_op(world, "ribbon_cmd", "undo_linked_dimension");
}

#[then("the source and Text return to 10 and 10.000 respectively")]
fn linked_dimension_is_restored(world: &mut BddWorld) {
    step_check(world, "ribbon_cmd", "linked_dimension_is_restored");
}

#[given("a fresh empty Format Text editor in Part6")]
#[given("a fresh empty Format Text editor is open")]
fn start_part6_text(world: &mut BddWorld) {
    step_op(world, "ribbon_cmd", "start_part6_text");
}

#[when("the user opens Type and select Standard iProperties")]
fn show_standard_properties(world: &mut BddWorld) {
    step_op(world, "ribbon_cmd", "show_standard_properties");
}

#[then("Source shows the primary Part6 model and Precision is unavailable")]
#[then("Source shows the primary current model and Precision is unavailable")]
fn standard_source_is_part6(world: &mut BddWorld) {
    step_check(world, "ribbon_cmd", "standard_source_is_part6");
}

#[when("the user selects FILENAME, focus the editor, and click Insert")]
fn insert_filename(world: &mut BddWorld) {
    step_op(world, "ribbon_cmd", "insert_filename");
}

#[then(
    "the editor shows a shaded FILENAME field and the canvas shows the current document filename"
)]
fn show_filename_editor_and_preview(world: &mut BddWorld) {
    step_check(world, "ribbon_cmd", "show_filename_editor_and_preview");
}

#[when("the user selects Parameters - Finish")]
fn show_finish_parameters(world: &mut BddWorld) {
    step_op(world, "ribbon_cmd", "show_finish_parameters");
}
