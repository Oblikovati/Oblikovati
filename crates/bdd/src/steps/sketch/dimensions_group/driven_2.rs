// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch Cucumber steps for `sketch/dimension-driven` part 2 (#4306).

use super::super::pick::{self, Target};
use super::{annotation, ops};
use crate::steps::expect;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given("the line has driving component dimensions 20 and 50")]
fn line_has_20_and_50(world: &mut BddWorld) {
    annotation::shown(world, &["20", "50"]);
    // The recorded application had the option "Warn of overconstrained condition".
    ops::warn_of_over_constraint(world);
}

#[when("the user start General Dimension, select its curve and explicitly choose Aligned")]
fn start_general_dimension_and_aligned(world: &mut BddWorld) {
    annotation::start_tool(world);
    annotation::pick_and_measure(world, Target::Line, "Aligned");
}

#[when("place the length annotation")]
fn place_length_annotation(world: &mut BddWorld) {
    annotation::place_text(world);
}

#[then("Create Linear Dimension warns that adding this dimension will over-constrain the sketch")]
fn over_constrain_warning_shown(world: &mut BddWorld) {
    expect::text_shown(
        world,
        &[
            "Create Linear Dimension",
            "Adding this dimension will over-constrain the sketch",
        ],
    );
}

#[then("the dialog offers Cancel and Accept to create a Driven Dimension")]
fn dialog_offers_cancel_and_accept(world: &mut BddWorld) {
    expect::text_shown(
        world,
        &[
            "Cancel",
            "Accept",
            "Click Accept to create a Driven Dimension",
        ],
    );
}

#[when("the user click Accept")]
fn click_accept(world: &mut BddWorld) {
    ops::click_ui(world, "Accept");
}

#[then("the annotation displays (53.852) while 20 and 50 remain visible")]
fn displays_53_852_with_20_and_50(world: &mut BddWorld) {
    annotation::shown(world, &["(53.852)", "20", "50"]);
}

#[given("the user converts the driving 8 mm aligned annotation to driven in this session")]
fn setup_convert_8_to_driven(world: &mut BddWorld) {
    annotation::note_shape(world);
    annotation::choose_in_menu(world, "8", "Driven Dimension");
    annotation::shown(world, &["(8)"]);
}

#[when("the user undo its conversion")]
fn undo_conversion(world: &mut BddWorld) {
    ops::undo(world);
}

#[then("its parentheses disappear")]
fn parentheses_disappear(world: &mut BddWorld) {
    annotation::shown(world, &["8"]);
    annotation::absent(world, "(8)");
}

#[when("the user redo its conversion")]
fn redo_conversion(world: &mut BddWorld) {
    ops::redo(world);
}

#[then("(8) returns without visible line movement")]
fn driven_8_returns_without_movement(world: &mut BddWorld) {
    annotation::shown(world, &["(8)"]);
    annotation::shape_unmoved(world);
}

#[given(
    "the user creates the redundant aligned dimension by accepting the driven option and exits General Dimension in this session"
)]
fn setup_create_redundant_driven(world: &mut BddWorld) {
    line_has_20_and_50(world);
    start_general_dimension_and_aligned(world);
    place_length_annotation(world);
    over_constrain_warning_shown(world);
    click_accept(world);
    annotation::shown(world, &["(53.852)"]);
    annotation::escape(world, 1);
}

#[then("the new annotation disappears while the line and component dimensions 20 and 50 remain")]
fn redundant_disappears_on_undo(world: &mut BddWorld) {
    annotation::absent(world, "(53.852)");
    annotation::shown(world, &["20", "50"]);
    expect::sketch_has(world, "line", 1);
}

#[then("the (53.852) annotation returns")]
fn driven_53_852_returns(world: &mut BddWorld) {
    annotation::shown(world, &["(53.852)"]);
}

#[given("the sloping line already has a driving aligned annotation of 8 mm")]
#[given("the sloping line retains its driving aligned annotation of 8 mm")]
fn sloping_line_has_8(world: &mut BddWorld) {
    annotation::shown(world, &["8"]);
}

#[when("General Dimension places another dimension without explicitly choosing Aligned")]
fn place_horizontal_without_aligned(world: &mut BddWorld) {
    annotation::start_tool(world);
    pick::click(world, Target::Line);
    pick::click(world, Target::BesideLine);
}

#[then("the editor opens for a horizontal dimension at 6.5750132 mm")]
fn editor_opens_for_horizontal_component(world: &mut BddWorld) {
    expect::text_shown(world, &["Edit Dimension"]);
    expect::field_value(world, "Value", "6.5750132 mm");
}

#[when("Escape closes the editor and a second Escape exits General Dimension")]
fn double_escape_from_editor(world: &mut BddWorld) {
    annotation::escape(world, 2);
    expect::status(world, &["Ready"]);
}

#[then("the new annotation remains visible")]
fn new_horizontal_remains(world: &mut BddWorld) {
    annotation::shown(world, &["6.575", "8"]);
}

#[when("Undo is pressed")]
fn press_undo_button(world: &mut BddWorld) {
    ops::undo(world);
}

#[then("the new annotation disappears")]
fn new_horizontal_disappears(world: &mut BddWorld) {
    annotation::absent(world, "6.575");
}

#[when(
    "General Dimension selects the same line, explicitly chooses Aligned and places another dimension"
)]
fn place_duplicate_aligned(world: &mut BddWorld) {
    start_general_dimension_and_aligned(world);
    annotation::place_text(world);
}

#[then("Create Linear Dimension reports Sketch dimension already exists and offers Cancel")]
fn duplicate_aligned_warning(world: &mut BddWorld) {
    expect::text_shown(
        world,
        &[
            "Create Linear Dimension",
            "Sketch dimension already exists",
            "Cancel",
        ],
    );
}

#[when("Cancel is clicked and Escape is pressed twice")]
fn cancel_duplicate_and_double_escape(world: &mut BddWorld) {
    ops::click_ui(world, "Cancel");
    annotation::escape(world, 2);
}

#[when("Shift+F10 opens selection priority choices")]
fn open_selection_priority_choices(world: &mut BddWorld) {
    ops::press_shift_f10(world);
    expect::text_shown(world, &["Sketch Priority", "Annotation Priority"]);
}

#[when("Annotation Priority is selected")]
fn select_annotation_priority(world: &mut BddWorld) {
    annotation::choose_row(world, "Annotation Priority");
}

#[when("the annotation is selected and its right-click marking menu is opened")]
fn select_annotation_and_open_menu(world: &mut BddWorld) {
    annotation::note_shape(world);
    annotation::click(world, "8");
    annotation::right_click(world, "8");
}

#[then("Driven Dimension is offered")]
fn driven_dimension_is_offered(world: &mut BddWorld) {
    expect::text_shown(world, &["Driven Dimension"]);
}

#[when("Driven Dimension is chosen")]
fn choose_driven_dimension(world: &mut BddWorld) {
    annotation::choose_row(world, "Driven Dimension");
}

#[then("the annotation changes from 8 to (8) without visible line movement")]
fn annotation_changes_to_driven_8(world: &mut BddWorld) {
    driven_8_returns_without_movement(world);
}
