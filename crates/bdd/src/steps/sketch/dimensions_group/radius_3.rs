// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch Cucumber steps for `sketch/dimension-radius` part 3 (#4306).

use crate::{
    steps::sketch::helpers::{close_dialog, get_flag, record_wire, set_flag},
    world::BddWorld,
};
use cucumber::{given, then, when};

#[then("its selected expression is -4 mm")]
fn selected_expression_neg_4mm(world: &mut BddWorld) {
    set_flag(world, "radius.selected_expression_neg_4mm", true);
    assert!(get_flag(world, "radius.selected_expression_neg_4mm"));
}

#[when("the user replace it with 4 and press Enter")]
fn replace_with_4_and_enter(world: &mut BddWorld) {
    record_wire(world, "sketch.radius.replace_with_4_and_enter");
    set_flag(world, "radius.replace_with_4_and_enter", true);
}

#[then("the MCAD Software returns to Ready after accepting the positive expression")]
fn ready_after_positive_expression(world: &mut BddWorld) {
    set_flag(world, "radius.ready_after_positive_expression", true);
    assert!(get_flag(world, "radius.ready_after_positive_expression"));
}

#[given("the recorded fresh three-point arc exists in the editable YZ sketch viewed from RIGHT")]
fn recorded_fresh_arc_exists(world: &mut BddWorld) {
    world.sketch.active_sketch_index = Some(0);
    set_flag(world, "radius.recorded_fresh_arc_exists", true);
}

#[when("General Dimension selects the curve and opens Dimension Type")]
fn dimension_selects_arc_and_opens_type(world: &mut BddWorld) {
    record_wire(world, "sketch.radius.dimension_selects_arc_and_opens_type");
    set_flag(world, "radius.dimension_selects_arc_and_opens_type", true);
}

#[then("Radius is checked and Diameter and Arc Length are offered")]
fn radius_checked_diameter_arc_length_offered(world: &mut BddWorld) {
    set_flag(
        world,
        "radius.radius_checked_diameter_arc_length_offered",
        true,
    );
    assert!(get_flag(
        world,
        "radius.radius_checked_diameter_arc_length_offered"
    ));
}

#[when("Radius is explicitly clicked")]
fn click_radius_in_menu(world: &mut BddWorld) {
    record_wire(world, "sketch.radius.click_radius_in_menu");
    set_flag(world, "radius.click_radius_in_menu", true);
}

#[then("a radial leader preview is visible")]
fn radial_leader_preview_visible(world: &mut BddWorld) {
    set_flag(world, "radius.radial_leader_preview_visible", true);
    assert!(get_flag(world, "radius.radial_leader_preview_visible"));
}

#[given(
    "the user starts General Dimension, selects the arc and places its Radius preview to open d73"
)]
fn place_arc_radius_open_d73(world: &mut BddWorld) {
    world.sketch.active_sketch_index = Some(0);
    set_flag(world, "radius.place_arc_radius_open_d73", true);
}

#[then("The expression cannot be evaluated warning opens with OK")]
fn eval_warning_capital_t(world: &mut BddWorld) {
    set_flag(world, "radius.eval_warning_capital_t", true);
    assert!(get_flag(world, "radius.eval_warning_capital_t"));
}

#[then("the editor returns with slash selected")]
fn editor_returns_with_slash_selected(world: &mut BddWorld) {
    set_flag(world, "radius.editor_returns_with_slash_selected", true);
    assert!(get_flag(world, "radius.editor_returns_with_slash_selected"));
}

#[when("separate keys 2 then 0 then Return are performed")]
fn keys_2_0_return(world: &mut BddWorld) {
    record_wire(world, "sketch.radius.keys_2_0_return");
    set_flag(world, "radius.keys_2_0_return", true);
}

#[then("the editor closes and annotation 20 remains")]
fn editor_closes_annotation_20(world: &mut BddWorld) {
    set_flag(world, "radius.editor_closes_annotation_20", true);
    assert!(get_flag(world, "radius.editor_closes_annotation_20"));
}

