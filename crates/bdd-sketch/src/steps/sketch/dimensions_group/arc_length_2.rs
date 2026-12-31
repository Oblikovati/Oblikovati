// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch Cucumber steps for `sketch/dimension-arc-length` part 2 (#4306).

use super::super::{
    measure_tool,
    pick::{self, Target},
};
use super::{annotation, ops, round_tool};
use crate::steps::expect;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[then("the placed dimension remains at the original measured length")]
fn placed_dim_remains_original(world: &mut BddWorld) {
    round_tool::editor_closed(world);
    annotation::shown(world, &["15.657"]);
}

#[then("its original value is selected rather than the cancelled input")]
fn original_value_selected(world: &mut BddWorld) {
    round_tool::editor_holds(world, "d73", "15.6566992 mm");
}

#[given("the user reopens d76 with its initial value selected")]
fn reopen_d76_initial_selected(world: &mut BddWorld) {
    round_tool::reopen(world, "71.436");
    annotation::note_shape(world);
}

#[when("the user enter a slash")]
fn enter_slash(world: &mut BddWorld) {
    round_tool::type_keys(world, "/");
}

#[when("the user dismiss it with OK")]
fn dismiss_with_ok(world: &mut BddWorld) {
    ops::click_ui(world, "OK");
}

#[when("the user type 6 and then 0 and press Return")]
fn type_6_0_return(world: &mut BddWorld) {
    annotation::type_value(world, "60");
}

#[then("the editor closes and the visible annotation reads 60")]
fn editor_closes_reads_60(world: &mut BddWorld) {
    round_tool::editor_closed(world);
    annotation::shown(world, &["60"]);
}

#[then("the arc visibly changes size")]
fn arc_visibly_changes_size(world: &mut BddWorld) {
    annotation::shape_changed(world);
}

#[then("Measure reports length 60.000 mm")]
fn measure_length_60(world: &mut BddWorld) {
    measure_tool::reports(world, &["Length 60.000 mm"]);
}

#[given(
    "the user creates d76 at 71.4355962 mm, edits it to 60 mm and exits General Dimension in this session"
)]
fn create_d76_edit_60_exit(world: &mut BddWorld) {
    round_tool::make(world, (Target::ArcNearStart, "Arc Length"), "60");
    annotation::note_shape(world);
}

#[when("the user open Measure and select its arc curve")]
fn open_measure_select_arc_curve(world: &mut BddWorld) {
    round_tool::measure(world, Target::ArcNearStart);
}

#[then("Length is 60.000 mm and Radius is 20.998 mm and Angle is 163.72 degrees")]
fn measure_60_20_998_163_72(world: &mut BddWorld) {
    measure_tool::reports(
        world,
        &["Length 60.000 mm", "Radius 20.998 mm", "Angle 163.72 deg"],
    );
}

#[when("the user close Measure and press Ctrl+Z twice as separate actions")]
fn close_measure_undo_twice(world: &mut BddWorld) {
    measure_tool::close(world);
    ops::undo(world);
    annotation::shown(world, &["71.436"]);
    ops::undo(world);
}

#[then("first the original 71.436 annotation returns and then the annotation disappears")]
fn undo_twice_verified(world: &mut BddWorld) {
    round_tool::text_gone(world, "71.436", "arc");
}

#[when("the user press Ctrl+Y twice as separate actions")]
fn redo_twice(world: &mut BddWorld) {
    ops::redo(world);
    annotation::shown(world, &["71.436"]);
    ops::redo(world);
}

#[then("first the initial annotation returns and then 60 returns with the smaller outline")]
fn redo_twice_verified(world: &mut BddWorld) {
    annotation::shown(world, &["60"]);
    annotation::shape_unmoved(world);
}

#[given("the arc has a 60 mm arc-length dimension")]
#[given("the 60 mm annotation is visible")]
fn arc_has_60_mm_annotation(world: &mut BddWorld) {
    annotation::shown(world, &["60"]);
}

#[when("the user explicitly choose Arc Length again and attempt to place another annotation")]
fn choose_arc_length_again_and_place(world: &mut BddWorld) {
    round_tool::place_size(world, Target::ArcNearStart, "Arc Length");
}

#[then("Create Arc Length Dimension reports Sketch dimension already exists")]
fn duplicate_arc_length_warning(world: &mut BddWorld) {
    round_tool::exists_already(world, "Create Arc Length Dimension");
}

#[then("the original 60 annotation remains and Ready is displayed")]
fn original_60_remains_ready(world: &mut BddWorld) {
    annotation::shown(world, &["60"]);
    expect::status(world, &["Ready"]);
}

#[when("the user right-click it and choose Delete")]
fn right_click_annotation_delete(world: &mut BddWorld) {
    annotation::choose_in_menu(world, "60", "Delete");
}

#[then("the annotation and its dimension lines disappear while the arc remains visible")]
#[then("they disappear again while the visible arc remains")]
fn annotation_and_lines_disappear_arc_remains(world: &mut BddWorld) {
    round_tool::text_gone(world, "60", "arc");
}

#[then("the 60 annotation and dimension lines return")]
fn sixty_annotation_and_lines_return(world: &mut BddWorld) {
    annotation::shown(world, &["60"]);
}

#[when("the initial arc click resolves as Middle Point")]
fn initial_arc_click_middle_point(world: &mut BddWorld) {
    pick::click(world, Target::Arc);
    pick::cue_is_shown(world, "Middle Point");
}

#[when("the subsequent mixed selection context menu is opened")]
fn mixed_selection_context_menu_opened(world: &mut BddWorld) {
    pick::click(world, Target::ArcNearStart);
    pick::right_click(world, Target::Empty);
}
