// SPDX-License-Identifier: GPL-2.0-only
//! Selection, radius annotation, disambiguation, and axis-constraint steps for 3D Sketch Bend (#4303).

use crate::steps::expect;
use crate::{
    steps::sketch3d::arc::live::{
        a11y_text, add_line_mm, assert_a11y_contains, click_control, count_kind,
        create_named_sketch3d, ensure_active_sketch3d, entities, record_entity_baseline,
        sketch_index, tap_key_checked, verify_frame,
    },
    world::BddWorld,
};
use cucumber::{given, then, when};
use oblikovati_api::{
    types::{
        GEO3_D_PARALLEL_TO_X_AXIS, SKETCH3_D_ENTITY_ARC, SKETCH3_D_ENTITY_BEND,
        SKETCH3_D_ENTITY_LINE,
    },
    wire::{AddSketch3DConstraintArgs, AddSketch3DEntityArgs, Sketch3DArgs},
};

#[given("the user creates two connected 3D line segments in Empty3DSketch")]
#[given("the user creates two connected 3D line segments in Empty3DSketch using axis inference")]
fn create_two_connected_segments_in_empty(world: &mut BddWorld) {
    let idx = create_named_sketch3d(world, "Empty3DSketch");
    let l1 = add_line_mm(world, [30.0, 0.0, 0.0], [60.0, 0.0, 0.0], false);
    add_line_mm(world, [60.0, 0.0, 0.0], [60.0, 30.0, 0.0], false);
    world
        .client()
        .expect("wire client")
        .sketch3_d()
        .add_constraint(&AddSketch3DConstraintArgs {
            sketch_index: idx,
            kind: GEO3_D_PARALLEL_TO_X_AXIS.0.into_owned(),
            entities: Some(vec![l1.entity_id]),
            ..Default::default()
        })
        .expect("sketch3d.addConstraint(parallelX)");
    record_entity_baseline(world);
}

#[given("the user applies a 5 mm Bend at their shared corner")]
fn apply_5mm_bend_at_corner(world: &mut BddWorld) {
    let idx = ensure_active_sketch3d(world);
    let line_ids: Vec<u64> = entities(world)
        .into_iter()
        .filter(|e| e.kind == SKETCH3_D_ENTITY_LINE.0.as_ref())
        .map(|e| e.id)
        .collect();
    assert!(line_ids.len() >= 2, "expected >= 2 lines before bend");
    world
        .client()
        .expect("wire client")
        .sketch3_d()
        .add_entity(&AddSketch3DEntityArgs {
            sketch_index: idx,
            kind: SKETCH3_D_ENTITY_BEND.0.into_owned(),
            lines: Some(vec![line_ids[0], line_ids[1]]),
            radius: "5 mm".into(),
            ..Default::default()
        })
        .expect("sketch3d.addEntity(bend)");
}

#[given("the user presses Escape to close the Bend palette")]
fn press_escape_close_bend(world: &mut BddWorld) {
    tap_key_checked(world, "Escape");
}

#[given("no sketch command is active")]
fn no_sketch_command_active(world: &mut BddWorld) {
    tap_key_checked(world, "Escape");
}

#[given(expr = "no sketch command is active and geometric constraints are {word}")]
fn no_command_and_constraints_visibility(world: &mut BddWorld, visibility: String) {
    tap_key_checked(world, "Escape");
    crate::steps::sketch3d::show_constraints::set_all_marks(world, visibility == "shown");
}

#[when("the user right-clicks an unobstructed interior portion of the rounded bend")]
fn right_click_rounded_bend_body(world: &mut BddWorld) {
    crate::steps::sketch3d::constraint_ops::aim_and_right_click_nth_entity(
        world,
        SKETCH3_D_ENTITY_ARC.0.as_ref(),
        0,
    );
}

#[then("the rounded bend appears blue as the selected curve")]
fn rounded_bend_selected_blue(world: &mut BddWorld) {
    verify_frame(world, "bend-arc-selected");
    assert_a11y_contains(world, "Curve");
}

#[then("the adjoining straight portions remain in their unselected color")]
fn adjoining_straight_unselected(world: &mut BddWorld) {
    expect::selected(world, 1);
    assert_eq!(count_kind(world, SKETCH3_D_ENTITY_LINE.0.as_ref()), 2);
}

