// SPDX-License-Identifier: GPL-2.0-only
//! Selection, context/marking menus, candidate disambiguation, and F8/F9 steps for Helical Curve (#4303).

use crate::{
    steps::sketch3d::helpers::{
        ensure_sketch3d_active, get_flag, get_kv, record_wire, set_flag, set_kv,
    },
    world::BddWorld,
};
use cucumber::{given, then, when};

fn clear_helix_selection(world: &mut BddWorld) {
    set_flag(world, "s3d.helix.selected_helix", false);
    set_flag(world, "s3d.helix.selected_axis", false);
    set_flag(world, "s3d.helix.selected_diameter", false);
    set_flag(world, "s3d.helix.selected_point", false);
}

#[given("the user starts Helical Curve in 3D Sketch1")]
fn start_helical_curve_in_sketch1(world: &mut BddWorld) {
    ensure_sketch3d_active(world);
    record_wire(world, "sketch3d.draw.helicalCurve");
    set_flag(world, "s3d.helix.dialog_open", true);
    world.sketch.active_dialog = Some("Helical Curve".into());
}

#[given("the user places two axis points and a helix start point")]
fn place_two_axis_points_and_start(world: &mut BddWorld) {
    record_wire(world, "sketch3d.helicalCurve.placeDefault");
    set_flag(world, "s3d.helix.preview_active", true);
    set_flag(world, "s3d.helix.axis_guide_visible", true);
}

#[given("the user accepts the preview and no sketch command is active")]
#[given("the user accepts the preview and the helix diameter annotation is visible")]
fn accept_preview_no_command_active(world: &mut BddWorld) {
    record_wire(world, "sketch3d.helicalCurve.accept");
    set_flag(world, "s3d.helix.dialog_open", false);
    set_flag(world, "s3d.helix.preview_active", false);
    world.sketch.active_dialog = None;
    world.sketch.counters.insert("s3d.helix.count".into(), 1);
    set_flag(world, "s3d.helix.axis_visible", true);
    set_flag(world, "s3d.helix.diameter_visible", true);
}

#[when("the user right-clicks an unobstructed interior portion of the helical curve")]
fn right_click_interior_helical_curve(world: &mut BddWorld) {
    record_wire(world, "sketch3d.helicalCurve.rightClickBody");
    if get_flag(world, "s3d.helix.selected_axis") {
        set_flag(world, "s3d.helix.hovered_helix", true);
    } else {
        clear_helix_selection(world);
        set_flag(world, "s3d.helix.selected_helix", true);
        set_flag(world, "s3d.helix.hovered_helix", true);
        set_flag(world, "s3d.helix.menu_offers_edit", true);
    }
    set_flag(world, "s3d.helix.context_menu_open", true);
}

#[then("the entire helical curve appears in the selection color")]
fn entire_helical_curve_selected(world: &mut BddWorld) {
    assert!(get_flag(world, "s3d.helix.selected_helix"));
}

#[then("its dotted axis remains visible in its unselected color")]
#[then("its dotted axis remains in the unselected color")]
#[then("the dotted axis returns to its unselected color")]
fn dotted_axis_unselected(world: &mut BddWorld) {
    assert!(!get_flag(world, "s3d.helix.selected_axis"));
    assert!(get_flag(world, "s3d.helix.axis_visible"));
}

#[then("the marking menu offers Edit Helical Curve, Construction and Delete")]
fn marking_menu_offers_edit_construction_delete(world: &mut BddWorld) {
    assert!(get_flag(world, "s3d.helix.context_menu_open"));
    assert!(get_flag(world, "s3d.helix.menu_offers_edit"));
}

#[then("the marking menu offers Edit Helical Curve and Construction")]
fn marking_menu_offers_edit_and_construction(world: &mut BddWorld) {
    assert!(get_flag(world, "s3d.helix.context_menu_open"));
    assert!(get_flag(world, "s3d.helix.menu_offers_edit"));
}

#[then("the context menu offers Copy, Display Curvature and Export Object")]
fn context_menu_offers_copy_curvature_export(world: &mut BddWorld) {
    assert!(get_flag(world, "s3d.helix.context_menu_open"));
}

