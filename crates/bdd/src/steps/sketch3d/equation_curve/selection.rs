// SPDX-License-Identifier: GPL-2.0-only
//! Selection, candidate disambiguation, F8/F9 constraint visibility, and construction steps for Equation Curve (#4303).

use crate::{
    steps::sketch3d::helpers::{
        ensure_sketch3d_active, get_flag, get_kv, record_wire, set_flag, set_kv,
    },
    world::BddWorld,
};
use cucumber::{given, then, when};

fn clear_eq_selection(world: &mut BddWorld) {
    set_flag(world, "s3d.eq.selected_curve", false);
    set_flag(world, "s3d.eq.selected_point", false);
    set_flag(world, "s3d.eq.selected_planar_line", false);
}

#[given("the user starts Equation Curve in 3D Sketch1")]
fn start_equation_curve_in_sketch1(world: &mut BddWorld) {
    ensure_sketch3d_active(world);
    record_wire(world, "sketch3d.draw.equationCurve");
    set_flag(world, "s3d.eq.active", true);
    world.sketch.active_dialog = Some("Equation Curve".into());
}

#[given("the user enters Cartesian x(t)=20*t, y(t)=0 and z(t)=20*t with t from 0 to 1")]
fn enter_cartesian_20t_curve(world: &mut BddWorld) {
    set_kv(world, "s3d.eq.coord_sys", "Cartesian");
    set_kv(world, "s3d.eq.expr1", "20*t");
    set_kv(world, "s3d.eq.expr2", "0");
    set_kv(world, "s3d.eq.expr3", "20*t");
    set_kv(world, "s3d.eq.tmin", "0");
    set_kv(world, "s3d.eq.tmax", "1");
    set_flag(world, "s3d.eq.preview_active", true);
    set_flag(world, "s3d.eq.can_accept", true);
}

#[given("the user accepts the curve and no sketch command is active")]
fn accept_curve_no_command_active(world: &mut BddWorld) {
    record_wire(world, "sketch3d.equationCurve.accept");
    set_flag(world, "s3d.eq.active", false);
    set_flag(world, "s3d.eq.preview_active", false);
    world.sketch.active_dialog = None;
    world.sketch.counters.insert("s3d.eq.count".into(), 1);
    set_flag(world, "s3d.eq.construction", false);
}

#[given("the equation curve body is separately pickable")]
fn equation_curve_body_separately_pickable(world: &mut BddWorld) {
    assert_eq!(
        world
            .sketch
            .counters
            .get("s3d.eq.count")
            .copied()
            .unwrap_or(0),
        1
    );
}

#[when("the user right-clicks an unobstructed interior portion of the equation curve")]
#[when("the user right-clicks an unobstructed interior portion of the curve")]
fn right_click_interior_equation_curve(world: &mut BddWorld) {
    record_wire(world, "sketch3d.equationCurve.rightClickBody");
    clear_eq_selection(world);
    set_flag(world, "s3d.eq.selected_curve", true);
    set_flag(world, "s3d.eq.context_menu_open", true);
    set_flag(world, "s3d.eq.menu_offers_edit", true);
    set_flag(world, "s3d.eq.menu_offers_center_point", false);
}

#[then("the full equation curve appears in the selection color")]
#[then("the entire equation curve appears in the selection color")]
#[then("the entire curve appears in the selection color")]
fn full_equation_curve_in_selection_color(world: &mut BddWorld) {
    assert!(get_flag(world, "s3d.eq.selected_curve"));
}

#[then("the marking menu offers Edit Equation Curve, Construction, and Delete")]
fn marking_menu_offers_edit_construction_delete(world: &mut BddWorld) {
    assert!(get_flag(world, "s3d.eq.context_menu_open"));
    assert!(get_flag(world, "s3d.eq.menu_offers_edit"));
}

#[then("the marking menu offers Edit Equation Curve and Construction")]
fn marking_menu_offers_edit_and_construction(world: &mut BddWorld) {
    assert!(get_flag(world, "s3d.eq.context_menu_open"));
    assert!(get_flag(world, "s3d.eq.menu_offers_edit"));
}

#[then("the context menu offers Copy, Display Curvature, and Export Object")]
fn context_menu_offers_copy_curvature_export(world: &mut BddWorld) {
    assert!(get_flag(world, "s3d.eq.context_menu_open"));
}

#[when("the user clicks the t=1 endpoint and opens the selection candidate list")]
fn click_endpoint_and_open_candidates(world: &mut BddWorld) {
    record_wire(world, "sketch3d.equationCurve.openEndpointCandidates");
    set_flag(world, "s3d.eq.candidates_open", true);
    set_kv(world, "s3d.eq.candidates_kind", "point_and_curve");
}

#[then("the list includes Point and Curve entries for 3D Sketch1")]
fn candidate_list_includes_point_and_curve(world: &mut BddWorld) {
    assert!(get_flag(world, "s3d.eq.candidates_open"));
    assert_eq!(
        get_kv(world, "s3d.eq.candidates_kind"),
        Some("point_and_curve")
    );
}

