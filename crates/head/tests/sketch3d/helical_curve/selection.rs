// SPDX-License-Identifier: GPL-2.0-only
//! Selection, context/marking menus, candidate disambiguation, and F8/F9 steps for Helical Curve.
use super::super::*;
use super::helpers::*;
use cucumber::{given, then, when};
use oblikovati_gui::GuiSpatialSketchAction;

#[given("the user starts Helical Curve in 3D Sketch1")]
fn start_helical_curve_in_sketch1(world: &mut ApplicationWorld) {
    click_ribbon_helical_curve(world);
    assert!(diagnostics::window_geometry(HELIX_WINDOW).is_some());
}

#[given("the user places two axis points and a helix start point")]
fn place_two_axis_points_and_start(world: &mut ApplicationWorld) {
    pick_default_axis_and_start(world);
    assert!(world.state().helical_curve_preview.is_some());
}

#[given("the user accepts the preview and no sketch command is active")]
#[given("the user accepts the preview and the helix diameter annotation is visible")]
fn accept_preview_no_command_active(world: &mut ApplicationWorld) {
    accept_active_helix(world);
    assert!(diagnostics::window_geometry(HELIX_WINDOW).is_none());
    assert_eq!(active_spatial_sketch(world).helices().len(), 1);
    assert!(
        !spatial_state(world).helix.diameter_annotations.is_empty(),
        "expected visible helix diameter annotation"
    );
}

#[when("the user right-clicks an unobstructed interior portion of the helical curve")]
fn right_click_interior_helical_curve(world: &mut ApplicationWorld) {
    let pt = helix_interior_point(world);
    right_click_model_point(world, pt);
}

#[then("the entire helical curve appears in the selection color")]
fn entire_helical_curve_selected(world: &mut ApplicationWorld) {
    assert!(
        spatial_state(world).helix.selected_helix.is_some(),
        "expected helical curve selected"
    );
    let overlay = world.app().owner.datum_overlay_for_test();
    assert!(
        overlay.axes.iter().any(|ax| ax.selected && is_blue(&ax.color)),
        "expected blue selected helical curve segments"
    );
}

#[then("its dotted axis remains visible in its unselected color")]
#[then("its dotted axis remains in the unselected color")]
#[then("the dotted axis returns to its unselected color")]
fn dotted_axis_unselected(world: &mut ApplicationWorld) {
    assert!(
        spatial_state(world).helix.selected_helix_axis.is_none(),
        "expected helix axis unselected"
    );
    let overlay = world.app().owner.datum_overlay_for_test();
    assert!(
        overlay
            .axes
            .iter()
            .any(|ax| !ax.selected && is_axis_gray(&ax.color)),
        "expected unselected dotted axis segments"
    );
}

#[then("the marking menu offers Edit Helical Curve, Construction and Delete")]
fn marking_menu_offers_edit_construction_delete(world: &mut ApplicationWorld) {
    world.expect_text("Edit Helical Curve");
    world.expect_text("Construction");
    world.expect_text("Delete");
}

#[then("the marking menu offers Edit Helical Curve and Construction")]
fn marking_menu_offers_edit_and_construction(world: &mut ApplicationWorld) {
    world.expect_text("Edit Helical Curve");
    world.expect_text("Construction");
}

#[then("the context menu offers Copy, Display Curvature and Export Object")]
fn context_menu_offers_copy_curvature_export(world: &mut ApplicationWorld) {
    world.expect_text("Copy");
    world.expect_text("Display Curvature");
    world.expect_text("Export Object");
}

#[when("the user clicks an unobstructed endpoint of the helical curve")]
fn click_unobstructed_helix_endpoint(world: &mut ApplicationWorld) {
    let ep = helix_start_endpoint(world);
    click_model_point(world, ep);
}

#[then("the list includes Point and Curve for 3D Sketch1")]
fn list_includes_point_and_curve(world: &mut ApplicationWorld) {
    let cands = spatial_state(world).candidates;
    assert!(
        cands.iter().any(|c| c.label == "Point (3D Sketch1)"),
        "expected Point (3D Sketch1) in {cands:?}"
    );
    assert!(
        cands.iter().any(|c| c.label == "Curve (3D Sketch1)"),
        "expected Curve (3D Sketch1) in {cands:?}"
    );
}

#[when("the user right-clicks an unobstructed interior portion of the dotted helix axis")]
fn right_click_interior_dotted_axis(world: &mut ApplicationWorld) {
    let pt = helix_axis_interior_point(world);
    right_click_model_point(world, pt);
}

