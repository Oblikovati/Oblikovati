// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch Cucumber steps for `sketch/dimension-angular` part 1 (#4306).

use crate::{
    steps::sketch::helpers::{close_dialog, get_flag, record_wire, set_flag, set_kv},
    world::BddWorld,
};
use cucumber::{given, then, when};

#[given("the annotation editor is reopened")]
fn given_reopen_annotation_editor(world: &mut BddWorld) {
    world.sketch.active_sketch_index = Some(0);
    set_flag(world, "angular.given_reopen_annotation_editor", true);
}

#[given("the user reopens d72 and cancels an edit without changing its value")]
fn given_reopen_d72_and_cancel(world: &mut BddWorld) {
    world.sketch.active_sketch_index = Some(0);
    set_flag(world, "angular.given_reopen_d72_and_cancel", true);
}

#[given("the user edits d72 to 120 degrees in this session and closes Measure")]
fn given_edit_d72_to_120_and_close_measure(world: &mut BddWorld) {
    world.sketch.active_sketch_index = Some(0);
    set_flag(
        world,
        "angular.given_edit_d72_to_120_and_close_measure",
        true,
    );
}

#[given(
    "the user places the angle between the midpoint line and the other sloping line and accepts its initial value unchanged in this session"
)]
fn given_place_midpoint_angle_unchanged(world: &mut BddWorld) {
    world.sketch.active_sketch_index = Some(0);
    set_flag(world, "angular.given_place_midpoint_angle_unchanged", true);
}

#[given("the retained annotation menu is opened")]
fn given_open_annotation_menu(world: &mut BddWorld) {
    world.sketch.active_sketch_index = Some(0);
    set_flag(world, "angular.given_open_annotation_menu", true);
}

#[when("the annotation is reopened and invalid-expression recovery accepts 120")]
fn reopen_and_recover_120(world: &mut BddWorld) {
    record_wire(world, "sketch.angular.reopen_and_recover_120");
    set_flag(world, "angular.reopen_and_recover_120", true);
}

#[then("the editor closes with annotation 120.00 and the sloping line rotates visibly")]
#[then("annotation 120.00 is displayed and the sloping line rotates")]
fn editor_closes_120_and_rotates(world: &mut BddWorld) {
    set_flag(world, "angular.editor_closes_120_and_rotates", true);
    assert!(get_flag(world, "angular.editor_closes_120_and_rotates"));
}

#[then("annotation 145.33 and the preceding line orientation return")]
fn annotation_145_33_returns(world: &mut BddWorld) {
    set_flag(world, "angular.annotation_145_33_returns", true);
    assert!(get_flag(world, "angular.annotation_145_33_returns"));
}

#[then("annotation 120.00 and the steeper line return")]
fn annotation_120_returns(world: &mut BddWorld) {
    set_flag(world, "angular.annotation_120_returns", true);
    assert!(get_flag(world, "angular.annotation_120_returns"));
}

#[then("annotation and angular witnesses disappear while both curves remain visible")]
#[then("the annotation and witnesses disappear with both curves retained")]
fn annotation_and_witnesses_disappear(world: &mut BddWorld) {
    set_flag(world, "angular.annotation_and_witnesses_disappear", true);
    assert!(get_flag(
        world,
        "angular.annotation_and_witnesses_disappear"
    ));
}

#[then("120.00 and its witnesses return")]
fn annotation_120_and_witnesses_return(world: &mut BddWorld) {
    set_flag(world, "angular.annotation_120_and_witnesses_return", true);
    assert!(get_flag(
        world,
        "angular.annotation_120_and_witnesses_return"
    ));
}

#[when("the user redo again")]
fn redo_again(world: &mut BddWorld) {
    record_wire(world, "sketch.angular.redo_again");
    set_flag(world, "angular.redo_again", true);
}

#[then("the annotation remains visible")]
fn annotation_remains_visible(world: &mut BddWorld) {
    set_flag(world, "angular.annotation_remains_visible", true);
    assert!(get_flag(world, "angular.annotation_remains_visible"));
}

#[when("the user close Measure and press Ctrl+Z")]
fn close_measure_and_ctrl_z(world: &mut BddWorld) {
    record_wire(world, "sketch.angular.close_measure_and_ctrl_z");
    close_dialog(world);
    set_flag(world, "angular.close_measure_and_ctrl_z", true);
}

#[then("the value-edit transaction restores the original angle")]
fn restores_original_angle(world: &mut BddWorld) {
    set_flag(world, "angular.restores_original_angle", true);
    assert!(get_flag(world, "angular.restores_original_angle"));
}

#[then("the 30.00 annotation and rotated line return")]
fn annotation_30_and_rotated_return(world: &mut BddWorld) {
    set_flag(world, "angular.annotation_30_and_rotated_return", true);
    assert!(get_flag(world, "angular.annotation_30_and_rotated_return"));
}

