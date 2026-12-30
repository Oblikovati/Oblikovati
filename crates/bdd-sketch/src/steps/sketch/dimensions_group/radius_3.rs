// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch Cucumber steps for `sketch/dimension-radius` part 3 (#4306).

use super::super::{measure_tool, pick::Target};
use super::{annotation, ops, ops::fetch_active_dimensions, round_tool};
use crate::steps::expect;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[then("its selected expression is -4 mm")]
fn selected_expression_neg_4mm(world: &mut BddWorld) {
    round_tool::editor_holds(world, "d44", "- 4 mm");
}

#[when("the user replace it with 4 and press Enter")]
fn replace_with_4_and_enter(world: &mut BddWorld) {
    annotation::type_value(world, "4");
}

#[then("the MCAD Software returns to Ready after accepting the positive expression")]
fn ready_after_positive_expression(world: &mut BddWorld) {
    expect::status(world, &["Ready"]);
    round_tool::shows_size(world, "4", ("arc", 4.0));
}

#[given("the recorded fresh three-point arc exists in the editable YZ sketch viewed from RIGHT")]
fn recorded_fresh_arc_exists(world: &mut BddWorld) {
    expect::sketch_has(world, "arc", 1);
    expect::standard_view(world, "right");
}

#[when("General Dimension selects the curve and opens Dimension Type")]
fn dimension_selects_arc_and_opens_type(world: &mut BddWorld) {
    round_tool::select(world, Target::ArcNearStart);
    round_tool::open_types(world);
}

#[then("Radius is checked and Diameter and Arc Length are offered")]
fn radius_checked_diameter_arc_length_offered(world: &mut BddWorld) {
    round_tool::types_offered(world, "Radius", &["Diameter", "Arc Length"]);
}

#[when("Radius is explicitly clicked")]
fn click_radius_in_menu(world: &mut BddWorld) {
    annotation::choose_row(world, "Radius");
}

#[then("a radial leader preview is visible")]
fn radial_leader_preview_visible(world: &mut BddWorld) {
    round_tool::preview_shown(world, "18.98");
}

#[given(
    "the user starts General Dimension, selects the arc and places its Radius preview to open d73"
)]
fn place_arc_radius_open_d73(world: &mut BddWorld) {
    round_tool::select(world, Target::ArcNearStart);
    annotation::place_text(world);
}

#[then("The expression cannot be evaluated warning opens with OK")]
fn eval_warning_capital_t(world: &mut BddWorld) {
    expect::text_shown(world, &["The expression cannot be evaluated", "OK"]);
}

#[then("the editor returns with slash selected")]
fn editor_returns_with_slash_selected(world: &mut BddWorld) {
    expect::text_absent(world, &["The expression cannot be evaluated"]);
    expect::field_value(world, "Value", "/");
}

#[when("separate keys 2 then 0 then Return are performed")]
fn keys_2_0_return(world: &mut BddWorld) {
    annotation::note_shape(world);
    annotation::type_value(world, "20");
}

#[then("the editor closes and annotation 20 remains")]
fn editor_closes_annotation_20(world: &mut BddWorld) {
    round_tool::editor_closed(world);
    annotation::shown(world, &["20"]);
}

#[then("the arc visibly enlarges")]
fn arc_visibly_enlarges(world: &mut BddWorld) {
    annotation::shape_changed(world);
}

#[given("the accepted 20 mm state is exited")]
fn accepted_20mm_exited(world: &mut BddWorld) {
    annotation::shown(world, &["20"]);
    round_tool::leave(world);
}

#[then("Selection 1 is Curve with Radius 20.000 mm and Diameter 40.000 mm")]
fn measure_20_40(world: &mut BddWorld) {
    measure_tool::reports(
        world,
        &[
            "Selection 1: Curve",
            "Radius 20.000 mm",
            "Diameter 40.000 mm",
        ],
    );
}

#[then("Length is 57.148 mm and Angle is 163.72 deg")]
fn measure_57_148_163_72(world: &mut BddWorld) {
    measure_tool::reports(world, &["Length 57.148 mm", "Angle 163.72 deg"]);
}

#[then("displayed Center Position is 0.000 then 67.878 then -72.990 mm")]
fn measure_center_67_878(world: &mut BddWorld) {
    measure_tool::reports(world, &["Center Point (0.000, 67.878, -72.990) mm"]);
}

#[then("Measure closes and Ready is displayed")]
fn measure_closes_ready(world: &mut BddWorld) {
    expect::text_absent(world, &["Clear Selections"]);
    expect::status(world, &["Ready"]);
}

#[given("the current arc already has annotation 20")]
fn current_arc_has_20(world: &mut BddWorld) {
    round_tool::shows_size(world, "20", ("arc", 20.0));
}

#[when("D selects the arc and another annotation is placed")]
fn d_selects_arc_places_duplicate(world: &mut BddWorld) {
    round_tool::select(world, Target::ArcNearStart);
    annotation::place_text(world);
}

#[then("Create Radial Dimension reports Sketch dimension already exists with Cancel")]
fn duplicate_radial_warning(world: &mut BddWorld) {
    round_tool::exists_already(world, "Create Radial Dimension");
}

#[when("Cancel then Escape are performed")]
fn cancel_then_escape(world: &mut BddWorld) {
    ops::click_ui(world, "Cancel");
    expect::no_dialog_except(world, &["General Dimension"]);
    round_tool::leave(world);
}

#[then("Ready is displayed and the original annotation remains")]
fn ready_original_annotation_remains(world: &mut BddWorld) {
    expect::status(world, &["Ready"]);
    let text = annotation::first_text(world);
    annotation::shown(world, &[&text]);
    assert_eq!(fetch_active_dimensions(world).len(), 1, "dimensions");
}

#[given("the user opens the d73 radius annotation context menu")]
fn open_d73_context_menu(world: &mut BddWorld) {
    annotation::right_click(world, "20");
}

#[given("the radius annotation menu is opened")]
fn radius_annotation_menu_opened(world: &mut BddWorld) {
    expect::menu_open(world, true);
}

#[when("Delete is clicked")]
fn click_delete_in_menu(world: &mut BddWorld) {
    annotation::choose_row(world, "Delete");
}

#[then("the annotation and leader disappear while the arc remains visible")]
#[then("they disappear while the arc remains")]
fn annotation_and_leader_disappear(world: &mut BddWorld) {
    round_tool::text_gone(world, "20", "arc");
}

#[then("annotation 20 and the leader return")]
fn annotation_20_and_leader_return(world: &mut BddWorld) {
    annotation::shown(world, &["20"]);
}