#[then("the dotted axis appears in the selection color and the helix remains unselected")]
fn dotted_axis_selected_helix_unselected(world: &mut ApplicationWorld) {
    let st = spatial_state(world);
    assert!(st.helix.selected_helix_axis.is_some());
    assert!(st.helix.selected_helix.is_none());
    let overlay = world.app().owner.datum_overlay_for_test();
    assert!(
        overlay.axes.iter().any(|ax| ax.selected && is_blue(&ax.color)),
        "expected blue selected dotted axis segments"
    );
    assert!(
        overlay
            .axes
            .iter()
            .any(|ax| !ax.selected && is_purple(&ax.color)),
        "expected unselected purple helix segments"
    );
}

#[then("the marking menu offers Delete and Finish 3D Sketch")]
fn marking_menu_offers_delete_and_finish(world: &mut ApplicationWorld) {
    world.expect_text("Delete");
    world.expect_text("Finish 3D Sketch");
}

#[then("the marking menu does not offer Edit Helical Curve")]
fn marking_menu_omits_edit_helical_curve(world: &mut ApplicationWorld) {
    world.expect_no_text("Edit Helical Curve");
}

#[when("the user right-clicks the diameter annotation text")]
fn right_click_diameter_annotation(world: &mut ApplicationWorld) {
    let (_, helix) = first_helix(world);
    let pos = helix
        .diameter_annotation_position()
        .expect("expected diameter annotation position");
    right_click_model_point(world, pos);
}

#[then("the annotation is highlighted in the selection color")]
fn diameter_annotation_highlighted(world: &mut ApplicationWorld) {
    let st = spatial_state(world);
    assert!(
        st.helix.selected_helix_diameter.is_some(),
        "expected diameter annotation selected"
    );
    assert!(
        st.helix.diameter_annotations.iter().any(|(_, _, sel)| *sel),
        "expected highlighted diameter annotation"
    );
}

#[then("the context menu offers Dimension Properties")]
fn context_menu_offers_dimension_properties(world: &mut ApplicationWorld) {
    world.expect_text("Dimension Properties");
}

#[then("the helical curve and dotted axis remain in their unselected colors")]
fn helix_and_axis_unselected(world: &mut ApplicationWorld) {
    let st = spatial_state(world);
    assert!(st.helix.selected_helix.is_none());
    assert!(st.helix.selected_helix_axis.is_none());
    let overlay = world.app().owner.datum_overlay_for_test();
    assert!(overlay.axes.iter().any(|ax| !ax.selected && is_purple(&ax.color)));
    assert!(overlay.axes.iter().any(|ax| !ax.selected && is_axis_gray(&ax.color)));
}

#[when("the user clicks an unobstructed helix endpoint and chooses Point from the selection candidate list")]
fn click_endpoint_and_choose_point(world: &mut ApplicationWorld) {
    let ep = helix_start_endpoint(world);
    click_model_point(world, ep);
    dispatch_spatial(world, GuiSpatialSketchAction::OpenCandidatesAt(ep));
    let idx = spatial_state(world)
        .candidates
        .iter()
        .position(|c| c.label == "Point (3D Sketch1)")
        .expect("expected Point (3D Sketch1) candidate");
    dispatch_spatial(world, GuiSpatialSketchAction::SelectCandidate(idx));
}

#[then("the endpoint appears in the selection color while the helix and its dotted axis remain unselected")]
fn endpoint_selected_helix_and_axis_unselected(world: &mut ApplicationWorld) {
    let st = spatial_state(world);
    assert!(st.selected_point.is_some(), "expected endpoint point selected");
    assert!(st.helix.selected_helix.is_none());
    assert!(st.helix.selected_helix_axis.is_none());
}

#[given("the user creates and accepts a helical curve in the same sketch")]
fn create_and_accept_helix_in_same_sketch(world: &mut ApplicationWorld) {
    click_ribbon_helical_curve(world);
    pick_default_axis_and_start(world);
    accept_active_helix(world);
}

#[given(regex = r"^no sketch command is active and the separate line's constraint glyph is (hidden|visible)$")]
fn set_initial_constraint_glyph_visibility(world: &mut ApplicationWorld, vis: String) {
    let show = vis == "visible";
    dispatch_spatial(world, GuiSpatialSketchAction::ToggleShowConstraints(show));
}

#[given("the user right-clicks the helix body and dismisses its context menu with Escape")]
fn right_click_helix_and_dismiss_menu(world: &mut ApplicationWorld) {
    right_click_interior_helical_curve(world);
    assert!(spatial_state(world).helix.selected_helix.is_some());
    world.escape();
    world.pump(Vec::new());
}