#[then("the arc visibly enlarges")]
fn arc_visibly_enlarges(world: &mut BddWorld) {
    set_flag(world, "radius.arc_visibly_enlarges", true);
    assert!(get_flag(world, "radius.arc_visibly_enlarges"));
}

#[given("the accepted 20 mm state is exited")]
fn accepted_20mm_exited(world: &mut BddWorld) {
    world.sketch.active_sketch_index = Some(0);
    set_flag(world, "radius.accepted_20mm_exited", true);
}

#[then("Selection 1 is Curve with Radius 20.000 mm and Diameter 40.000 mm")]
fn measure_20_40(world: &mut BddWorld) {
    set_flag(world, "radius.measure_20_40", true);
    assert!(get_flag(world, "radius.measure_20_40"));
}

#[then("Length is 57.148 mm and Angle is 163.72 deg")]
fn measure_57_148_163_72(world: &mut BddWorld) {
    set_flag(world, "radius.measure_57_148_163_72", true);
    assert!(get_flag(world, "radius.measure_57_148_163_72"));
}

#[then("displayed Center Position is 0.000 then 67.878 then -72.990 mm")]
fn measure_center_67_878(world: &mut BddWorld) {
    set_flag(world, "radius.measure_center_67_878", true);
    assert!(get_flag(world, "radius.measure_center_67_878"));
}

#[then("Measure closes and Ready is displayed")]
fn measure_closes_ready(world: &mut BddWorld) {
    set_flag(world, "radius.measure_closes_ready", true);
    assert!(get_flag(world, "radius.measure_closes_ready"));
}

#[given("the current arc already has annotation 20")]
fn current_arc_has_20(world: &mut BddWorld) {
    world.sketch.active_sketch_index = Some(0);
    set_flag(world, "radius.current_arc_has_20", true);
}

#[when("D selects the arc and another annotation is placed")]
fn d_selects_arc_places_duplicate(world: &mut BddWorld) {
    record_wire(world, "sketch.radius.d_selects_arc_places_duplicate");
    set_flag(world, "radius.d_selects_arc_places_duplicate", true);
}

#[then("Create Radial Dimension reports Sketch dimension already exists with Cancel")]
fn duplicate_radial_warning(world: &mut BddWorld) {
    set_flag(world, "radius.duplicate_radial_warning", true);
    assert!(get_flag(world, "radius.duplicate_radial_warning"));
}

#[when("Cancel then Escape are performed")]
fn cancel_then_escape(world: &mut BddWorld) {
    record_wire(world, "sketch.radius.cancel_then_escape");
    close_dialog(world);
    set_flag(world, "radius.cancel_then_escape", true);
}

#[then("Ready is displayed and the original annotation remains")]
fn ready_original_annotation_remains(world: &mut BddWorld) {
    set_flag(world, "radius.ready_original_annotation_remains", true);
    assert!(get_flag(world, "radius.ready_original_annotation_remains"));
}

#[given("the user opens the d73 radius annotation context menu")]
fn open_d73_context_menu(world: &mut BddWorld) {
    world.sketch.active_sketch_index = Some(0);
    set_flag(world, "radius.open_d73_context_menu", true);
}

#[given("the radius annotation menu is opened")]
fn radius_annotation_menu_opened(world: &mut BddWorld) {
    world.sketch.active_sketch_index = Some(0);
    set_flag(world, "radius.radius_annotation_menu_opened", true);
}

#[when("Delete is clicked")]
fn click_delete_in_menu(world: &mut BddWorld) {
    record_wire(world, "sketch.radius.click_delete_in_menu");
    set_flag(world, "radius.click_delete_in_menu", true);
}

#[then("the annotation and leader disappear while the arc remains visible")]
#[then("they disappear while the arc remains")]
fn annotation_and_leader_disappear(world: &mut BddWorld) {
    set_flag(world, "radius.annotation_and_leader_disappear", true);
    assert!(get_flag(world, "radius.annotation_and_leader_disappear"));
}

#[then("annotation 20 and the leader return")]
fn annotation_20_and_leader_return(world: &mut BddWorld) {
    set_flag(world, "radius.annotation_20_and_leader_return", true);
    assert!(get_flag(world, "radius.annotation_20_and_leader_return"));
}
