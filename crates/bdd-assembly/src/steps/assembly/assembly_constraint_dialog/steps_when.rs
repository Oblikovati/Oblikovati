// SPDX-License-Identifier: GPL-2.0-only
//! When step bindings for `assembly/assembly-constraint-dialog`.

use super::{
    actions::{
        TargetGeom, accept_dialog, click_widget_live, open_place_on, pick_browser_reference,
        pick_occurrence_origin_ref, pick_viewport_geom, select_solution, select_tab, select_type,
        set_active_selector, set_expanded, set_max_enabled, set_min_enabled, set_multiselect,
        set_use_resting,
    },
    actions_drive::open_last_context_menu,
};
use crate::world::BddWorld;
use cucumber::when;

#[when("the user chooses Constrain on the Assemble ribbon")]
#[when("the user chooses Constrain again in the same application session")]
#[when("the user chooses Constrain again")]
#[when("the user opens Place Constraint on the first Assembly type")]
fn when_open_place_default(world: &mut BddWorld) {
    open_place_on(world, "Assembly", 0, 0);
}

#[when(
    "the user opens Place Constraint on the fourth Assembly type with the first solution selected"
)]
fn when_open_place_insert(world: &mut BddWorld) {
    open_place_on(world, "Assembly", 3, 0);
}

#[when("the user starts Place Constraint and selects the Tangent type and its second solution")]
#[when("the user starts Place Constraint and selects Tangent and its second solution")]
fn when_start_place_tangent_sol2(world: &mut BddWorld) {
    open_place_on(world, "Assembly", 2, 1);
}

#[when("the user starts Place Constraint and selects Symmetry and its first solution")]
fn when_start_place_symmetry_sol1(world: &mut BddWorld) {
    open_place_on(world, "Assembly", 4, 0);
}

#[when("the user starts Place Constraint and selects Transitional")]
fn when_start_place_transitional(world: &mut BddWorld) {
    open_place_on(world, "Transitional", 0, 0);
}

#[when("the user opens Place Constraint, chooses Angle, and selects the second solution")]
fn when_open_place_angle_sol2(world: &mut BddWorld) {
    open_place_on(world, "Assembly", 1, 1);
}

#[when("the user chooses the Motion tab")]
fn when_tab_motion(world: &mut BddWorld) {
    select_tab(world, "Motion");
}

#[when("the user chooses the Transitional tab")]
fn when_tab_transitional(world: &mut BddWorld) {
    select_tab(world, "Transitional");
}

#[when("the user chooses the Constraint Set tab")]
fn when_tab_constraint_set(world: &mut BddWorld) {
    select_tab(world, "ConstraintSet");
}

#[when("the user selects the second type button")]
#[when("the user chooses the second type button")]
#[when("the user selects the second Assembly type")]
fn when_type_second(world: &mut BddWorld) {
    select_type(world, 1);
}

#[when("the user selects the third type button")]
fn when_type_third(world: &mut BddWorld) {
    select_type(world, 2);
}

#[when("the user selects the fourth type button")]
#[when("the user selects the fourth Assembly type")]
fn when_type_fourth(world: &mut BddWorld) {
    select_type(world, 3);
}

#[when("the user selects the fifth type button")]
#[when("the user selects the fifth Assembly type")]
fn when_type_fifth(world: &mut BddWorld) {
    select_type(world, 4);
}

#[when("the user selects the second solution button")]
#[when("the user selects the second solution")]
#[when("selects the second solution")]
#[when("the user switches from the first solution to the second solution")]
fn when_solution_second(world: &mut BddWorld) {
    select_solution(world, 1);
}

#[when("selects the first solution")]
fn when_solution_first(world: &mut BddWorld) {
    select_solution(world, 0);
}

#[when("the user selects the first solution and chooses OK")]
fn when_solution_first_ok(world: &mut BddWorld) {
    select_solution(world, 0);
    accept_dialog(world);
}

#[when("the user selects the third solution again")]
fn when_solution_third(world: &mut BddWorld) {
    select_solution(world, 2);
}

#[when("the user expands the dialog")]
fn when_expand_dialog(world: &mut BddWorld) {
    set_expanded(world, true);
}

#[when("the user collapses the dialog")]
fn when_collapse_dialog(world: &mut BddWorld) {
    set_expanded(world, false);
}

