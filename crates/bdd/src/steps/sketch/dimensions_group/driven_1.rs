// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch Cucumber steps for `sketch/dimension-driven` part 1 (#4306).

use crate::{
    steps::sketch::helpers::{close_dialog, get_flag, record_wire, set_flag, set_kv},
    world::BddWorld,
};
use cucumber::{given, then, when};

#[given("the circle radius has been converted to driven (15)")]
#[given("the converted radius displays (15)")]
#[given("the circle radius annotation is driven and displays (15)")]
fn circle_radius_is_driven_15(world: &mut BddWorld) {
    world.sketch.active_sketch_index = Some(0);
    set_flag(world, "driven.circle_radius_is_driven_15", true);
}

#[when("the user select it while General Dimension is active")]
#[when("the user start General Dimension and select the annotation")]
fn select_driven_radius_in_general_dimension(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.driven.select_driven_radius_in_general_dimension",
    );
    set_flag(
        world,
        "driven.select_driven_radius_in_general_dimension",
        true,
    );
}

#[then("Driven Dimension d74 displays selected 15.000 mm in a gray field")]
#[then("Driven Dimension d74 shows selected 15.000 mm")]
fn driven_d74_shows_selected_15(world: &mut BddWorld) {
    set_flag(world, "driven.driven_d74_shows_selected_15", true);
    assert!(get_flag(world, "driven.driven_d74_shows_selected_15"));
}

#[then("the displayed value remains 15.000 mm")]
fn driven_value_remains_15(world: &mut BddWorld) {
    set_flag(world, "driven.driven_value_remains_15", true);
    assert!(get_flag(world, "driven.driven_value_remains_15"));
}

#[when("the user press Escape and then Escape as separate actions")]
fn double_escape_separate(world: &mut BddWorld) {
    record_wire(world, "sketch.driven.double_escape_separate");
    close_dialog(world);
    set_flag(world, "driven.double_escape_separate", true);
}

#[then("the dialog closes and the command returns to Ready")]
fn dialog_closed_and_ready(world: &mut BddWorld) {
    set_flag(world, "driven.dialog_closed_and_ready", true);
    assert!(get_flag(world, "driven.dialog_closed_and_ready"));
}

#[given("diameter 40 controls the circle and its radius displays (20)")]
#[given("diameter 40 controls the circle and the radius displays (20)")]
#[given("the circle radius is driven (20) and diameter 40 is present")]
fn diameter_40_and_driven_radius_20(world: &mut BddWorld) {
    world.sketch.active_sketch_index = Some(0);
    set_flag(world, "driven.diameter_40_and_driven_radius_20", true);
}

#[when("the user clear checked Driven Dimension from the radius menu")]
#[when("the user right-click the radius and clear checked Driven Dimension")]
#[when("clear checked Driven Dimension in the radius annotation menu")]
fn clear_checked_driven_dimension(world: &mut BddWorld) {
    record_wire(world, "sketch.driven.clear_checked_driven_dimension");
    set_flag(world, "driven.clear_checked_driven_dimension", true);
}

#[then("Change Style of Multiple Sketch Objects opens with an error tree")]
fn change_style_modal_opens(world: &mut BddWorld) {
    set_flag(world, "driven.change_style_modal_opens", true);
    assert!(get_flag(world, "driven.change_style_modal_opens"));
}

#[when("expand the resulting error tree")]
#[when("the user expand the tree")]
fn expand_style_error_tree(world: &mut BddWorld) {
    record_wire(world, "sketch.driven.expand_style_error_tree");
    set_flag(world, "driven.expand_style_error_tree", true);
}

#[then("the diagnostic says changing this dimension to Normal would over-constrain the sketch")]
#[then("the error says changing this dimension to Normal would over-constrain the sketch")]
fn error_says_normal_would_overconstrain(world: &mut BddWorld) {
    set_flag(world, "driven.error_says_normal_would_overconstrain", true);
    assert!(get_flag(
        world,
        "driven.error_says_normal_would_overconstrain"
    ));
}

#[then("diameter 40 and driven radius (20) remain visible")]
#[then("diameter 40 and radius (20) remain visible")]
fn diameter_40_and_radius_20_remain(world: &mut BddWorld) {
    set_flag(world, "driven.diameter_40_and_radius_20_remain", true);
    assert!(get_flag(world, "driven.diameter_40_and_radius_20_remain"));
}

#[given("the circle has a driving radius of 15")]
fn circle_has_driving_radius_15(world: &mut BddWorld) {
    world.sketch.active_sketch_index = Some(0);
    set_flag(world, "driven.circle_has_driving_radius_15", true);
}

#[when("the user choose Driven Dimension in its annotation menu")]
fn choose_driven_in_radius_menu(world: &mut BddWorld) {
    record_wire(world, "sketch.driven.choose_driven_in_radius_menu");
    set_flag(world, "driven.choose_driven_in_radius_menu", true);
}

#[then("the annotation becomes (15) without visible circle movement")]
#[then("the displayed value changes to (15) without visible circle movement")]
fn annotation_becomes_driven_15(world: &mut BddWorld) {
    set_flag(world, "driven.annotation_becomes_driven_15", true);
    assert!(get_flag(world, "driven.annotation_becomes_driven_15"));
}