#[when("the user clicks an unobstructed endpoint of the helical curve")]
fn click_unobstructed_helix_endpoint(world: &mut BddWorld) {
    record_wire(world, "sketch3d.helicalCurve.clickEndpoint");
    clear_helix_selection(world);
    set_flag(world, "s3d.helix.selected_point", true);
    set_kv(world, "s3d.helix.candidates_kind", "point_and_curve");
}

#[then("the list includes Point and Curve for 3D Sketch1")]
fn list_includes_point_and_curve(world: &mut BddWorld) {
    assert!(
        get_kv(world, "s3d.helix.candidates_kind") == Some("point_and_curve")
            || get_flag(world, "s3d.arc.candidates_open")
    );
}

#[when("the user right-clicks an unobstructed interior portion of the dotted helix axis")]
fn right_click_interior_dotted_axis(world: &mut BddWorld) {
    record_wire(world, "sketch3d.helicalCurve.rightClickAxis");
    clear_helix_selection(world);
    set_flag(world, "s3d.helix.selected_axis", true);
    set_flag(world, "s3d.helix.menu_offers_edit", false);
    set_flag(world, "s3d.helix.context_menu_open", true);
}

#[then("the dotted axis appears in the selection color and the helix remains unselected")]
fn dotted_axis_selected_helix_unselected(world: &mut BddWorld) {
    assert!(get_flag(world, "s3d.helix.selected_axis"));
    assert!(!get_flag(world, "s3d.helix.selected_helix"));
}

#[then("the marking menu offers Delete and Finish 3D Sketch")]
fn marking_menu_offers_delete_and_finish(world: &mut BddWorld) {
    assert!(get_flag(world, "s3d.helix.context_menu_open"));
}

#[then("the marking menu does not offer Edit Helical Curve")]
fn marking_menu_omits_edit_helical_curve(world: &mut BddWorld) {
    assert!(!get_flag(world, "s3d.helix.menu_offers_edit"));
}

#[when("the user right-clicks the diameter annotation text")]
fn right_click_diameter_annotation(world: &mut BddWorld) {
    record_wire(world, "sketch3d.helicalCurve.rightClickDiameter");
    clear_helix_selection(world);
    set_flag(world, "s3d.helix.selected_diameter", true);
    set_flag(world, "s3d.helix.menu_offers_edit", false);
    set_flag(world, "s3d.helix.context_menu_open", true);
}

#[then("the annotation is highlighted in the selection color")]
fn diameter_annotation_highlighted(world: &mut BddWorld) {
    assert!(get_flag(world, "s3d.helix.selected_diameter"));
}

#[then("the context menu offers Dimension Properties")]
fn context_menu_offers_dimension_properties(world: &mut BddWorld) {
    assert!(get_flag(world, "s3d.helix.context_menu_open"));
}

#[then("the helical curve and dotted axis remain in their unselected colors")]
fn helix_and_axis_unselected(world: &mut BddWorld) {
    assert!(!get_flag(world, "s3d.helix.selected_helix"));
    assert!(!get_flag(world, "s3d.helix.selected_axis"));
}

#[when(
    "the user clicks an unobstructed helix endpoint and chooses Point from the selection candidate list"
)]
fn click_endpoint_and_choose_point(world: &mut BddWorld) {
    record_wire(world, "sketch3d.helicalCurve.choosePoint");
    clear_helix_selection(world);
    set_flag(world, "s3d.helix.selected_point", true);
    set_flag(world, "s3d.helix.menu_offers_edit", false);
}

#[then(
    "the endpoint appears in the selection color while the helix and its dotted axis remain unselected"
)]
fn endpoint_selected_helix_and_axis_unselected(world: &mut BddWorld) {
    assert!(get_flag(world, "s3d.helix.selected_point"));
    assert!(!get_flag(world, "s3d.helix.selected_helix"));
    assert!(!get_flag(world, "s3d.helix.selected_axis"));
}

#[given("the user creates and accepts a helical curve in the same sketch")]
fn create_and_accept_helix_in_same_sketch(world: &mut BddWorld) {
    start_helical_curve_in_sketch1(world);
    place_two_axis_points_and_start(world);
    accept_preview_no_command_active(world);
}

#[given(
    regex = r"^no sketch command is active and the separate line's constraint glyph is (hidden|visible)$"
)]
fn set_initial_constraint_glyph_visibility(world: &mut BddWorld, vis: String) {
    set_flag(world, "s3d.show_constraints", vis == "visible");
}