#[when("the user checks Maximum")]
#[when("the user enables Maximum")]
fn when_enable_max(world: &mut BddWorld) {
    set_max_enabled(world, true);
}

#[when("the user enables Minimum")]
fn when_enable_min(world: &mut BddWorld) {
    set_min_enabled(world, true);
}

#[when("the user enables Maximum and Minimum")]
fn when_enable_both_limits(world: &mut BddWorld) {
    set_max_enabled(world, true);
    set_min_enabled(world, true);
}

#[when("the user checks Use Offset As Resting Position")]
#[when("checks Use Offset As Resting Position")]
fn when_check_resting(world: &mut BddWorld) {
    set_use_resting(world, true);
}

#[when("the user opens the menu beside selection control 2")]
#[when("the user opens the menu beside selection control 2 again")]
fn when_open_dialog_dropdown(world: &mut BddWorld) {
    click_widget_live(world, "v");
}

#[when("the user opens the Offset field menu")]
fn when_open_offset_dropdown(world: &mut BddWorld) {
    click_widget_live(world, "Offset Menu");
}

#[when("the user opens the relationship context menu")]
#[when("the user opens the Insert relationship context menu")]
#[when("the user reopens the Insert context menu")]
#[when("the user opens the Tangent context menu")]
#[when("the user reopens the Symmetry context menu")]
#[when("the user opens the constraint browser entry's context menu")]
fn when_open_relationship_menu(world: &mut BddWorld) {
    open_last_context_menu(world);
}

#[when("the user reopens the context menu")]
fn when_reopen_context_menu(world: &mut BddWorld) {
    // Sketch scenarios use the same words for the menu at a free place of the sketch.
    if crate::steps::sketch::reopen_sketch_menu(world) {
        return;
    }
    open_last_context_menu(world);
}

#[when("the user chooses Multiselect")]
#[when("chooses Multiselect from the second selector menu")]
fn when_choose_multiselect(world: &mut BddWorld) {
    set_multiselect(world, true);
}

#[when("the user chooses Single Selection")]
fn when_choose_single_select(world: &mut BddWorld) {
    set_multiselect(world, false);
}

#[when("the user chooses the zero-millimeter entry")]
fn when_choose_zero_mm(world: &mut BddWorld) {
    click_widget_live(world, "0.000 mm");
}

#[when("the user selects the assembly YZ origin plane in the browser")]
fn when_pick_asm_yz(world: &mut BddWorld) {
    pick_browser_reference(world, "YZ Plane");
}

#[when("the user selects the assembly XZ origin plane in the browser")]
fn when_pick_asm_xz(world: &mut BddWorld) {
    pick_browser_reference(world, "XZ Plane");
}

#[when("the user selects the assembly XY origin plane in the browser")]
#[when("the user clicks the assembly XY origin plane in the browser")]
fn when_pick_asm_xy(world: &mut BddWorld) {
    pick_browser_reference(world, "XY Plane");
}

#[when("the user selects the assembly X origin axis in the browser")]
#[when("the user clicks the assembly X origin axis in the browser")]
fn when_pick_asm_x_axis(world: &mut BddWorld) {
    pick_browser_reference(world, "X Axis");
}

#[when("clicks the assembly origin Center Point in the browser")]
fn when_pick_asm_center(world: &mut BddWorld) {
    pick_browser_reference(world, "Center Point");
}

#[when("the user selects the component occurrence YZ origin plane in the browser")]
fn when_pick_occ_yz(world: &mut BddWorld) {
    pick_occurrence_origin_ref(world, "YZ Plane");
}

#[when("the user selects the component occurrence XZ origin plane in the browser")]
fn when_pick_occ_xz(world: &mut BddWorld) {
    pick_occurrence_origin_ref(world, "XZ Plane");
}

#[when("the user selects the component XY origin plane in the browser")]
#[when("the user selects the occurrence XY origin plane in the browser")]
fn when_pick_occ_xy(world: &mut BddWorld) {
    pick_occurrence_origin_ref(world, "XY Plane");
}

#[when(
    "the user selects the assembly XY origin plane and the component XY origin plane in the browser"
)]
fn when_pick_both_xy(world: &mut BddWorld) {
    when_pick_asm_xy(world);
    when_pick_occ_xy(world);
}

#[when("the user selects the occurrence X origin axis in the browser")]
fn when_pick_occ_x_axis(world: &mut BddWorld) {
    pick_occurrence_origin_ref(world, "X Axis");
}

