// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch Cucumber steps for `sketch/dimension-angular` part 1 (#4306).

use super::super::{
    measure_tool,
    pick::{self, Target},
};
use super::{angle_tool, annotation, line_tool, ops, round_tool};
use crate::steps::expect;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given("the annotation editor is reopened")]
fn given_reopen_annotation_editor(world: &mut BddWorld) {
    angle_tool::reopen(world, 145.33);
}

#[given("the user reopens d72 and cancels an edit without changing its value")]
fn given_reopen_d72_and_cancel(world: &mut BddWorld) {
    angle_tool::reopen(world, 145.33);
    round_tool::leave(world);
    angle_tool::text(world, 145.33);
}

#[given("the user edits d72 to 120 degrees in this session and closes Measure")]
fn given_edit_d72_to_120_and_close_measure(world: &mut BddWorld) {
    angle_tool::reopen(world, 145.33);
    annotation::type_value(world, "120");
    round_tool::leave(world);
    angle_tool::turned_to(world, 120.0);
}

#[given(
    "the user places the angle between the midpoint line and the other sloping line and accepts its initial value unchanged in this session"
)]
fn given_place_midpoint_angle_unchanged(world: &mut BddWorld) {
    angle_tool::place(world);
    expect::text_shown(world, &["Edit Dimension : d17"]);
    line_tool::accept(world);
    let text = annotation::first_text(world);
    annotation::note_text(world, &text);
}

#[given("the retained annotation menu is opened")]
fn given_open_annotation_menu(world: &mut BddWorld) {
    let text = angle_tool::text(world, 120.0);
    annotation::right_click(world, &text);
    expect::text_shown(world, &["Delete"]);
}

#[when("the annotation is reopened and invalid-expression recovery accepts 120")]
fn reopen_and_recover_120(world: &mut BddWorld) {
    angle_tool::reopen(world, 145.33);
    round_tool::type_keys(world, "/");
    ops::tap_key(world, "Return");
    expect::text_shown(world, &["The expression cannot be evaluated"]);
    ops::click_ui(world, "OK");
    annotation::type_value(world, "120");
}

#[then("the editor closes with annotation 120.00 and the sloping line rotates visibly")]
#[then("annotation 120.00 is displayed and the sloping line rotates")]
fn editor_closes_120_and_rotates(world: &mut BddWorld) {
    angle_tool::turned_to(world, 120.0);
}

#[then("annotation 145.33 and the preceding line orientation return")]
fn annotation_145_33_returns(world: &mut BddWorld) {
    angle_tool::text(world, 145.33);
    annotation::shape_unmoved(world);
}

#[then("annotation 120.00 and the steeper line return")]
fn annotation_120_returns(world: &mut BddWorld) {
    angle_tool::turned_to(world, 120.0);
}

#[then("annotation and angular witnesses disappear while both curves remain visible")]
#[then("the annotation and witnesses disappear with both curves retained")]
fn annotation_and_witnesses_disappear(world: &mut BddWorld) {
    angle_tool::absent(world, 120.0);
    angle_tool::only_lines(world);
}

#[then("120.00 and its witnesses return")]
fn annotation_120_and_witnesses_return(world: &mut BddWorld) {
    angle_tool::text(world, 120.0);
}

#[when("the user redo again")]
fn redo_again(world: &mut BddWorld) {
    ops::redo(world);
}

#[then("the annotation remains visible")]
fn annotation_remains_visible(world: &mut BddWorld) {
    let text = annotation::noted_text(world);
    annotation::shown(world, &[&text]);
}

#[when("the user close Measure and press Ctrl+Z")]
fn close_measure_and_ctrl_z(world: &mut BddWorld) {
    measure_tool::close(world);
    ops::undo(world);
}

#[then("the value-edit transaction restores the original angle")]
fn restores_original_angle(world: &mut BddWorld) {
    angle_tool::text(world, 22.6);
    annotation::shape_unmoved(world);
}

#[then("the 30.00 annotation and rotated line return")]
fn annotation_30_and_rotated_return(world: &mut BddWorld) {
    angle_tool::turned_to(world, 30.0);
}

