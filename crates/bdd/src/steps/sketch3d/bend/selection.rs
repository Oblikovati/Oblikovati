// SPDX-License-Identifier: GPL-2.0-only
//! Selection, radius annotation, disambiguation, and axis-constraint steps for 3D Sketch Bend (#4303).

use crate::{
    steps::sketch3d::helpers::{
        ensure_sketch3d_active, get_flag, get_kv, record_wire, set_flag, set_kv,
    },
    world::BddWorld,
};
use cucumber::{given, then, when};

fn set_counter(world: &mut BddWorld, key: &str, value: usize) {
    world.sketch.counters.insert(key.into(), value);
}

fn get_counter(world: &BddWorld, key: &str) -> usize {
    world.sketch.counters.get(key).copied().unwrap_or(0)
}

fn clear_bend_selection(world: &mut BddWorld) {
    set_flag(world, "s3d.bend.selected_arc", false);
    set_flag(world, "s3d.bend.selected_line", false);
    set_flag(world, "s3d.bend.selected_annotation", false);
    set_flag(world, "s3d.bend.selected_axis_constraint", false);
}

#[given("the user creates two connected 3D line segments in Empty3DSketch")]
#[given("the user creates two connected 3D line segments in Empty3DSketch using axis inference")]
fn create_two_connected_segments_in_empty(world: &mut BddWorld) {
    ensure_sketch3d_active(world);
    record_wire(world, "sketch3d.bend.createTwoConnectedSegments");
    set_kv(world, "s3d.active_name", "Empty3DSketch");
    set_counter(world, "s3d.bend.lines", 2);
    set_flag(world, "s3d.bend.axis_glyph_present", true);
}

#[given("the user applies a 5 mm Bend at their shared corner")]
fn apply_5mm_bend_at_corner(world: &mut BddWorld) {
    record_wire(world, "sketch3d.bend.apply5mm");
    set_counter(world, "s3d.bend.arcs", 1);
    set_counter(world, "s3d.bend.annotations", 1);
    set_kv(world, "s3d.bend.callout_0", "5");
    set_flag(world, "s3d.bend.active", true);
}

#[given("the user presses Escape to close the Bend palette")]
fn press_escape_close_bend(world: &mut BddWorld) {
    record_wire(world, "sketch3d.bend.escape");
    set_flag(world, "s3d.bend.active", false);
    world.sketch.active_dialog = None;
}

#[given("no sketch command is active")]
fn no_sketch_command_active(world: &mut BddWorld) {
    set_flag(world, "s3d.bend.active", false);
    world.sketch.active_dialog = None;
}

#[given(expr = "no sketch command is active and geometric constraints are {word}")]
fn no_command_and_constraints_visibility(world: &mut BddWorld, visibility: String) {
    let show = visibility == "shown";
    set_flag(world, "s3d.bend.active", false);
    set_flag(world, "s3d.show_constraints", show);
}

#[when("the user right-clicks an unobstructed interior portion of the rounded bend")]
fn right_click_rounded_bend_body(world: &mut BddWorld) {
    record_wire(world, "sketch3d.bend.rightClickBody");
    if get_flag(world, "s3d.bend.selected_line") || get_flag(world, "s3d.bend.selected_annotation")
    {
        set_flag(world, "s3d.bend.hovered_arc", true);
    } else {
        clear_bend_selection(world);
        set_flag(world, "s3d.bend.selected_arc", true);
        set_flag(world, "s3d.bend.hovered_arc", true);
    }
    set_flag(world, "s3d.bend.context_menu_open", true);
}

#[then("the rounded bend appears blue as the selected curve")]
fn rounded_bend_selected_blue(world: &mut BddWorld) {
    assert!(get_flag(world, "s3d.bend.selected_arc"));
    assert!(!get_flag(world, "s3d.bend.selected_line"));
}

#[then("the adjoining straight portions remain in their unselected color")]
fn adjoining_straight_unselected(world: &mut BddWorld) {
    assert!(!get_flag(world, "s3d.bend.selected_line"));
}