#[when("selects a planar face on the first solid in the viewport")]
#[when("the user selects a first planar face")]
#[when("selects the first solid face")]
#[when("the user clicks the observed planar side face of the solid")]
fn when_pick_first_planar_face(world: &mut BddWorld) {
    pick_viewport_geom(world, 0, TargetGeom::PlanarFace);
}

#[when("the user selects a planar face on another solid")]
#[when("selects a planar face on another solid")]
#[when("the user clicks the observed planar face on another solid")]
#[when("the user selects the second solid face")]
fn when_pick_second_planar_face(world: &mut BddWorld) {
    pick_viewport_geom(world, 1, TargetGeom::PlanarFace);
}

#[when("the user picks the captured planar face on the second occurrence")]
fn when_pick_captured_planar_on_second(world: &mut BddWorld) {
    super::viewport_pick::pick_planar_on_other_occurrence(world, 1);
}

#[when("the user selects another solid face")]
fn when_pick_another_solid_face(world: &mut BddWorld) {
    pick_viewport_geom(world, 1, TargetGeom::AlternatePlanarFace);
}

#[when("selects a planar face on each occurrence")]
fn when_pick_face_on_each_occurrence(world: &mut BddWorld) {
    when_pick_first_planar_face(world);
    when_pick_second_planar_face(world);
}

#[when("selects the curved face as the first reference")]
#[when("selects the curved face around the first occurrence's opening")]
fn when_pick_first_curved_face(world: &mut BddWorld) {
    pick_viewport_geom(world, 0, TargetGeom::CurvedFace);
}

#[when("the user selects the face on the other occurrence")]
fn when_pick_other_occurrence_face(world: &mut BddWorld) {
    super::viewport_pick::pick_planar_on_other_occurrence(world, 1);
}

#[when("the user selects the curved reference around the second occurrence's opening")]
fn when_pick_second_curved_ref(world: &mut BddWorld) {
    pick_viewport_geom(world, 1, TargetGeom::CurvedFace);
}

#[when("selects a circular opening edge on the first occurrence")]
fn when_pick_first_opening_edge(world: &mut BddWorld) {
    pick_viewport_geom(world, 0, TargetGeom::OpeningEdge);
}

#[when("the user selects an opening edge on the second occurrence")]
fn when_pick_second_opening_edge(world: &mut BddWorld) {
    pick_viewport_geom(world, 1, TargetGeom::OpeningEdge);
}

#[when("the user selects the work plane in the browser")]
fn when_pick_wp1(world: &mut BddWorld) {
    pick_browser_reference(world, "Work Plane 1");
}

#[when("the user selects the 55 mm work plane in the browser")]
fn when_pick_wp2(world: &mut BddWorld) {
    pick_browser_reference(world, "Work Plane 2");
}

#[when("activates the third geometry selector and selects the 55 mm work plane in the browser")]
fn when_activate_sel3_and_pick_wp2(world: &mut BddWorld) {
    set_active_selector(world, 2);
    when_pick_wp2(world);
}

#[when(
    "the user selects the movable occurrence's local X-directed edge from (0, 0, 0) to (40, 0, 0) mm"
)]
fn when_pick_x_edge(world: &mut BddWorld) {
    pick_viewport_geom(world, 1, TargetGeom::XEdge);
}

#[when(
    "the user selects the different local Y-directed edge from (0, 0, 0) to (0, 30, 0) mm on the movable occurrence"
)]
#[when(
    "selects the different local Y-directed edge from (0, 0, 0) to (0, 30, 0) mm on the movable occurrence"
)]
fn when_pick_y_edge(world: &mut BddWorld) {
    pick_viewport_geom(world, 1, TargetGeom::YEdge);
}

#[when("the user activates the second geometry selector")]
fn when_activate_sel2(world: &mut BddWorld) {
    set_active_selector(world, 1);
}

#[when(
    "the user activates the second geometry selector and picks the captured planar face on the second occurrence"
)]
fn when_activate_sel2_and_pick_face(world: &mut BddWorld) {
    set_active_selector(world, 1);
    super::viewport_pick::pick_planar_on_other_occurrence(world, 1);
}

#[when("activates the third geometry selector")]
fn when_activate_sel3(world: &mut BddWorld) {
    set_active_selector(world, 2);
}
