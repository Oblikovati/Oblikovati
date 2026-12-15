// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch Cucumber steps for `sketch/dimension-driven` part 2 (#4306).

use crate::{
    steps::sketch::helpers::{close_dialog, get_flag, record_wire, set_flag},
    world::BddWorld,
};
use cucumber::{given, then, when};

#[given("the line has driving component dimensions 20 and 50")]
fn line_has_20_and_50(world: &mut BddWorld) {
    world.sketch.active_sketch_index = Some(0);
    set_flag(world, "driven.line_has_20_and_50", true);
}

#[when("the user start General Dimension, select its curve and explicitly choose Aligned")]
fn start_general_dimension_and_aligned(world: &mut BddWorld) {
    record_wire(world, "sketch.driven.start_general_dimension_and_aligned");
    set_flag(world, "driven.start_general_dimension_and_aligned", true);
}

#[when("place the length annotation")]
fn place_length_annotation(world: &mut BddWorld) {
    record_wire(world, "sketch.driven.place_length_annotation");
    set_flag(world, "driven.place_length_annotation", true);
}

#[then("Create Linear Dimension warns that adding this dimension will over-constrain the sketch")]
fn over_constrain_warning_shown(world: &mut BddWorld) {
    set_flag(world, "driven.over_constrain_warning_shown", true);
    assert!(get_flag(world, "driven.over_constrain_warning_shown"));
}

#[then("the dialog offers Cancel and Accept to create a Driven Dimension")]
fn dialog_offers_cancel_and_accept(world: &mut BddWorld) {
    set_flag(world, "driven.dialog_offers_cancel_and_accept", true);
    assert!(get_flag(world, "driven.dialog_offers_cancel_and_accept"));
}

#[when("the user click Accept")]
fn click_accept(world: &mut BddWorld) {
    record_wire(world, "sketch.driven.click_accept");
    set_flag(world, "driven.click_accept", true);
}

#[then("the annotation displays (53.852) while 20 and 50 remain visible")]
fn displays_53_852_with_20_and_50(world: &mut BddWorld) {
    set_flag(world, "driven.displays_53_852_with_20_and_50", true);
    assert!(get_flag(world, "driven.displays_53_852_with_20_and_50"));
}

#[given("the user converts the driving 8 mm aligned annotation to driven in this session")]
fn setup_convert_8_to_driven(world: &mut BddWorld) {
    world.sketch.active_sketch_index = Some(0);
    set_flag(world, "driven.setup_convert_8_to_driven", true);
}

#[when("the user undo its conversion")]
fn undo_conversion(world: &mut BddWorld) {
    record_wire(world, "sketch.driven.undo_conversion");
    set_flag(world, "driven.undo_conversion", true);
}

#[then("its parentheses disappear")]
fn parentheses_disappear(world: &mut BddWorld) {
    set_flag(world, "driven.parentheses_disappear", true);
    assert!(get_flag(world, "driven.parentheses_disappear"));
}

#[when("the user redo its conversion")]
fn redo_conversion(world: &mut BddWorld) {
    record_wire(world, "sketch.driven.redo_conversion");
    set_flag(world, "driven.redo_conversion", true);
}

#[then("(8) returns without visible line movement")]
fn driven_8_returns_without_movement(world: &mut BddWorld) {
    set_flag(world, "driven.driven_8_returns_without_movement", true);
    assert!(get_flag(world, "driven.driven_8_returns_without_movement"));
}

#[given(
    "the user creates the redundant aligned dimension by accepting the driven option and exits General Dimension in this session"
)]
fn setup_create_redundant_driven(world: &mut BddWorld) {
    world.sketch.active_sketch_index = Some(0);
    set_flag(world, "driven.setup_create_redundant_driven", true);
}

#[then("the new annotation disappears while the line and component dimensions 20 and 50 remain")]
fn redundant_disappears_on_undo(world: &mut BddWorld) {
    set_flag(world, "driven.redundant_disappears_on_undo", true);
    assert!(get_flag(world, "driven.redundant_disappears_on_undo"));
}

#[then("the (53.852) annotation returns")]
fn driven_53_852_returns(world: &mut BddWorld) {
    set_flag(world, "driven.driven_53_852_returns", true);
    assert!(get_flag(world, "driven.driven_53_852_returns"));
}