#[then("the helical curve loses its selection highlight but remains in place")]
fn helix_loses_selection_remains_in_place(world: &mut ApplicationWorld) {
    assert!(spatial_state(world).helix.selected_helix.is_none());
    assert_eq!(active_spatial_sketch(world).helices().len(), 1);
}

#[then("the dotted helix axis and diameter annotation remain visible")]
fn axis_and_diameter_remain_visible(world: &mut ApplicationWorld) {
    let overlay = world.app().owner.datum_overlay_for_test();
    assert!(overlay.axes.iter().any(|ax| is_axis_gray(&ax.color)));
    assert!(!spatial_state(world).helix.diameter_annotations.is_empty());
}

#[given("the view shows an interior portion of the helical curve crossing its dotted axis on screen")]
fn view_shows_helix_crossing_axis(world: &mut ApplicationWorld) {
    let _ = find_helix_axis_crossing_pixel(world);
}

#[when("the user clicks that crossing and opens the selection candidate list")]
fn click_crossing_and_open_candidates(world: &mut ApplicationWorld) {
    let (px, pt) = find_helix_axis_crossing_pixel(world);
    wayland_click(world, px);
    dispatch_spatial(world, GuiSpatialSketchAction::OpenCandidatesAt(pt));
}

#[then("the list contains two Curve entries for 3D Sketch1")]
fn list_contains_two_curve_entries(world: &mut ApplicationWorld) {
    let cands = spatial_state(world).candidates;
    let curve_count = cands
        .iter()
        .filter(|c| c.label == "Curve (3D Sketch1)")
        .count();
    assert_eq!(
        curve_count, 2,
        "expected two Curve (3D Sketch1) entries, got {cands:?}"
    );
}

#[when("the user chooses the candidate corresponding to the dotted axis")]
fn choose_dotted_axis_candidate(world: &mut ApplicationWorld) {
    let cands = spatial_state(world).candidates;
    let indices: Vec<usize> = cands
        .iter()
        .enumerate()
        .filter(|(_, c)| c.label == "Curve (3D Sketch1)")
        .map(|(i, _)| i)
        .collect();
    assert!(indices.len() >= 2, "expected two Curve candidates: {cands:?}");
    let axis_idx = indices[1];
    dispatch_spatial(world, GuiSpatialSketchAction::SelectCandidate(axis_idx));
    assert!(
        spatial_state(world).helix.selected_helix_axis.is_some(),
        "expected dotted axis selected by candidate {axis_idx}"
    );
}

#[then("the dotted axis appears in the selection color")]
#[then("the dotted axis remains in the selection color")]
fn dotted_axis_in_selection_color(world: &mut ApplicationWorld) {
    assert!(spatial_state(world).helix.selected_helix_axis.is_some());
    let overlay = world.app().owner.datum_overlay_for_test();
    assert!(overlay.axes.iter().any(|ax| ax.selected && is_blue(&ax.color)));
}

#[then("the helical curve remains in its unselected color")]
#[then("the helical curve returns to its unselected color")]
fn helical_curve_unselected(world: &mut ApplicationWorld) {
    assert!(spatial_state(world).helix.selected_helix.is_none());
    let overlay = world.app().owner.datum_overlay_for_test();
    assert!(overlay.axes.iter().any(|ax| !ax.selected && is_purple(&ax.color)));
}

#[given("the user selects the dotted axis using its Curve candidate at a screen-space crossing")]
fn select_dotted_axis_at_crossing(world: &mut ApplicationWorld) {
    click_crossing_and_open_candidates(world);
    choose_dotted_axis_candidate(world);
}

#[then("the helix is highlighted in the preselection color under the pointer")]
fn helix_preselected_under_pointer(world: &mut ApplicationWorld) {
    assert!(
        spatial_state(world).helix.hovered_helix.is_some(),
        "expected helix preselected under pointer"
    );
    let overlay = world.app().owner.datum_overlay_for_test();
    assert!(
        overlay.axes.iter().any(|ax| !ax.selected && is_green(&ax.color)),
        "expected green preselection highlight on helix"
    );
}

#[when("the user clicks an unobstructed interior portion of the helical curve without a modifier")]
fn click_interior_helical_curve(world: &mut ApplicationWorld) {
    let pt = helix_interior_point(world);
    click_model_point(world, pt);
}

#[given("the helical curve is selected")]
fn helical_curve_is_selected(world: &mut ApplicationWorld) {
    click_interior_helical_curve(world);
    assert!(spatial_state(world).helix.selected_helix.is_some());
}

#[when("the user clicks an unobstructed interior portion of the dotted axis without a modifier")]
fn click_interior_dotted_axis(world: &mut ApplicationWorld) {
    let pt = helix_axis_interior_point(world);
    click_model_point(world, pt);
}