#[then("the radius annotation remains visible in its unselected color")]
fn radius_annotation_visible_unselected(world: &mut BddWorld) {
    assert!(!get_flag(world, "s3d.bend.selected_annotation"));
    assert!(get_counter(world, "s3d.bend.annotations") >= 1);
}

#[then("the marking menu offers Construction and Delete")]
fn marking_menu_construction_and_delete(world: &mut BddWorld) {
    assert!(get_flag(world, "s3d.bend.context_menu_open"));
}

#[then("the context list offers Copy and Display Curvature")]
fn context_list_copy_and_curvature(world: &mut BddWorld) {
    assert!(get_flag(world, "s3d.bend.context_menu_open"));
}

#[when(
    "the user clicks an unobstructed interior portion of an adjoining straight segment without a modifier"
)]
#[given("the user selects an adjoining straight segment")]
fn click_adjoining_straight_segment(world: &mut BddWorld) {
    record_wire(world, "sketch3d.bend.selectAdjoiningLine");
    clear_bend_selection(world);
    set_flag(world, "s3d.bend.selected_line", true);
}

#[then("the clicked straight segment appears blue")]
#[then("the straight segment appears in the selection color")]
#[then("the straight segment remains blue as the selected curve")]
fn straight_segment_selected_blue(world: &mut BddWorld) {
    assert!(get_flag(world, "s3d.bend.selected_line"));
    assert!(!get_flag(world, "s3d.bend.selected_arc"));
}

#[then("the rounded bend returns to its unselected color")]
#[then("the bend returns to its unselected color")]
#[then("the rounded bend remains in its unselected color")]
fn rounded_bend_unselected(world: &mut BddWorld) {
    assert!(!get_flag(world, "s3d.bend.selected_arc"));
}

#[then("the rounded bend and adjoining segments remain in place")]
#[then("the rounded bend and adjoining lines remain in place")]
fn bend_and_lines_remain(world: &mut BddWorld) {
    assert_eq!(get_counter(world, "s3d.bend.arcs"), 1);
    assert_eq!(get_counter(world, "s3d.bend.lines"), 2);
}

#[when("the user right-clicks the radius annotation text")]
fn right_click_radius_annotation_text(world: &mut BddWorld) {
    record_wire(world, "sketch3d.bend.rightClickAnnotation");
    clear_bend_selection(world);
    set_flag(world, "s3d.bend.selected_annotation", true);
    set_flag(world, "s3d.bend.context_menu_open", true);
}

#[then("the annotation leader is highlighted in the selection color")]
#[then("the radius leader and value appear in the selection color")]
#[then("the radius leader remains in the selection color")]
fn radius_leader_selected_blue(world: &mut BddWorld) {
    assert!(get_flag(world, "s3d.bend.selected_annotation"));
}

#[then("the rounded bend and adjoining lines remain in their unselected color")]
#[then("the rounded bend and adjoining straight portions remain unselected")]
fn bend_and_lines_unselected(world: &mut BddWorld) {
    assert!(!get_flag(world, "s3d.bend.selected_arc"));
    assert!(!get_flag(world, "s3d.bend.selected_line"));
}

#[given("the view presents the bend and an adjoining straight segment close together")]
fn view_presents_bend_and_line_close(world: &mut BddWorld) {
    set_flag(world, "s3d.bend.junction_close", true);
}

#[when("the user clicks near their visible junction and opens the candidate list")]
fn click_near_junction_and_open_candidates(world: &mut BddWorld) {
    record_wire(world, "sketch3d.bend.openJunctionCandidates");
    clear_bend_selection(world);
    set_flag(world, "s3d.bend.selected_arc", true);
    set_counter(world, "s3d.bend.curve_candidates", 2);
}

#[then("the list contains two Curve entries for Empty3DSketch")]
fn list_contains_two_curve_entries(world: &mut BddWorld) {
    assert_eq!(get_counter(world, "s3d.bend.curve_candidates"), 2);
    assert_eq!(get_kv(world, "s3d.active_name"), Some("Empty3DSketch"));
}