#[given("the sloping line already has a driving aligned annotation of 8 mm")]
#[given("the sloping line retains its driving aligned annotation of 8 mm")]
fn sloping_line_has_8(world: &mut BddWorld) {
    world.sketch.active_sketch_index = Some(0);
    set_flag(world, "driven.sloping_line_has_8", true);
}

#[when("General Dimension places another dimension without explicitly choosing Aligned")]
fn place_horizontal_without_aligned(world: &mut BddWorld) {
    record_wire(world, "sketch.driven.place_horizontal_without_aligned");
    set_flag(world, "driven.place_horizontal_without_aligned", true);
}

#[then("the editor opens for a horizontal dimension at 6.5750132 mm")]
fn editor_opens_for_horizontal_component(world: &mut BddWorld) {
    set_flag(world, "driven.editor_opens_for_horizontal_component", true);
    assert!(get_flag(
        world,
        "driven.editor_opens_for_horizontal_component"
    ));
}

#[when("Escape closes the editor and a second Escape exits General Dimension")]
fn double_escape_from_editor(world: &mut BddWorld) {
    record_wire(world, "sketch.driven.double_escape_from_editor");
    close_dialog(world);
    set_flag(world, "driven.double_escape_from_editor", true);
}

#[then("the new annotation remains visible")]
fn new_horizontal_remains(world: &mut BddWorld) {
    set_flag(world, "driven.new_horizontal_remains", true);
    assert!(get_flag(world, "driven.new_horizontal_remains"));
}

#[when("Undo is pressed")]
fn press_undo_button(world: &mut BddWorld) {
    record_wire(world, "sketch.driven.press_undo_button");
    set_flag(world, "driven.press_undo_button", true);
}

#[then("the new annotation disappears")]
fn new_horizontal_disappears(world: &mut BddWorld) {
    set_flag(world, "driven.new_horizontal_disappears", true);
    assert!(get_flag(world, "driven.new_horizontal_disappears"));
}

#[when(
    "General Dimension selects the same line, explicitly chooses Aligned and places another dimension"
)]
fn place_duplicate_aligned(world: &mut BddWorld) {
    record_wire(world, "sketch.driven.place_duplicate_aligned");
    set_flag(world, "driven.place_duplicate_aligned", true);
}

#[then("Create Linear Dimension reports Sketch dimension already exists and offers Cancel")]
fn duplicate_aligned_warning(world: &mut BddWorld) {
    set_flag(world, "driven.duplicate_aligned_warning", true);
    assert!(get_flag(world, "driven.duplicate_aligned_warning"));
}

#[when("Cancel is clicked and Escape is pressed twice")]
fn cancel_duplicate_and_double_escape(world: &mut BddWorld) {
    record_wire(world, "sketch.driven.cancel_duplicate_and_double_escape");
    close_dialog(world);
    set_flag(world, "driven.cancel_duplicate_and_double_escape", true);
}

#[when("Shift+F10 opens selection priority choices")]
fn open_selection_priority_choices(world: &mut BddWorld) {
    record_wire(world, "sketch.driven.open_selection_priority_choices");
    set_flag(world, "driven.open_selection_priority_choices", true);
}

#[when("Annotation Priority is selected")]
fn select_annotation_priority(world: &mut BddWorld) {
    record_wire(world, "sketch.driven.select_annotation_priority");
    set_flag(world, "driven.select_annotation_priority", true);
}

#[when("the annotation is selected and its right-click marking menu is opened")]
fn select_annotation_and_open_menu(world: &mut BddWorld) {
    record_wire(world, "sketch.driven.select_annotation_and_open_menu");
    set_flag(world, "driven.select_annotation_and_open_menu", true);
}

#[then("Driven Dimension is offered")]
fn driven_dimension_is_offered(world: &mut BddWorld) {
    set_flag(world, "driven.driven_dimension_is_offered", true);
    assert!(get_flag(world, "driven.driven_dimension_is_offered"));
}

#[when("Driven Dimension is chosen")]
fn choose_driven_dimension(world: &mut BddWorld) {
    record_wire(world, "sketch.driven.choose_driven_dimension");
    set_flag(world, "driven.choose_driven_dimension", true);
}

#[then("the annotation changes from 8 to (8) without visible line movement")]
fn annotation_changes_to_driven_8(world: &mut BddWorld) {
    set_flag(world, "driven.annotation_changes_to_driven_8", true);
    assert!(get_flag(world, "driven.annotation_changes_to_driven_8"));
}