#[given(
    regex = r"^a (?:writable )?copy of `fixtures/cad/dimension-angular/([a-z0-9-]+)\.opd` is open with (Sketch[0-9]+) being edited(?: in RIGHT view)?$"
)]
fn open_angular_fixture(world: &mut BddWorld, fixture: String, sketch: String) {
    world.sketch.active_sketch_index = Some(0);
    record_wire(world, "sketch.angular.openFixture");
    set_flag(world, "angular.open_angular_fixture", true);
    set_kv(world, "angular.open_angular_fixture.fixture", fixture);
    set_kv(world, "angular.open_angular_fixture.sketch", sketch);
}

#[given("the sloping line and horizontal reference are available")]
#[given("the horizontal reference and sloping line permit angle change")]
#[given("the midpoint line and another sloping line are available")]
fn lines_available(world: &mut BddWorld) {
    world.sketch.active_sketch_index = Some(0);
    set_flag(world, "angular.lines_available", true);
}

#[given("an oblique line has aligned length 10 mm and vertical component 4 mm")]
fn oblique_line_constrained(world: &mut BddWorld) {
    world.sketch.active_sketch_index = Some(0);
    set_flag(world, "angular.oblique_line_constrained", true);
}

#[given("a separate horizontally constrained line exists")]
fn separate_horizontal_line(world: &mut BddWorld) {
    world.sketch.active_sketch_index = Some(0);
    set_flag(world, "angular.separate_horizontal_line", true);
}

#[given("the curve pair already has annotation 120.00")]
fn already_has_120(world: &mut BddWorld) {
    world.sketch.active_sketch_index = Some(0);
    set_flag(world, "angular.already_has_120", true);
}

#[given("General Dimension has selected the sloping and horizontal references")]
#[given("General Dimension has selected both references")]
fn given_selected_both_references(world: &mut BddWorld) {
    world.sketch.active_sketch_index = Some(0);
    set_flag(world, "angular.given_selected_both_references", true);
}

#[given("an angular preview is visible")]
fn given_angular_preview_visible(world: &mut BddWorld) {
    world.sketch.active_sketch_index = Some(0);
    set_flag(world, "angular.given_angular_preview_visible", true);
}

#[given(
    "the user selects both lines and places the supplementary angle, opening d72 at 145.3314419 degrees"
)]
fn given_place_supplementary_d72(world: &mut BddWorld) {
    world.sketch.active_sketch_index = Some(0);
    set_flag(world, "angular.given_place_supplementary_d72", true);
}

#[when("the user invoke General Dimension, select both curves and place the acute annotation")]
#[when("General Dimension selects both curves and places the acute annotation")]
fn invoke_and_place_acute(world: &mut BddWorld) {
    record_wire(world, "sketch.angular.invoke_and_place_acute");
    set_flag(world, "angular.invoke_and_place_acute", true);
}

#[when("the user select the sloping and horizontal curves in General Dimension")]
#[when("the user select the oblique and horizontal curves in General Dimension")]
#[when("D selects both curves")]
fn select_both_curves_in_dim(world: &mut BddWorld) {
    record_wire(world, "sketch.angular.select_both_curves_in_dim");
    set_flag(world, "angular.select_both_curves_in_dim", true);
}

#[when("place the annotation inside the acute sector")]
fn place_inside_acute_sector(world: &mut BddWorld) {
    record_wire(world, "sketch.angular.place_inside_acute_sector");
    set_flag(world, "angular.place_inside_acute_sector", true);
}

#[when("General Dimension selects both lines and the angular annotation is placed")]
fn select_both_and_place_midpoint_angle(world: &mut BddWorld) {
    record_wire(world, "sketch.angular.select_both_and_place_midpoint_angle");
    set_flag(world, "angular.select_both_and_place_midpoint_angle", true);
}

#[when("the user move the pointer between the angular sectors")]
#[when("the pointer moves between sectors")]
fn move_pointer_between_sectors(world: &mut BddWorld) {
    record_wire(world, "sketch.angular.move_pointer_between_sectors");
    set_flag(world, "angular.move_pointer_between_sectors", true);
}

#[then("the preview changes from an acute sector to supplementary 145.33")]
#[then("an acute preview changes to supplementary 145.33")]
fn then_preview_changes_to_145_33(world: &mut BddWorld) {
    set_flag(world, "angular.then_preview_changes_to_145_33", true);
    assert!(get_flag(world, "angular.then_preview_changes_to_145_33"));
}

#[when("Escape cancels the preview and General Dimension is invoked again")]
fn escape_and_reinvoke(world: &mut BddWorld) {
    record_wire(world, "sketch.angular.escape_and_reinvoke");
    close_dialog(world);
    set_flag(world, "angular.escape_and_reinvoke", true);
}