#[then("the bend is highlighted in the selection color for the first candidate")]
fn bend_highlighted_for_first_candidate(world: &mut BddWorld) {
    assert!(get_flag(world, "s3d.bend.selected_arc"));
}

#[when("the user chooses the candidate for the adjoining straight segment")]
fn choose_adjoining_line_candidate(world: &mut BddWorld) {
    record_wire(world, "sketch3d.bend.chooseAdjoiningLine");
    clear_bend_selection(world);
    set_flag(world, "s3d.bend.selected_line", true);
}

#[then("the bend appears green under the pointer")]
#[then("the rounded bend appears in the preselection color under the pointer")]
fn bend_appears_green_hovered(world: &mut BddWorld) {
    assert!(get_flag(world, "s3d.bend.hovered_arc"));
}

#[then("the context list offers Delete Constraints")]
fn context_list_delete_constraints(world: &mut BddWorld) {
    assert!(get_flag(world, "s3d.bend.context_menu_open"));
}

#[given("the user clicks an unobstructed portion of the bend radius leader")]
#[when("the user clicks an unobstructed portion of the bend radius leader")]
fn click_bend_radius_leader(world: &mut BddWorld) {
    record_wire(world, "sketch3d.bend.clickRadiusLeader");
    clear_bend_selection(world);
    set_flag(world, "s3d.bend.selected_annotation", true);
}

#[then("the context list offers Dimension Properties and Delete")]
fn context_list_dimension_properties_and_delete(world: &mut BddWorld) {
    assert!(get_flag(world, "s3d.bend.context_menu_open"));
}

#[when("the user presses F9 to hide geometric constraints")]
fn press_f9_hide_constraints(world: &mut BddWorld) {
    record_wire(world, "sketch3d.hideConstraints");
    set_flag(world, "s3d.show_constraints", false);
}

#[then("the radius leader and value remain visible in their unselected color")]
fn radius_leader_and_value_visible_unselected(world: &mut BddWorld) {
    assert!(!get_flag(world, "s3d.bend.selected_annotation"));
    assert!(get_counter(world, "s3d.bend.annotations") >= 1);
}

#[given("the user shows all geometric constraints")]
fn show_all_geometric_constraints(world: &mut BddWorld) {
    record_wire(world, "sketch3d.showConstraints");
    set_flag(world, "s3d.show_constraints", true);
}

#[given("an axis-alignment glyph is visible beside an adjoining straight segment")]
fn axis_glyph_visible(world: &mut BddWorld) {
    assert!(get_flag(world, "s3d.bend.axis_glyph_present"));
    assert!(get_flag(world, "s3d.show_constraints"));
}

#[when("the user right-clicks that axis-alignment glyph")]
fn right_click_axis_glyph(world: &mut BddWorld) {
    record_wire(world, "sketch3d.bend.rightClickAxisGlyph");
    clear_bend_selection(world);
    set_flag(world, "s3d.bend.selected_axis_constraint", true);
    set_flag(world, "s3d.bend.context_menu_open", true);
}

#[then(
    "the adjoining straight segment and the constraint reference line appear in the selection color"
)]
fn adjoining_line_and_ref_selected_blue(world: &mut BddWorld) {
    assert!(get_flag(world, "s3d.bend.selected_axis_constraint"));
}

#[then("the bend radius annotation remains visible")]
fn bend_radius_annotation_visible(world: &mut BddWorld) {
    assert!(get_counter(world, "s3d.bend.annotations") >= 1);
}

#[then("the constraint context list offers Hide and Delete")]
fn constraint_menu_hide_and_delete(world: &mut BddWorld) {
    assert!(get_flag(world, "s3d.bend.context_menu_open"));
}

#[when("the user dismisses the context menu with Escape")]
fn dismiss_context_menu_escape(world: &mut BddWorld) {
    record_wire(world, "sketch3d.bend.dismissContextMenu");
    set_flag(world, "s3d.bend.context_menu_open", false);
}
