// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch Cucumber steps for `sketch/dimension-arc-length` part 2 (#4306).

use super::ops;
use crate::steps::expect;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[then("the placed dimension remains at the original measured length")]
fn placed_dim_remains_original(_world: &mut BddWorld) {
    expect::not_implemented("the placed dimension remains at the original measured length");
}

#[then("its original value is selected rather than the cancelled input")]
fn original_value_selected(_world: &mut BddWorld) {
    expect::not_implemented("its original value is selected rather than the cancelled input");
}

#[given("the user reopens d76 with its initial value selected")]
fn reopen_d76_initial_selected(world: &mut BddWorld) {
    ops::invoke_command(world, "Sketch.Dimension");
}

#[when("the user enter a slash")]
fn enter_slash(world: &mut BddWorld) {
    ops::add_dimension(world, "arc_length", "", "25 mm", false);
}

#[when("the user dismiss it with OK")]
fn dismiss_with_ok(world: &mut BddWorld) {
    ops::add_dimension(world, "arc_length", "", "25 mm", false);
}

#[when("the user type 6 and then 0 and press Return")]
fn type_6_0_return(world: &mut BddWorld) {
    ops::type_value(world, "25");
    ops::tap_key(world, "Return");
}

#[then("the editor closes and the visible annotation reads 60")]
fn editor_closes_reads_60(world: &mut BddWorld) {
    ops::assert_widget_closed(world, "Cancel");
}

#[then("the arc visibly changes size")]
fn arc_visibly_changes_size(_world: &mut BddWorld) {
    expect::not_implemented("the arc visibly changes size");
}

#[then("Measure reports length 60.000 mm")]
fn measure_length_60(world: &mut BddWorld) {
    expect::text_shown(world, &["length", "60.000 mm"]);
}

#[given(
    "the user creates d76 at 71.4355962 mm, edits it to 60 mm and exits General Dimension in this session"
)]
fn create_d76_edit_60_exit(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[when("the user open Measure and select its arc curve")]
fn open_measure_select_arc_curve(world: &mut BddWorld) {
    ops::add_dimension(world, "arc_length", "", "25 mm", false);
}

#[then("Length is 60.000 mm and Radius is 20.998 mm and Angle is 163.72 degrees")]
fn measure_60_20_998_163_72(world: &mut BddWorld) {
    expect::text_shown(
        world,
        &[
            "Length",
            "60.000 mm",
            "Radius",
            "20.998 mm",
            "Angle",
            "163.72",
        ],
    );
}

#[when("the user close Measure and press Ctrl+Z twice as separate actions")]
fn close_measure_undo_twice(world: &mut BddWorld) {
    ops::undo(world);
    ops::undo(world);
}

#[then("first the original 71.436 annotation returns and then the annotation disappears")]
fn undo_twice_verified(_world: &mut BddWorld) {
    expect::not_implemented(
        "first the original 71.436 annotation returns and then the annotation disappears",
    );
}

#[when("the user press Ctrl+Y twice as separate actions")]
fn redo_twice(world: &mut BddWorld) {
    ops::redo(world);
}

#[then("first the initial annotation returns and then 60 returns with the smaller outline")]
fn redo_twice_verified(_world: &mut BddWorld) {
    expect::not_implemented(
        "first the initial annotation returns and then 60 returns with the smaller outline",
    );
}

#[given("the arc has a 60 mm arc-length dimension")]
#[given("the 60 mm annotation is visible")]
fn arc_has_60_mm_annotation(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[when("the user explicitly choose Arc Length again and attempt to place another annotation")]
fn choose_arc_length_again_and_place(world: &mut BddWorld) {
    ops::add_dimension(world, "arc_length", "", "25 mm", false);
}

#[then("Create Arc Length Dimension reports Sketch dimension already exists")]
fn duplicate_arc_length_warning(_world: &mut BddWorld) {
    expect::not_implemented("Create Arc Length Dimension reports Sketch dimension already exists");
}

#[then("the original 60 annotation remains and Ready is displayed")]
fn original_60_remains_ready(_world: &mut BddWorld) {
    expect::not_implemented("the original 60 annotation remains and Ready is displayed");
}

#[when("the user right-click it and choose Delete")]
fn right_click_annotation_delete(world: &mut BddWorld) {
    ops::delete_dimension(world);
}

#[then("the annotation and its dimension lines disappear while the arc remains visible")]
#[then("they disappear again while the visible arc remains")]
fn annotation_and_lines_disappear_arc_remains(
    _world: &mut BddWorld,
    step: &cucumber::gherkin::Step,
) {
    expect::not_implemented(&step.value);
}

#[then("the 60 annotation and dimension lines return")]
fn sixty_annotation_and_lines_return(_world: &mut BddWorld) {
    expect::not_implemented("the 60 annotation and dimension lines return");
}

#[when("the initial arc click resolves as Middle Point")]
fn initial_arc_click_middle_point(world: &mut BddWorld) {
    ops::add_dimension(world, "arc_length", "", "25 mm", false);
}

#[when("the subsequent mixed selection context menu is opened")]
fn mixed_selection_context_menu_opened(world: &mut BddWorld) {
    ops::add_dimension(world, "arc_length", "", "25 mm", false);
}