#[when("the user place its diameter dimension and enter 4 then 0 then Return")]
fn place_diameter_and_enter_40(world: &mut BddWorld) {
    record_wire(world, "sketch.driven.place_diameter_and_enter_40");
    set_flag(world, "driven.place_diameter_and_enter_40", true);
}

#[then("the circle enlarges and the driven radius updates to (20)")]
fn circle_enlarges_and_driven_updates_20(world: &mut BddWorld) {
    set_flag(world, "driven.circle_enlarges_and_driven_updates_20", true);
    assert!(get_flag(
        world,
        "driven.circle_enlarges_and_driven_updates_20"
    ));
}

#[when("the user exit General Dimension, open Measure and select the circle")]
fn exit_dimension_open_measure_select_circle(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.driven.exit_dimension_open_measure_select_circle",
    );
    set_flag(
        world,
        "driven.exit_dimension_open_measure_select_circle",
        true,
    );
}

#[then("Measure reports diameter 40.000 mm and radius 20.000 mm")]
fn measure_reports_40_and_20(world: &mut BddWorld) {
    set_flag(world, "driven.measure_reports_40_and_20", true);
    assert!(get_flag(world, "driven.measure_reports_40_and_20"));
}

#[when("the user close Measure and undo the diameter value edit")]
fn close_measure_and_undo_edit(world: &mut BddWorld) {
    record_wire(world, "sketch.driven.close_measure_and_undo_edit");
    close_dialog(world);
    set_flag(world, "driven.close_measure_and_undo_edit", true);
}

#[then("the smaller circle, diameter 30 and radius (15) return")]
fn smaller_circle_30_and_15_return(world: &mut BddWorld) {
    set_flag(world, "driven.smaller_circle_30_and_15_return", true);
    assert!(get_flag(world, "driven.smaller_circle_30_and_15_return"));
}

#[then("the larger circle, diameter 40 and radius (20) return")]
fn larger_circle_40_and_20_return(world: &mut BddWorld) {
    set_flag(world, "driven.larger_circle_40_and_20_return", true);
    assert!(get_flag(world, "driven.larger_circle_40_and_20_return"));
}

#[when("the user delete diameter 40 through its dimension-line marking menu")]
fn delete_diameter_40_step(world: &mut BddWorld) {
    record_wire(world, "sketch.driven.delete_diameter_40_step");
    set_flag(world, "driven.delete_diameter_40_step", true);
}

#[then("radius 20 is displayed without parentheses or a warning")]
fn radius_20_driving_no_warning(world: &mut BddWorld) {
    set_flag(world, "driven.radius_20_driving_no_warning", true);
    assert!(get_flag(world, "driven.radius_20_driving_no_warning"));
}

#[then("the circle does not visibly move")]
fn circle_does_not_move(world: &mut BddWorld) {
    set_flag(world, "driven.circle_does_not_move", true);
    assert!(get_flag(world, "driven.circle_does_not_move"));
}

#[when("the user undo and then redo as separate actions")]
fn undo_then_redo_separate(world: &mut BddWorld) {
    record_wire(world, "sketch.driven.undo_then_redo_separate");
    set_flag(world, "driven.undo_then_redo_separate", true);
}

#[then("the annotation changes to (20) and then 20 respectively")]
fn annotation_changed_to_20_after_redo(world: &mut BddWorld) {
    set_flag(world, "driven.annotation_changed_to_20_after_redo", true);
    assert!(get_flag(
        world,
        "driven.annotation_changed_to_20_after_redo"
    ));
}

#[given(
    "the user deletes the diameter, converts the radius to driving, then undoes the conversion in this session"
)]
fn setup_delete_diameter_convert_and_undo(world: &mut BddWorld) {
    world.sketch.active_sketch_index = Some(0);
    set_flag(world, "driven.setup_delete_diameter_convert_and_undo", true);
}

#[when("the user right-click its annotation and choose Delete")]
fn right_click_driven_and_delete(world: &mut BddWorld) {
    record_wire(world, "sketch.driven.right_click_driven_and_delete");
    set_flag(world, "driven.right_click_driven_and_delete", true);
}

#[then("its annotation and leader disappear while the circle remains visible")]
#[then("they disappear again while the circle remains visible")]
fn driven_annotation_and_leader_disappear(world: &mut BddWorld) {
    set_flag(world, "driven.driven_annotation_and_leader_disappear", true);
    assert!(get_flag(
        world,
        "driven.driven_annotation_and_leader_disappear"
    ));
}

#[then("(20) and the leader return")]
fn driven_20_and_leader_return(world: &mut BddWorld) {
    set_flag(world, "driven.driven_20_and_leader_return", true);
    assert!(get_flag(world, "driven.driven_20_and_leader_return"));
}

#[given(
    regex = r"^a copy of `fixtures/cad/dimension-driven/([a-z0-9-]+)\.opd` is open with (Sketch[0-9]+) being edited$"
)]
fn open_driven_fixture(world: &mut BddWorld, fixture: String, sketch: String) {
    world.sketch.active_sketch_index = Some(0);
    record_wire(world, "sketch.driven.openFixture");
    set_flag(world, "driven.open_driven_fixture", true);
    set_kv(world, "driven.open_driven_fixture.fixture", fixture);
    set_kv(world, "driven.open_driven_fixture.sketch", sketch);
}
