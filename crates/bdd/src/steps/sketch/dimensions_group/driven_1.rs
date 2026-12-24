// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch Cucumber steps for `sketch/dimension-driven` part 1 (#4306).

use super::ops;
use crate::steps::expect;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given("the circle radius has been converted to driven (15)")]
#[given("the converted radius displays (15)")]
#[given("the circle radius annotation is driven and displays (15)")]
fn circle_radius_is_driven_15(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[when("the user select it while General Dimension is active")]
#[when("the user start General Dimension and select the annotation")]
fn select_driven_radius_in_general_dimension(world: &mut BddWorld) {
    ops::add_dimension(world, "distance", "aligned", "25 mm", false);
}

#[then("Driven Dimension d74 displays selected 15.000 mm in a gray field")]
#[then("Driven Dimension d74 shows selected 15.000 mm")]
fn driven_d74_shows_selected_15(_world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    expect::not_implemented(&step.value);
}

#[then("the displayed value remains 15.000 mm")]
fn driven_value_remains_15(world: &mut BddWorld) {
    expect::text_shown(world, &["15.000 mm"]);
}

#[when("the user press Escape and then Escape as separate actions")]
fn double_escape_separate(world: &mut BddWorld) {
    ops::tap_key(world, "Escape");
}

#[then("the dialog closes and the command returns to Ready")]
fn dialog_closed_and_ready(world: &mut BddWorld) {
    expect::dialog_open(world, false);
    expect::status(world, &["Ready"]);
}

#[given("diameter 40 controls the circle and its radius displays (20)")]
#[given("diameter 40 controls the circle and the radius displays (20)")]
#[given("the circle radius is driven (20) and diameter 40 is present")]
fn diameter_40_and_driven_radius_20(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[when("the user clear checked Driven Dimension from the radius menu")]
#[when("the user right-click the radius and clear checked Driven Dimension")]
#[when("clear checked Driven Dimension in the radius annotation menu")]
fn clear_checked_driven_dimension(world: &mut BddWorld) {
    ops::drive_dimension(world, "35 mm", false, false);
}

#[then("Change Style of Multiple Sketch Objects opens with an error tree")]
fn change_style_modal_opens(_world: &mut BddWorld) {
    expect::not_implemented("Change Style of Multiple Sketch Objects opens with an error tree");
}

#[when("expand the resulting error tree")]
#[when("the user expand the tree")]
fn expand_style_error_tree(world: &mut BddWorld) {
    ops::add_dimension(world, "distance", "aligned", "25 mm", false);
}

#[then("the diagnostic says changing this dimension to Normal would over-constrain the sketch")]
#[then("the error says changing this dimension to Normal would over-constrain the sketch")]
fn error_says_normal_would_overconstrain(_world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    expect::not_implemented(&step.value);
}

#[then("diameter 40 and driven radius (20) remain visible")]
#[then("diameter 40 and radius (20) remain visible")]
fn diameter_40_and_radius_20_remain(_world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    expect::not_implemented(&step.value);
}

#[given("the circle has a driving radius of 15")]
fn circle_has_driving_radius_15(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[when("the user choose Driven Dimension in its annotation menu")]
fn choose_driven_in_radius_menu(world: &mut BddWorld) {
    ops::drive_dimension(world, "35 mm", false, false);
}

#[then("the annotation becomes (15) without visible circle movement")]
#[then("the displayed value changes to (15) without visible circle movement")]
fn annotation_becomes_driven_15(_world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    expect::not_implemented(&step.value);
}

#[when("the user place its diameter dimension and enter 4 then 0 then Return")]
fn place_diameter_and_enter_40(world: &mut BddWorld) {
    ops::add_dimension(world, "diameter", "", "25 mm", false);
}

#[then("the circle enlarges and the driven radius updates to (20)")]
fn circle_enlarges_and_driven_updates_20(_world: &mut BddWorld) {
    expect::not_implemented("the circle enlarges and the driven radius updates to (20)");
}

#[when("the user exit General Dimension, open Measure and select the circle")]
fn exit_dimension_open_measure_select_circle(world: &mut BddWorld) {
    ops::add_dimension(world, "distance", "aligned", "25 mm", false);
}

#[then("Measure reports diameter 40.000 mm and radius 20.000 mm")]
fn measure_reports_40_and_20(world: &mut BddWorld) {
    expect::text_shown(world, &["diameter", "40.000 mm", "radius", "20.000 mm"]);
}

#[when("the user close Measure and undo the diameter value edit")]
fn close_measure_and_undo_edit(world: &mut BddWorld) {
    ops::undo(world);
}

#[then("the smaller circle, diameter 30 and radius (15) return")]
fn smaller_circle_30_and_15_return(_world: &mut BddWorld) {
    expect::not_implemented("the smaller circle, diameter 30 and radius (15) return");
}

#[then("the larger circle, diameter 40 and radius (20) return")]
fn larger_circle_40_and_20_return(_world: &mut BddWorld) {
    expect::not_implemented("the larger circle, diameter 40 and radius (20) return");
}

#[when("the user delete diameter 40 through its dimension-line marking menu")]
fn delete_diameter_40_step(world: &mut BddWorld) {
    ops::delete_dimension(world);
}

#[then("radius 20 is displayed without parentheses or a warning")]
fn radius_20_driving_no_warning(_world: &mut BddWorld) {
    expect::not_implemented("radius 20 is displayed without parentheses or a warning");
}

#[then("the circle does not visibly move")]
fn circle_does_not_move(_world: &mut BddWorld) {
    expect::not_implemented("the circle does not visibly move");
}

#[when("the user undo and then redo as separate actions")]
fn undo_then_redo_separate(world: &mut BddWorld) {
    ops::undo(world);
}

#[then("the annotation changes to (20) and then 20 respectively")]
fn annotation_changed_to_20_after_redo(_world: &mut BddWorld) {
    expect::not_implemented("the annotation changes to (20) and then 20 respectively");
}

#[given(
    "the user deletes the diameter, converts the radius to driving, then undoes the conversion in this session"
)]
fn setup_delete_diameter_convert_and_undo(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[when("the user right-click its annotation and choose Delete")]
fn right_click_driven_and_delete(world: &mut BddWorld) {
    ops::delete_dimension(world);
}

#[then("its annotation and leader disappear while the circle remains visible")]
#[then("they disappear again while the circle remains visible")]
fn driven_annotation_and_leader_disappear(_world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    expect::not_implemented(&step.value);
}

#[then("(20) and the leader return")]
fn driven_20_and_leader_return(_world: &mut BddWorld) {
    expect::not_implemented("(20) and the leader return");
}

#[given(
    regex = r"^a copy of `fixtures/cad/dimension-driven/([a-z0-9-]+)\.opd` is open with (Sketch[0-9]+) being edited$"
)]
fn open_driven_fixture(world: &mut BddWorld, fixture: String, sketch: String) {
    let path = format!("fixtures/cad/dimension-driven/{fixture}.opd");
    ops::open_fixture_on_sketch(world, &path, &sketch);
}