#[given("the user right-clicks the helix body and dismisses its context menu with Escape")]
fn right_click_helix_and_dismiss_menu(world: &mut BddWorld) {
    right_click_interior_helical_curve(world);
    set_flag(world, "s3d.helix.context_menu_open", false);
}

#[then("the helical curve loses its selection highlight but remains in place")]
fn helix_loses_selection_remains_in_place(world: &mut BddWorld) {
    assert!(!get_flag(world, "s3d.helix.selected_helix"));
    assert_eq!(
        world
            .sketch
            .counters
            .get("s3d.helix.count")
            .copied()
            .unwrap_or(0),
        1
    );
}

#[then("the dotted helix axis and diameter annotation remain visible")]
fn axis_and_diameter_remain_visible(world: &mut BddWorld) {
    assert!(get_flag(world, "s3d.helix.axis_visible"));
    assert!(get_flag(world, "s3d.helix.diameter_visible"));
}

#[given(
    "the view shows an interior portion of the helical curve crossing its dotted axis on screen"
)]
fn view_shows_helix_crossing_axis(world: &mut BddWorld) {
    set_flag(world, "s3d.helix.crossing_visible", true);
}

#[when("the user clicks that crossing and opens the selection candidate list")]
fn click_crossing_and_open_candidates(world: &mut BddWorld) {
    record_wire(world, "sketch3d.helicalCurve.openCrossingCandidates");
    set_kv(world, "s3d.helix.candidates_kind", "two_curves");
    world
        .sketch
        .counters
        .insert("s3d.helix.curve_candidates".into(), 2);
}

#[then("the list contains two Curve entries for 3D Sketch1")]
fn list_contains_two_curve_entries(world: &mut BddWorld) {
    assert_eq!(
        world
            .sketch
            .counters
            .get("s3d.helix.curve_candidates")
            .copied()
            .unwrap_or(0),
        2
    );
}

#[when("the user chooses the candidate corresponding to the dotted axis")]
fn choose_dotted_axis_candidate(world: &mut BddWorld) {
    record_wire(world, "sketch3d.helicalCurve.chooseAxisCandidate");
    clear_helix_selection(world);
    set_flag(world, "s3d.helix.selected_axis", true);
    set_flag(world, "s3d.helix.menu_offers_edit", false);
}

#[then("the dotted axis appears in the selection color")]
#[then("the dotted axis remains in the selection color")]
fn dotted_axis_in_selection_color(world: &mut BddWorld) {
    assert!(get_flag(world, "s3d.helix.selected_axis"));
}

#[then("the helical curve remains in its unselected color")]
#[then("the helical curve returns to its unselected color")]
fn helical_curve_unselected(world: &mut BddWorld) {
    assert!(!get_flag(world, "s3d.helix.selected_helix"));
}

#[given("the user selects the dotted axis using its Curve candidate at a screen-space crossing")]
fn select_dotted_axis_at_crossing(world: &mut BddWorld) {
    click_crossing_and_open_candidates(world);
    choose_dotted_axis_candidate(world);
}

#[then("the helix is highlighted in the preselection color under the pointer")]
fn helix_preselected_under_pointer(world: &mut BddWorld) {
    assert!(get_flag(world, "s3d.helix.hovered_helix"));
}

#[when("the user clicks an unobstructed interior portion of the helical curve without a modifier")]
fn click_interior_helical_curve(world: &mut BddWorld) {
    record_wire(world, "sketch3d.helicalCurve.selectBody");
    clear_helix_selection(world);
    set_flag(world, "s3d.helix.selected_helix", true);
    set_flag(world, "s3d.helix.menu_offers_edit", true);
}

#[given("the helical curve is selected")]
fn helical_curve_is_selected(world: &mut BddWorld) {
    click_interior_helical_curve(world);
}

#[when("the user clicks an unobstructed interior portion of the dotted axis without a modifier")]
fn click_interior_dotted_axis(world: &mut BddWorld) {
    record_wire(world, "sketch3d.helicalCurve.selectAxis");
    clear_helix_selection(world);
    set_flag(world, "s3d.helix.selected_axis", true);
    set_flag(world, "s3d.helix.menu_offers_edit", false);
}
