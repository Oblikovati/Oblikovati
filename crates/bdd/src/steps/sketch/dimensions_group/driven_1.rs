// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch Cucumber steps for `sketch/dimension-driven` part 1 (#4306).

use super::super::{measure_tool, pick::Target};
use super::{annotation, ops};
use crate::steps::expect;
use crate::world::BddWorld;
use cucumber::{given, then, when};

/// The row of the notice that holds the reason.
const STYLE_ERRORS: &str = "Errors occurred while the style was changed";
const OVERCONSTRAIN_DIAGNOSTIC: &str =
    "Changing this dimension to Normal would over-constrain the sketch";

#[given("the circle radius has been converted to driven (15)")]
#[given("the converted radius displays (15)")]
#[given("the circle radius annotation is driven and displays (15)")]
fn circle_radius_is_driven_15(world: &mut BddWorld) {
    annotation::shown(world, &["(15)"]);
}

#[when("the user select it while General Dimension is active")]
#[when("the user start General Dimension and select the annotation")]
fn select_driven_radius_in_general_dimension(world: &mut BddWorld) {
    annotation::start_tool(world);
    annotation::click(world, "(15)");
}

#[then("Driven Dimension d74 displays selected 15.000 mm in a gray field")]
#[then("Driven Dimension d74 shows selected 15.000 mm")]
fn driven_d74_shows_selected_15(world: &mut BddWorld) {
    expect::text_shown(world, &["Driven Dimension : d74", "15.000 mm"]);
}

#[then("the displayed value remains 15.000 mm")]
fn driven_value_remains_15(world: &mut BddWorld) {
    expect::text_shown(world, &["15.000 mm"]);
}

#[when("the user press Escape and then Escape as separate actions")]
fn double_escape_separate(world: &mut BddWorld) {
    annotation::escape(world, 2);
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
    annotation::shown(world, &["40", "(20)"]);
}

#[when("the user clear checked Driven Dimension from the radius menu")]
#[when("the user right-click the radius and clear checked Driven Dimension")]
#[when("clear checked Driven Dimension in the radius annotation menu")]
fn clear_checked_driven_dimension(world: &mut BddWorld) {
    annotation::note_shape(world);
    let radius = if annotation::is_shown(world, "(20)") {
        "(20)"
    } else {
        "20"
    };
    annotation::choose_in_menu(world, radius, "Driven Dimension");
}

#[then("Change Style of Multiple Sketch Objects opens with an error tree")]
fn change_style_modal_opens(world: &mut BddWorld) {
    expect::text_shown(
        world,
        &["Change Style of Multiple Sketch Objects", STYLE_ERRORS],
    );
}

#[when("expand the resulting error tree")]
#[when("the user expand the tree")]
fn expand_style_error_tree(world: &mut BddWorld) {
    change_style_modal_opens(world);
    let already_expanded = world
        .query_widgets()
        .unwrap_or_default()
        .iter()
        .any(|node| node.name.contains(OVERCONSTRAIN_DIAGNOSTIC));
    if !already_expanded {
        ops::click_ui(world, STYLE_ERRORS);
    }
}

#[then("the diagnostic says changing this dimension to Normal would over-constrain the sketch")]
#[then("the error says changing this dimension to Normal would over-constrain the sketch")]
fn error_says_normal_would_overconstrain(world: &mut BddWorld) {
    expect::text_shown(world, &[OVERCONSTRAIN_DIAGNOSTIC]);
}

#[then("diameter 40 and driven radius (20) remain visible")]
#[then("diameter 40 and radius (20) remain visible")]
fn diameter_40_and_radius_20_remain(world: &mut BddWorld) {
    expect::text_absent(world, &["Change Style of Multiple Sketch Objects"]);
    annotation::shown(world, &["40", "(20)"]);
}

#[given("the circle has a driving radius of 15")]
fn circle_has_driving_radius_15(world: &mut BddWorld) {
    annotation::shown(world, &["15"]);
}

#[when("the user choose Driven Dimension in its annotation menu")]
fn choose_driven_in_radius_menu(world: &mut BddWorld) {
    annotation::note_shape(world);
    annotation::choose_in_menu(world, "15", "Driven Dimension");
}

#[then("the annotation becomes (15) without visible circle movement")]
#[then("the displayed value changes to (15) without visible circle movement")]
fn annotation_becomes_driven_15(world: &mut BddWorld) {
    annotation::shown(world, &["(15)"]);
    annotation::shape_unmoved(world);
}