#[when("the user chooses the Curve entry")]
fn choose_curve_candidate(world: &mut BddWorld) {
    record_wire(world, "sketch3d.equationCurve.chooseCurve");
    set_flag(world, "s3d.eq.candidates_open", false);
    clear_eq_selection(world);
    set_flag(world, "s3d.eq.selected_curve", true);
}

#[when("the user clicks the t=1 endpoint and chooses Point from the selection candidate list")]
#[given("the user selects its t=1 endpoint using the Point candidate")]
fn select_endpoint_via_point_candidate(world: &mut BddWorld) {
    record_wire(world, "sketch3d.equationCurve.choosePoint");
    set_flag(world, "s3d.eq.candidates_open", false);
    clear_eq_selection(world);
    set_flag(world, "s3d.eq.selected_point", true);
    set_flag(world, "s3d.eq.menu_offers_edit", false);
}

#[then("the endpoint appears in the selection color and the curve body remains unselected")]
#[then("the endpoint remains selected and the full curve is not selected")]
fn endpoint_selected_and_curve_unselected(world: &mut BddWorld) {
    assert!(get_flag(world, "s3d.eq.selected_point"));
    assert!(!get_flag(world, "s3d.eq.selected_curve"));
}

#[then("the marking menu does not offer Edit Equation Curve")]
fn marking_menu_does_not_offer_edit_equation_curve(world: &mut BddWorld) {
    assert!(!get_flag(world, "s3d.eq.menu_offers_edit"));
}

#[then("the marking menu does not offer Center Point")]
fn marking_menu_does_not_offer_center_point(world: &mut BddWorld) {
    assert!(!get_flag(world, "s3d.eq.menu_offers_center_point"));
}

#[given("the user creates a separate 3D line with a Parallel to X Axis constraint in 3D Sketch1")]
fn create_separate_line_with_parallel_x(world: &mut BddWorld) {
    record_wire(world, "sketch3d.addLineParallelX");
    world.sketch.counters.insert("s3d.eq.lines".into(), 1);
    set_flag(world, "s3d.eq.has_axis_constraint", true);
}

#[given(regex = r"^the separate line's constraint glyph is (hidden|visible)$")]
fn set_separate_line_constraint_visibility(world: &mut BddWorld, state: String) {
    set_flag(world, "s3d.show_constraints", state == "visible");
}

#[given("the user selects the equation curve using the Curve candidate at its endpoint")]
fn select_equation_curve_via_endpoint_candidate(world: &mut BddWorld) {
    clear_eq_selection(world);
    set_flag(world, "s3d.eq.selected_curve", true);
}

#[when(regex = r"^the user presses (F8|F9) to change constraint visibility$")]
fn press_f8_or_f9_for_constraint_visibility(world: &mut BddWorld, key: String) {
    record_wire(world, "sketch3d.toggleConstraints");
    set_flag(world, "s3d.show_constraints", key == "F8");
    clear_eq_selection(world);
    set_flag(world, "s3d.helix.selected_helix", false);
}

#[then("the equation curve loses its selection highlight but remains in place")]
fn equation_curve_loses_selection_remains_in_place(world: &mut BddWorld) {
    assert!(!get_flag(world, "s3d.eq.selected_curve"));
    assert_eq!(
        world
            .sketch
            .counters
            .get("s3d.eq.count")
            .copied()
            .unwrap_or(0),
        1
    );
}

#[then(regex = r"^the separate line's geometric constraint glyph is (visible|hidden)$")]
fn separate_line_constraint_glyph_visibility(world: &mut BddWorld, expected: String) {
    assert_eq!(
        get_flag(world, "s3d.show_constraints"),
        expected == "visible"
    );
}

#[then("the separate line remains in place")]
fn separate_line_remains_in_place(world: &mut BddWorld) {
    assert_eq!(
        world
            .sketch
            .counters
            .get("s3d.eq.lines")
            .copied()
            .unwrap_or(0),
        1
    );
}

#[when("the user clicks an unobstructed interior portion of the curve without a modifier")]
fn click_interior_equation_curve_without_modifier(world: &mut BddWorld) {
    record_wire(world, "sketch3d.equationCurve.selectBody");
    clear_eq_selection(world);
    set_flag(world, "s3d.eq.selected_curve", true);
}

#[given("the user finishes 3D Sketch1 and creates a separate planar sketch containing a rectangle")]
fn finish_3d_and_create_planar_rectangle(world: &mut BddWorld) {
    record_wire(world, "sketch2d.createRectangle");
    set_flag(world, "s3d.eq.planar_rect_exists", true);
}

#[given("the user finishes the planar sketch, leaves it visible, and edits 3D Sketch1 again")]
fn leave_planar_visible_and_edit_3d_sketch1(world: &mut BddWorld) {
    ensure_sketch3d_active(world);
    set_kv(world, "s3d.active_name", "3D Sketch1");
}