#[given(
    regex = r"^a (?:writable )?copy of `fixtures/cad/dimension-angular/([a-z0-9-]+)\.opd` is open with (Sketch[0-9]+) being edited( in RIGHT view)?$"
)]
fn open_angular_fixture(world: &mut BddWorld, fixture: String, sketch: String, view: String) {
    let path = format!("fixtures/cad/dimension-angular/{fixture}.opd");
    ops::open_fixture_on_sketch(world, &path, &sketch);
    ops::apply_view_capture(world, &view);
}

#[given("the sloping line and horizontal reference are available")]
#[given("the horizontal reference and sloping line permit angle change")]
#[given("the midpoint line and another sloping line are available")]
fn lines_available(world: &mut BddWorld) {
    expect::sketch_has(world, "line", 2);
}

#[given("an oblique line has aligned length 10 mm and vertical component 4 mm")]
fn oblique_line_constrained(world: &mut BddWorld) {
    annotation::shown(world, &["10", "4"]);
}

#[given("a separate horizontally constrained line exists")]
fn separate_horizontal_line(world: &mut BddWorld) {
    line_tool::spans(world, 1, [15.0, 0.0]);
}

#[given("the curve pair already has annotation 120.00")]
fn already_has_120(world: &mut BddWorld) {
    angle_tool::text(world, 120.0);
}

#[given("General Dimension has selected the sloping and horizontal references")]
#[given("General Dimension has selected both references")]
fn given_selected_both_references(world: &mut BddWorld) {
    let lines = angle_tool::both_lines(world);
    line_tool::select(world, &lines);
}

#[given("an angular preview is visible")]
fn given_angular_preview_visible(world: &mut BddWorld) {
    pick::hover(world, Target::Empty);
    line_tool::size_follows_pointer(world);
}

#[given(
    "the user selects both lines and places the supplementary angle, opening d72 at 145.3314419 degrees"
)]
fn given_place_supplementary_d72(world: &mut BddWorld) {
    angle_tool::place(world);
    round_tool::editor_holds(world, "d72", "145.3314419 deg");
}

#[when("the user invoke General Dimension, select both curves and place the acute annotation")]
#[when("General Dimension selects both curves and places the acute annotation")]
fn invoke_and_place_acute(world: &mut BddWorld) {
    angle_tool::place(world);
}

#[when("the user select the sloping and horizontal curves in General Dimension")]
#[when("the user select the oblique and horizontal curves in General Dimension")]
#[when("D selects both curves")]
fn select_both_curves_in_dim(world: &mut BddWorld) {
    let lines = angle_tool::both_lines(world);
    annotation::note_shape(world);
    line_tool::select(world, &lines);
}

#[when("place the annotation inside the acute sector")]
fn place_inside_acute_sector(world: &mut BddWorld) {
    // The sloping line is above the horizontal one, and they open to the right.
    let Target::At([x, y]) = line_tool::middle(world, 1) else {
        unreachable!("the middle of a line is a place");
    };
    pick::click(world, Target::At([x + 0.6, y / 2.0]));
}

#[when("General Dimension selects both lines and the angular annotation is placed")]
fn select_both_and_place_midpoint_angle(world: &mut BddWorld) {
    angle_tool::place(world);
}

#[when("the user move the pointer between the angular sectors")]
#[when("the pointer moves between sectors")]
fn move_pointer_between_sectors(world: &mut BddWorld) {
    let Target::At([x, y]) = line_tool::middle(world, 1) else {
        unreachable!("the middle of a line is a place");
    };
    pick::hover(world, Target::At([x, y / 2.0]));
    angle_tool::text(world, 34.67);
    pick::hover(world, Target::At([x - 1.0, y + 1.0]));
}

#[then("the preview changes from an acute sector to supplementary 145.33")]
#[then("an acute preview changes to supplementary 145.33")]
fn then_preview_changes_to_145_33(world: &mut BddWorld) {
    angle_tool::text(world, 145.33);
}

#[when("Escape cancels the preview and General Dimension is invoked again")]
fn escape_and_reinvoke(world: &mut BddWorld) {
    round_tool::leave(world);
    round_tool::press_d(world);
}