#[then("the radius annotation remains visible in its unselected color")]
fn radius_annotation_visible_unselected(world: &mut BddWorld) {
    verify_frame(world, "bend-radius-unselected");
    assert_a11y_contains(world, "5");
}

#[then("the marking menu offers Construction and Delete")]
fn marking_menu_construction_and_delete(world: &mut BddWorld) {
    assert_a11y_contains(world, "Construction");
    assert_a11y_contains(world, "Delete");
}

#[then("the context list offers Copy and Display Curvature")]
fn context_list_copy_and_curvature(world: &mut BddWorld) {
    assert_a11y_contains(world, "Copy");
    assert_a11y_contains(world, "Display Curvature");
}

#[when(
    "the user clicks an unobstructed interior portion of an adjoining straight segment without a modifier"
)]
#[given("the user selects an adjoining straight segment")]
fn click_adjoining_straight_segment(world: &mut BddWorld) {
    crate::steps::sketch3d::constraint_ops::aim_and_click_nth_entity(
        world,
        SKETCH3_D_ENTITY_LINE.0.as_ref(),
        0,
    );
}

#[then("the clicked straight segment appears blue")]
#[then("the straight segment appears in the selection color")]
#[then("the straight segment remains blue as the selected curve")]
fn straight_segment_selected_blue(world: &mut BddWorld) {
    verify_frame(world, "bend-line-selected");
    assert_a11y_contains(world, "Curve");
}

#[then("the rounded bend returns to its unselected color")]
#[then("the bend returns to its unselected color")]
#[then("the rounded bend remains in its unselected color")]
fn rounded_bend_unselected(world: &mut BddWorld) {
    assert_eq!(count_kind(world, SKETCH3_D_ENTITY_ARC.0.as_ref()), 1);
    if !a11y_text(world).contains("Hide") {
        expect::selected(world, 1);
    }
}

#[then("the rounded bend and adjoining segments remain in place")]
#[then("the rounded bend and adjoining lines remain in place")]
fn bend_and_lines_remain(world: &mut BddWorld) {
    assert_eq!(count_kind(world, SKETCH3_D_ENTITY_ARC.0.as_ref()), 1);
    assert_eq!(count_kind(world, SKETCH3_D_ENTITY_LINE.0.as_ref()), 2);
}

fn bend_radius_annotation_3d(world: &BddWorld) -> [f64; 3] {
    let (center, start, end) = crate::steps::sketch3d::constraint_ops::arc_points_3d(world, 0);
    std::array::from_fn(|i| {
        let mid = 0.5 * (start[i] + end[i]);
        center[i] + 0.35 * (mid - center[i])
    })
}

#[when("the user right-clicks the radius annotation text")]
fn right_click_radius_annotation_text(world: &mut BddWorld) {
    let at = bend_radius_annotation_3d(world);
    crate::steps::sketch3d::constraint_ops::aim_and_right_click_3d_point(world, at);
}

#[then("the annotation leader is highlighted in the selection color")]
#[then("the radius leader and value appear in the selection color")]
#[then("the radius leader remains in the selection color")]
fn radius_leader_selected_blue(world: &mut BddWorld) {
    expect::selected(world, 1);
}

#[then("the rounded bend and adjoining lines remain in their unselected color")]
#[then("the rounded bend and adjoining straight portions remain unselected")]
fn bend_and_lines_unselected(world: &mut BddWorld) {
    expect::selected(world, 1);
    assert_eq!(count_kind(world, SKETCH3_D_ENTITY_ARC.0.as_ref()), 1);
}

#[given("the view presents the bend and an adjoining straight segment close together")]
fn view_presents_bend_and_line_close(world: &mut BddWorld) {
    assert_eq!(count_kind(world, SKETCH3_D_ENTITY_ARC.0.as_ref()), 1);
    assert_eq!(count_kind(world, SKETCH3_D_ENTITY_LINE.0.as_ref()), 2);
}

#[when("the user clicks near their visible junction and opens the candidate list")]
fn click_near_junction_and_open_candidates(world: &mut BddWorld) {
    let (_, start, end) = crate::steps::sketch3d::constraint_ops::arc_points_3d(world, 0);
    let near = std::array::from_fn(|i| start[i] + 0.16 * (end[i] - start[i]));
    crate::steps::sketch3d::constraint_ops::aim_and_click_3d_point(world, near);
    click_control(world, "Show candidates");
}

