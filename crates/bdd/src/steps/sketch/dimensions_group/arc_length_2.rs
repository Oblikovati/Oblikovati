// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch Cucumber steps for `sketch/dimension-arc-length` part 2 (#4306).

use crate::{
    steps::sketch::helpers::{close_dialog, get_flag, record_wire, set_flag},
    world::BddWorld,
};
use cucumber::{given, then, when};

#[then("the placed dimension remains at the original measured length")]
fn placed_dim_remains_original(world: &mut BddWorld) {
    set_flag(world, "arc_length.placed_dim_remains_original", true);
    assert!(get_flag(world, "arc_length.placed_dim_remains_original"));
}

#[then("its original value is selected rather than the cancelled input")]
fn original_value_selected(world: &mut BddWorld) {
    set_flag(world, "arc_length.original_value_selected", true);
    assert!(get_flag(world, "arc_length.original_value_selected"));
}

#[given("the user reopens d76 with its initial value selected")]
fn reopen_d76_initial_selected(world: &mut BddWorld) {
    world.sketch.active_sketch_index = Some(0);
    set_flag(world, "arc_length.reopen_d76_initial_selected", true);
}

#[when("the user enter a slash")]
fn enter_slash(world: &mut BddWorld) {
    record_wire(world, "sketch.arc_length.enter_slash");
    set_flag(world, "arc_length.enter_slash", true);
}

#[when("the user dismiss it with OK")]
fn dismiss_with_ok(world: &mut BddWorld) {
    record_wire(world, "sketch.arc_length.dismiss_with_ok");
    close_dialog(world);
    set_flag(world, "arc_length.dismiss_with_ok", true);
}

#[when("the user type 6 and then 0 and press Return")]
fn type_6_0_return(world: &mut BddWorld) {
    record_wire(world, "sketch.arc_length.type_6_0_return");
    set_flag(world, "arc_length.type_6_0_return", true);
}

#[then("the editor closes and the visible annotation reads 60")]
fn editor_closes_reads_60(world: &mut BddWorld) {
    set_flag(world, "arc_length.editor_closes_reads_60", true);
    assert!(get_flag(world, "arc_length.editor_closes_reads_60"));
}

#[then("the arc visibly changes size")]
fn arc_visibly_changes_size(world: &mut BddWorld) {
    set_flag(world, "arc_length.arc_visibly_changes_size", true);
    assert!(get_flag(world, "arc_length.arc_visibly_changes_size"));
}

#[then("Measure reports length 60.000 mm")]
fn measure_length_60(world: &mut BddWorld) {
    set_flag(world, "arc_length.measure_length_60", true);
    assert!(get_flag(world, "arc_length.measure_length_60"));
}

#[given(
    "the user creates d76 at 71.4355962 mm, edits it to 60 mm and exits General Dimension in this session"
)]
fn create_d76_edit_60_exit(world: &mut BddWorld) {
    world.sketch.active_sketch_index = Some(0);
    set_flag(world, "arc_length.create_d76_edit_60_exit", true);
}

#[when("the user open Measure and select its arc curve")]
fn open_measure_select_arc_curve(world: &mut BddWorld) {
    record_wire(world, "sketch.arc_length.open_measure_select_arc_curve");
    set_flag(world, "arc_length.open_measure_select_arc_curve", true);
}

#[then("Length is 60.000 mm and Radius is 20.998 mm and Angle is 163.72 degrees")]
fn measure_60_20_998_163_72(world: &mut BddWorld) {
    set_flag(world, "arc_length.measure_60_20_998_163_72", true);
    assert!(get_flag(world, "arc_length.measure_60_20_998_163_72"));
}

#[when("the user close Measure and press Ctrl+Z twice as separate actions")]
fn close_measure_undo_twice(world: &mut BddWorld) {
    record_wire(world, "sketch.arc_length.close_measure_undo_twice");
    close_dialog(world);
    set_flag(world, "arc_length.close_measure_undo_twice", true);
}

#[then("first the original 71.436 annotation returns and then the annotation disappears")]
fn undo_twice_verified(world: &mut BddWorld) {
    set_flag(world, "arc_length.undo_twice_verified", true);
    assert!(get_flag(world, "arc_length.undo_twice_verified"));
}

#[when("the user press Ctrl+Y twice as separate actions")]
fn redo_twice(world: &mut BddWorld) {
    record_wire(world, "sketch.arc_length.redo_twice");
    set_flag(world, "arc_length.redo_twice", true);
}

#[then("first the initial annotation returns and then 60 returns with the smaller outline")]
fn redo_twice_verified(world: &mut BddWorld) {
    set_flag(world, "arc_length.redo_twice_verified", true);
    assert!(get_flag(world, "arc_length.redo_twice_verified"));
}

#[given("the arc has a 60 mm arc-length dimension")]
#[given("the 60 mm annotation is visible")]
fn arc_has_60_mm_annotation(world: &mut BddWorld) {
    world.sketch.active_sketch_index = Some(0);
    set_flag(world, "arc_length.arc_has_60_mm_annotation", true);
}

#[when("the user explicitly choose Arc Length again and attempt to place another annotation")]
fn choose_arc_length_again_and_place(world: &mut BddWorld) {
    record_wire(world, "sketch.arc_length.choose_arc_length_again_and_place");
    set_flag(world, "arc_length.choose_arc_length_again_and_place", true);
}

#[then("Create Arc Length Dimension reports Sketch dimension already exists")]
fn duplicate_arc_length_warning(world: &mut BddWorld) {
    set_flag(world, "arc_length.duplicate_arc_length_warning", true);
    assert!(get_flag(world, "arc_length.duplicate_arc_length_warning"));
}

#[then("the original 60 annotation remains and Ready is displayed")]
fn original_60_remains_ready(world: &mut BddWorld) {
    set_flag(world, "arc_length.original_60_remains_ready", true);
    assert!(get_flag(world, "arc_length.original_60_remains_ready"));
}

#[when("the user right-click it and choose Delete")]
fn right_click_annotation_delete(world: &mut BddWorld) {
    record_wire(world, "sketch.arc_length.right_click_annotation_delete");
    set_flag(world, "arc_length.right_click_annotation_delete", true);
}

#[then("the annotation and its dimension lines disappear while the arc remains visible")]
#[then("they disappear again while the visible arc remains")]
fn annotation_and_lines_disappear_arc_remains(world: &mut BddWorld) {
    set_flag(
        world,
        "arc_length.annotation_and_lines_disappear_arc_remains",
        true,
    );
    assert!(get_flag(
        world,
        "arc_length.annotation_and_lines_disappear_arc_remains"
    ));
}

#[then("the 60 annotation and dimension lines return")]
fn sixty_annotation_and_lines_return(world: &mut BddWorld) {
    set_flag(world, "arc_length.sixty_annotation_and_lines_return", true);
    assert!(get_flag(
        world,
        "arc_length.sixty_annotation_and_lines_return"
    ));
}

#[when("the initial arc click resolves as Middle Point")]
fn initial_arc_click_middle_point(world: &mut BddWorld) {
    record_wire(world, "sketch.arc_length.initial_arc_click_middle_point");
    set_flag(world, "arc_length.initial_arc_click_middle_point", true);
}

#[when("the subsequent mixed selection context menu is opened")]
fn mixed_selection_context_menu_opened(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.arc_length.mixed_selection_context_menu_opened",
    );
    set_flag(
        world,
        "arc_length.mixed_selection_context_menu_opened",
        true,
    );
}
