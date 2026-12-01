// SPDX-License-Identifier: GPL-2.0-only
//! Selection, radius annotation, disambiguation, and axis-constraint scenarios for 3D Sketch Bend.
use super::super::*;
use super::helpers::*;
use cucumber::{given, then, when};
use oblikovati_gui::{GuiSpatialCandidateKind, GuiSpatialSketchAction};
use oblikovati_viewport::ViewportPhysicalKey;

#[given("the user creates two connected 3D line segments in Empty3DSketch")]
#[given("the user creates two connected 3D line segments in Empty3DSketch using axis inference")]
fn create_two_connected_segments_in_empty(world: &mut ApplicationWorld) {
    frame_front_view(world, [1.5, 1.5, 0.0], 14.0);
    dispatch_spatial(world, GuiSpatialSketchAction::ToggleInferConstraints(true));
    dispatch_spatial(world, GuiSpatialSketchAction::StartLine);
    click_model_point(world, [0.0, 0.0, 0.0]);
    click_model_point(world, [3.0, 0.0, 0.0]);
    click_model_point(world, [3.0, 3.0, 0.0]);
    press_key(world, ViewportPhysicalKey::Escape);
    assert_eq!(active_spatial_sketch(world).lines().len(), 2);
}

#[given("the user applies a 5 mm Bend at their shared corner")]
fn apply_5mm_bend_at_corner(world: &mut ApplicationWorld) {
    click_bend_button(world);
    click_model_point(world, [3.0, 0.0, 0.0]);
    assert_eq!(active_spatial_sketch(world).arcs().len(), 1);
}

#[given("the user presses Escape to close the Bend palette")]
fn press_escape_close_bend(world: &mut ApplicationWorld) {
    press_key(world, ViewportPhysicalKey::Escape);
    assert!(!spatial_state(world).bend_active);
}

#[given("no sketch command is active")]
fn no_sketch_command_active(world: &mut ApplicationWorld) {
    if world.state().active_spatial_sketch.is_none() {
        return;
    }
    let st = spatial_state(world);
    assert!(!st.active && st.arc_mode.is_none() && !st.bend_active);
}

#[given(expr = "no sketch command is active and geometric constraints are {word}")]
fn no_command_and_constraints_visibility(world: &mut ApplicationWorld, visibility: String) {
    let show = visibility == "shown";
    if world.app().owner.active_sketch_edit().is_some() {
        assert!(world.state().sketch_at_ready);
        let key = if show {
            oblikovati_viewport::ViewportPhysicalKey::F8
        } else {
            oblikovati_viewport::ViewportPhysicalKey::F9
        };
        world.key(key, false);
        world.pump(Vec::new());
        return;
    }
    dispatch_spatial(world, GuiSpatialSketchAction::ToggleShowConstraints(show));
    let st = spatial_state(world);
    assert!(!st.active && st.arc_mode.is_none() && !st.bend_active);
    assert_eq!(st.show_constraints, show);
}

#[when("the user right-clicks an unobstructed interior portion of the rounded bend")]
fn right_click_rounded_bend_body(world: &mut ApplicationWorld) {
    let pt = bend_body_point(world);
    right_click_model_point(world, pt);
}

#[then("the rounded bend appears blue as the selected curve")]
fn rounded_bend_selected_blue(world: &mut ApplicationWorld) {
    let st = spatial_state(world);
    assert!(st.selected_arc.is_some());
    assert!(st.selected_line.is_none());
    let overlay = world.app().owner.datum_overlay_for_test();
    assert!(overlay.axes.iter().any(|a| a.selected && a.color.b > 0.8));
}

#[then("the adjoining straight portions remain in their unselected color")]
fn adjoining_straight_unselected(world: &mut ApplicationWorld) {
    assert!(spatial_state(world).selected_line.is_none());
    let overlay = world.app().owner.datum_overlay_for_test();
    assert!(
        overlay
            .axes
            .iter()
            .any(|a| !a.selected && a.color.r > 0.5 && a.color.b > 0.8)
    );
}

#[then("the radius annotation remains visible in its unselected color")]
fn radius_annotation_visible_unselected(world: &mut ApplicationWorld) {
    let st = spatial_state(world);
    assert!(st.selected_bend_annotation.is_none());
    assert!(!st.bend_annotations.is_empty());
    assert!(st.bend_annotations.iter().all(|(_, _, sel)| !sel));
}

#[then("the marking menu offers Construction and Delete")]
fn marking_menu_construction_and_delete(world: &mut ApplicationWorld) {
    world.expect_text("Construction");
    world.expect_text("Delete");
}