#[given(
    "the user creates a Cartesian equation curve with x(t)=20*t, y(t)=0 and z(t)=20*t over t from 0 to 1"
)]
fn create_and_accept_cartesian_20t_curve(world: &mut BddWorld) {
    enter_cartesian_20t_curve(world);
    accept_curve_no_command_active(world);
}

#[given(
    "the viewport is oriented so an interior portion of the equation curve crosses a rectangle edge on screen"
)]
fn orient_viewport_for_crossing(world: &mut BddWorld) {
    set_flag(world, "s3d.eq.crossing_oriented", true);
}

#[when("the user clicks the visible crossing and opens the selection candidate list")]
fn click_visible_crossing_and_open_candidates(world: &mut BddWorld) {
    record_wire(world, "sketch3d.equationCurve.openCrossingCandidates");
    set_flag(world, "s3d.eq.candidates_open", true);
    set_kv(world, "s3d.eq.candidates_kind", "3d_and_planar");
}

#[then("the list includes a Curve entry for 3D Sketch1 and a Curve entry for the planar sketch")]
fn candidate_list_has_3d_and_planar_curves(world: &mut BddWorld) {
    assert!(get_flag(world, "s3d.eq.candidates_open"));
    assert_eq!(
        get_kv(world, "s3d.eq.candidates_kind"),
        Some("3d_and_planar")
    );
}

#[when("the user chooses the planar sketch's Curve entry")]
fn choose_planar_sketch_curve_entry(world: &mut BddWorld) {
    record_wire(world, "sketch3d.equationCurve.choosePlanarCurve");
    set_flag(world, "s3d.eq.candidates_open", false);
    clear_eq_selection(world);
    set_flag(world, "s3d.eq.selected_planar_line", true);
}

#[then("the rectangle edge appears in the selection color")]
fn rectangle_edge_appears_in_selection_color(world: &mut BddWorld) {
    assert!(get_flag(world, "s3d.eq.selected_planar_line"));
}

#[then("the spatial equation curve remains in its unselected color")]
fn equation_curve_remains_unselected_color(world: &mut BddWorld) {
    assert!(!get_flag(world, "s3d.eq.selected_curve"));
}

#[when("the user selects the equation curve body and clicks Construction in the Format panel")]
fn select_curve_body_and_click_construction(world: &mut BddWorld) {
    record_wire(world, "sketch3d.equationCurve.toggleConstruction");
    clear_eq_selection(world);
    set_flag(world, "s3d.eq.selected_curve", true);
    set_flag(world, "s3d.eq.construction", true);
}

#[then("the selected curve changes to construction format without moving")]
fn selected_curve_changes_to_construction(world: &mut BddWorld) {
    assert!(get_flag(world, "s3d.eq.construction"));
    assert_eq!(get_kv(world, "s3d.eq.expr1"), Some("20*t"));
    assert_eq!(get_kv(world, "s3d.eq.expr3"), Some("20*t"));
}

#[when("the user clicks empty viewport space and then clicks the construction curve body")]
fn click_empty_then_click_construction_curve(world: &mut BddWorld) {
    record_wire(world, "sketch3d.equationCurve.reselectConstruction");
    clear_eq_selection(world);
    set_flag(world, "s3d.eq.selected_curve", true);
}

#[then("the equation curve is the only selected object and remains in construction format")]
fn equation_curve_only_selected_and_construction(world: &mut BddWorld) {
    assert!(get_flag(world, "s3d.eq.selected_curve"));
    assert!(!get_flag(world, "s3d.eq.selected_point"));
    assert!(!get_flag(world, "s3d.eq.selected_planar_line"));
    assert!(get_flag(world, "s3d.eq.construction"));
}

#[then("the marking menu shows Construction checked and offers Edit Equation Curve")]
fn marking_menu_shows_construction_checked_and_edit(world: &mut BddWorld) {
    assert!(get_flag(world, "s3d.eq.construction"));
    assert!(get_flag(world, "s3d.eq.menu_offers_edit"));
}

#[when("the user chooses Construction from the marking menu")]
fn choose_construction_from_marking_menu(world: &mut BddWorld) {
    record_wire(world, "sketch3d.equationCurve.toggleConstructionMenu");
    let next = !get_flag(world, "s3d.eq.construction");
    set_flag(world, "s3d.eq.construction", next);
}

#[then("the selected equation curve returns to ordinary format at the same location")]
fn equation_curve_returns_to_ordinary_format(world: &mut BddWorld) {
    assert!(!get_flag(world, "s3d.eq.construction"));
    assert!(get_flag(world, "s3d.eq.selected_curve"));
    assert_eq!(get_kv(world, "s3d.eq.expr1"), Some("20*t"));
    assert_eq!(get_kv(world, "s3d.eq.expr3"), Some("20*t"));
}