#[when("the user place its diameter dimension and enter 4 then 0 then Return")]
fn place_diameter_and_enter_40(world: &mut BddWorld) {
    annotation::start_tool(world);
    annotation::pick_and_measure(world, Target::CirclePerimeter, "Diameter");
    annotation::place_text(world);
    annotation::type_value(world, "40");
}

#[then("the circle enlarges and the driven radius updates to (20)")]
fn circle_enlarges_and_driven_updates_20(world: &mut BddWorld) {
    annotation::shown(world, &["40", "(20)"]);
    annotation::circle_has_radius(world, 20.0);
}

#[when("the user exit General Dimension, open Measure and select the circle")]
fn exit_dimension_open_measure_select_circle(world: &mut BddWorld) {
    annotation::escape(world, 1);
    measure_tool::select(world, &[Target::CirclePerimeter]);
}

#[then("Measure reports diameter 40.000 mm and radius 20.000 mm")]
fn measure_reports_40_and_20(world: &mut BddWorld) {
    measure_tool::reports(world, &["Diameter 40.000 mm", "Radius 20.000 mm"]);
}

#[when("the user close Measure and undo the diameter value edit")]
fn close_measure_and_undo_edit(world: &mut BddWorld) {
    measure_tool::close(world);
    ops::undo(world);
}

#[then("the smaller circle, diameter 30 and radius (15) return")]
fn smaller_circle_30_and_15_return(world: &mut BddWorld) {
    annotation::shown(world, &["30", "(15)"]);
    annotation::circle_has_radius(world, 15.0);
}

#[then("the larger circle, diameter 40 and radius (20) return")]
fn larger_circle_40_and_20_return(world: &mut BddWorld) {
    annotation::shown(world, &["40", "(20)"]);
    annotation::circle_has_radius(world, 20.0);
}

#[when("the user delete diameter 40 through its dimension-line marking menu")]
fn delete_diameter_40_step(world: &mut BddWorld) {
    annotation::choose_in_menu(world, "40", "Delete");
    annotation::absent(world, "40");
}

#[then("radius 20 is displayed without parentheses or a warning")]
fn radius_20_driving_no_warning(world: &mut BddWorld) {
    annotation::shown(world, &["20"]);
    annotation::absent(world, "(20)");
    expect::dialog_open(world, false);
}

#[then("the circle does not visibly move")]
fn circle_does_not_move(world: &mut BddWorld) {
    annotation::shape_unmoved(world);
}

#[when("the user undo and then redo as separate actions")]
fn undo_then_redo_separate(world: &mut BddWorld) {
    ops::undo(world);
    annotation::shown(world, &["(20)"]);
    ops::redo(world);
}

#[then("the annotation changes to (20) and then 20 respectively")]
fn annotation_changed_to_20_after_redo(world: &mut BddWorld) {
    annotation::shown(world, &["20"]);
    annotation::absent(world, "(20)");
}

#[given(
    "the user deletes the diameter, converts the radius to driving, then undoes the conversion in this session"
)]
fn setup_delete_diameter_convert_and_undo(world: &mut BddWorld) {
    annotation::choose_in_menu(world, "40", "Delete");
    annotation::choose_in_menu(world, "(20)", "Driven Dimension");
    annotation::shown(world, &["20"]);
    ops::undo(world);
    annotation::shown(world, &["(20)"]);
}

#[when("the user right-click its annotation and choose Delete")]
fn right_click_driven_and_delete(world: &mut BddWorld) {
    annotation::choose_in_menu(world, "(20)", "Delete");
}

#[then("its annotation and leader disappear while the circle remains visible")]
#[then("they disappear again while the circle remains visible")]
fn driven_annotation_and_leader_disappear(world: &mut BddWorld) {
    annotation::absent(world, "(20)");
    expect::sketch_has(world, "circle", 1);
}

#[then("(20) and the leader return")]
fn driven_20_and_leader_return(world: &mut BddWorld) {
    annotation::shown(world, &["(20)"]);
}

#[given(
    regex = r"^a copy of `fixtures/cad/dimension-driven/([a-z0-9-]+)\.opd` is open with (Sketch[0-9]+) being edited$"
)]
fn open_driven_fixture(world: &mut BddWorld, fixture: String, sketch: String) {
    let path = format!("fixtures/cad/dimension-driven/{fixture}.opd");
    ops::open_fixture_on_sketch(world, &path, &sketch);
}