#[then("the context list offers Copy and Display Curvature")]
fn context_list_copy_and_curvature(world: &mut ApplicationWorld) {
    world.expect_text("Copy");
    world.expect_text("Display Curvature");
}

#[when(
    "the user clicks an unobstructed interior portion of an adjoining straight segment without a modifier"
)]
#[given("the user selects an adjoining straight segment")]
fn click_adjoining_straight_segment(world: &mut ApplicationWorld) {
    let mid = adjoining_line_midpoint(world);
    click_model_point(world, mid);
    assert!(spatial_state(world).selected_line.is_some());
}

#[then("the clicked straight segment appears blue")]
#[then("the straight segment appears in the selection color")]
#[then("the straight segment remains blue as the selected curve")]
fn straight_segment_selected_blue(world: &mut ApplicationWorld) {
    assert!(spatial_state(world).selected_line.is_some());
    assert!(spatial_state(world).selected_arc.is_none());
    let overlay = world.app().owner.datum_overlay_for_test();
    assert!(overlay.axes.iter().any(|a| a.selected && a.color.b > 0.8));
}

#[then("the rounded bend returns to its unselected color")]
#[then("the bend returns to its unselected color")]
#[then("the rounded bend remains in its unselected color")]
fn rounded_bend_unselected(world: &mut ApplicationWorld) {
    assert!(spatial_state(world).selected_arc.is_none());
}

#[then("the rounded bend and adjoining segments remain in place")]
#[then("the rounded bend and adjoining lines remain in place")]
fn bend_and_lines_remain(world: &mut ApplicationWorld) {
    let sketch = active_spatial_sketch(world);
    assert_eq!(sketch.arcs().len(), 1);
    assert_eq!(sketch.lines().len(), 2);
}

#[when("the user right-clicks the radius annotation text")]
fn right_click_radius_annotation_text(world: &mut ApplicationWorld) {
    let doc = active_doc(world);
    let anns = world.app().owner.bend_annotation_points_for_test(doc);
    let (_, _, text_pos, _) = anns.first().expect("expected bend radius annotation");
    right_click_model_point(world, *text_pos);
}

#[then("the annotation leader is highlighted in the selection color")]
#[then("the radius leader and value appear in the selection color")]
#[then("the radius leader remains in the selection color")]
fn radius_leader_selected_blue(world: &mut ApplicationWorld) {
    let st = spatial_state(world);
    assert!(st.selected_bend_annotation.is_some());
    assert!(st.bend_annotations.iter().any(|(_, _, sel)| *sel));
    let overlay = world.app().owner.datum_overlay_for_test();
    assert!(overlay.axes.iter().any(|a| a.selected && a.color.b > 0.8));
}

#[then("the rounded bend and adjoining lines remain in their unselected color")]
#[then("the rounded bend and adjoining straight portions remain unselected")]
fn bend_and_lines_unselected(world: &mut ApplicationWorld) {
    let st = spatial_state(world);
    assert!(st.selected_arc.is_none());
    assert!(st.selected_line.is_none());
}

#[given("the view presents the bend and an adjoining straight segment close together")]
fn view_presents_bend_and_line_close(world: &mut ApplicationWorld) {
    let pt = bend_near_junction_point(world);
    let _ = project_model_pixel(world, pt);
}

#[when("the user clicks near their visible junction and opens the candidate list")]
fn click_near_junction_and_open_candidates(world: &mut ApplicationWorld) {
    let pt = bend_near_junction_point(world);
    click_model_point(world, pt);
    dispatch_spatial(world, GuiSpatialSketchAction::OpenCandidatesAt(pt));
}

#[then("the list contains two Curve entries for Empty3DSketch")]
fn list_contains_two_curve_entries(world: &mut ApplicationWorld) {
    let curves: Vec<_> = spatial_state(world)
        .candidates
        .into_iter()
        .filter(|c| c.kind == GuiSpatialCandidateKind::Curve && c.label == "Curve (Empty3DSketch)")
        .collect();
    assert_eq!(
        curves.len(),
        2,
        "expected two Curve (Empty3DSketch) entries"
    );
}

#[then("the bend is highlighted in the selection color for the first candidate")]
fn bend_highlighted_for_first_candidate(world: &mut ApplicationWorld) {
    assert!(spatial_state(world).selected_arc.is_some());
}