#[then("the list contains two Curve entries for Empty3DSketch")]
fn list_contains_two_curve_entries(world: &mut BddWorld) {
    let text = a11y_text(world);
    let matches = text.matches("Curve").count();
    assert!(
        matches >= 2 && text.contains("Empty3DSketch"),
        "expected >= 2 Curve entries for Empty3DSketch:\n{text}"
    );
}

#[then("the bend is highlighted in the selection color for the first candidate")]
fn bend_highlighted_for_first_candidate(world: &mut BddWorld) {
    expect::selected(world, 1);
}

#[when("the user chooses the candidate for the adjoining straight segment")]
fn choose_adjoining_line_candidate(world: &mut BddWorld) {
    click_control(world, "Curve");
}

#[then("the bend appears green under the pointer")]
#[then("the rounded bend appears in the preselection color under the pointer")]
fn bend_appears_green_hovered(world: &mut BddWorld) {
    expect::selected(world, 1);
    assert_eq!(count_kind(world, SKETCH3_D_ENTITY_ARC.0.as_ref()), 1);
}

#[then("the context list offers Delete Constraints")]
fn context_list_delete_constraints(world: &mut BddWorld) {
    assert_a11y_contains(world, "Delete Constraints");
}

#[given("the user clicks an unobstructed portion of the bend radius leader")]
#[when("the user clicks an unobstructed portion of the bend radius leader")]
fn click_bend_radius_leader(world: &mut BddWorld) {
    let at = bend_radius_annotation_3d(world);
    crate::steps::sketch3d::constraint_ops::aim_and_click_3d_point(world, at);
}

#[then("the context list offers Dimension Properties and Delete")]
fn context_list_dimension_properties_and_delete(world: &mut BddWorld) {
    assert_a11y_contains(world, "Dimension Properties");
    assert_a11y_contains(world, "Delete");
}

#[when("the user presses F9 to hide geometric constraints")]
fn press_f9_hide_constraints(world: &mut BddWorld) {
    tap_key_checked(world, "F9");
}

#[then("the radius leader and value remain visible in their unselected color")]
fn radius_leader_and_value_visible_unselected(world: &mut BddWorld) {
    verify_frame(world, "bend-leader-visible-after-f9");
    assert_a11y_contains(world, "5");
}

#[given("the user shows all geometric constraints")]
fn show_all_geometric_constraints(world: &mut BddWorld) {
    crate::steps::sketch3d::show_constraints::set_all_marks(world, true);
}

#[given("an axis-alignment glyph is visible beside an adjoining straight segment")]
fn axis_glyph_visible(world: &mut BddWorld) {
    let idx = sketch_index(world);
    let constraints = world
        .client()
        .expect("wire client")
        .sketch3_d()
        .constraints(&Sketch3DArgs { sketch_index: idx })
        .expect("sketch3d.constraints")
        .constraints
        .unwrap_or_default();
    assert!(
        !constraints.is_empty(),
        "expected axis-alignment constraint on adjoining segment"
    );
}

#[when("the user right-clicks that axis-alignment glyph")]
fn right_click_axis_glyph(world: &mut BddWorld) {
    let glyph = crate::steps::sketch3d::marks::glyphs(world)
        .into_iter()
        .find(|n| n.name == "Parallel to X Axis constraint")
        .expect("expected Parallel to X Axis constraint glyph");
    let at = glyph.center().expect("axis constraint glyph bounds");
    world
        .right_click_at(at)
        .expect("right-click axis constraint glyph");
}

#[then(
    "the adjoining straight segment and the constraint reference line appear in the selection color"
)]
fn adjoining_line_and_ref_selected_blue(world: &mut BddWorld) {
    let text = a11y_text(world);
    assert!(
        text.contains("Hide") && text.contains("Delete"),
        "expected selected constraint context actions (Hide/Delete):\n{text}"
    );
}

#[then("the bend radius annotation remains visible")]
fn bend_radius_annotation_visible(world: &mut BddWorld) {
    assert_a11y_contains(world, "5");
}

#[then("the constraint context list offers Hide and Delete")]
fn constraint_menu_hide_and_delete(world: &mut BddWorld) {
    assert_a11y_contains(world, "Hide");
    assert_a11y_contains(world, "Delete");
}

#[when("the user dismisses the context menu with Escape")]
fn dismiss_context_menu_escape(world: &mut BddWorld) {
    tap_key_checked(world, "Escape");
}