#[when("the user chooses the candidate for the adjoining straight segment")]
fn choose_adjoining_line_candidate(world: &mut ApplicationWorld) {
    let cands = spatial_state(world).candidates;
    let curve_indices: Vec<usize> = cands
        .iter()
        .enumerate()
        .filter(|(_, c)| c.kind == GuiSpatialCandidateKind::Curve)
        .map(|(i, _)| i)
        .collect();
    let second = *curve_indices
        .get(1)
        .expect("expected second Curve candidate");
    dispatch_spatial(world, GuiSpatialSketchAction::SelectCandidate(second));
}

#[then("the bend appears green under the pointer")]
#[then("the rounded bend appears in the preselection color under the pointer")]
fn bend_appears_green_hovered(world: &mut ApplicationWorld) {
    assert!(spatial_state(world).hovered_arc.is_some());
    let overlay = world.app().owner.datum_overlay_for_test();
    assert!(
        overlay
            .axes
            .iter()
            .any(|a| !a.selected && a.color.g > 0.75 && a.color.r < 0.3 && a.color.b < 0.35),
        "expected green preselection highlight on bend"
    );
}

#[then("the context list offers Delete Constraints")]
fn context_list_delete_constraints(world: &mut ApplicationWorld) {
    world.expect_text("Delete Constraints");
}

#[given("the user clicks an unobstructed portion of the bend radius leader")]
#[when("the user clicks an unobstructed portion of the bend radius leader")]
fn click_bend_radius_leader(world: &mut ApplicationWorld) {
    let doc = active_doc(world);
    let anns = world.app().owner.bend_annotation_points_for_test(doc);
    let (_, leader_mid, _, _) = anns.first().expect("expected bend radius annotation");
    click_model_point(world, *leader_mid);
    assert!(spatial_state(world).selected_bend_annotation.is_some());
}

#[then("the context list offers Dimension Properties and Delete")]
fn context_list_dimension_properties_and_delete(world: &mut ApplicationWorld) {
    world.expect_text("Dimension Properties");
    world.expect_text("Delete");
}

#[when("the user presses F9 to hide geometric constraints")]
fn press_f9_hide_constraints(world: &mut ApplicationWorld) {
    press_key(world, ViewportPhysicalKey::F9);
}

#[then("the radius leader and value remain visible in their unselected color")]
fn radius_leader_and_value_visible_unselected(world: &mut ApplicationWorld) {
    let st = spatial_state(world);
    assert!(st.selected_bend_annotation.is_none());
    assert!(!st.bend_annotations.is_empty());
    assert!(st.bend_annotations.iter().all(|(_, _, sel)| !sel));
}

#[given("the user shows all geometric constraints")]
fn show_all_geometric_constraints(world: &mut ApplicationWorld) {
    press_key(world, ViewportPhysicalKey::F8);
    assert!(spatial_state(world).show_constraints);
}

#[given("an axis-alignment glyph is visible beside an adjoining straight segment")]
fn axis_glyph_visible(world: &mut ApplicationWorld) {
    let doc = active_doc(world);
    let glyphs = world.app().owner.axis_constraint_glyph_points_for_test(doc);
    assert!(!glyphs.is_empty(), "expected visible axis-alignment glyph");
}

#[when("the user right-clicks that axis-alignment glyph")]
fn right_click_axis_glyph(world: &mut ApplicationWorld) {
    let doc = active_doc(world);
    let glyphs = world.app().owner.axis_constraint_glyph_points_for_test(doc);
    let (_, _, pos) = glyphs.first().expect("expected axis-alignment glyph");
    right_click_model_point(world, *pos);
}

#[then(
    "the adjoining straight segment and the constraint reference line appear in the selection color"
)]
fn adjoining_line_and_ref_selected_blue(world: &mut ApplicationWorld) {
    assert!(spatial_state(world).selected_axis_constraint.is_some());
    let overlay = world.app().owner.datum_overlay_for_test();
    let blue_selected = overlay
        .axes
        .iter()
        .filter(|a| a.selected && a.color.b > 0.8)
        .count();
    assert!(
        blue_selected >= 2,
        "expected both straight segment and constraint reference line in selection color"
    );
}

#[then("the bend radius annotation remains visible")]
fn bend_radius_annotation_visible(world: &mut ApplicationWorld) {
    assert!(!spatial_state(world).bend_annotations.is_empty());
}

#[then("the constraint context list offers Hide and Delete")]
fn constraint_menu_hide_and_delete(world: &mut ApplicationWorld) {
    world.expect_text("Hide");
    world.expect_text("Delete");
}

#[when("the user dismisses the context menu with Escape")]
fn dismiss_context_menu_escape(world: &mut ApplicationWorld) {
    press_key(world, ViewportPhysicalKey::Escape);
}
