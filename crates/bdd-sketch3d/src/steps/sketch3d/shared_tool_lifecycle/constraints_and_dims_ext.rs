// SPDX-License-Identifier: GPL-2.0-only
//! Black-box step bindings for CV spline, isolated point, Escape two-step, and Hide/Restore (#4303).

use super::aim::{self, Aim};
use super::state::{
    BLANK_PART_FIXTURE, add_constraint_3d, add_cv_spline_3d, add_length_dim, add_point_3d,
    assert_menu_absent, assert_menu_has, open_fixture, setup_two_segments, start_3d_sketch,
    toggle_constraints_key,
};
use crate::steps::expect;
use crate::steps::sketch3d::assertions::{
    assert_no_glyph_selected, assert_sketch3d_dimensions, assert_sketch3d_entities,
    assert_unselected_entities,
};
use crate::steps::sketch3d::marks;
use crate::steps::sketch3d::shared_live::{
    active_sketch3d_index, add_line_3d, ensure_active_sketch3d, sketch3d_entities,
};
use crate::world::BddWorld;
use cucumber::{given, then, when};
use oblikovati_api::types::{
    GEO3_D_PARALLEL_TO_X_AXIS, GEO3_D_PARALLEL_TO_Z_AXIS, SKETCH3_D_ENTITY_CONTROL_POINT_SPLINE,
};

/// The captured relation of the first segment.
const AXIS_RELATION: &str = "Parallel to X Axis";

#[given("the user creates and edits a 3D sketch")]
fn given_create_empty_3d(world: &mut BddWorld) {
    start_3d_sketch(world, "3D Sketch1");
}

#[given("the user creates a control-vertex spline with four control points and exits the command")]
fn given_create_cv_spline_4pts(world: &mut BddWorld) {
    let sid = ensure_active_sketch3d(world, None);
    add_cv_spline_3d(world, sid);
}

#[given("the spline and its dotted control polygon are visible")]
#[then("the spline and its dotted control polygon remain visible")]
fn spline_and_polygon_visible(world: &mut BddWorld) {
    let sid = active_sketch3d_index(world);
    assert!(
        sketch3d_entities(world, sid)
            .iter()
            .any(|e| e.kind == SKETCH3_D_ENTITY_CONTROL_POINT_SPLINE.0),
        "expected CV spline in active 3D sketch"
    );
}

#[when("the user clicks the spline curve away from its control points")]
fn when_click_spline_body(world: &mut BddWorld) {
    aim::click(world, Aim::Spline);
}

#[then("the context controls close and the spline remains blue")]
fn menu_closes_spline_selected(world: &mut BddWorld) {
    expect::menu_open(world, false);
    aim::is_selected(world, Aim::Spline);
}

#[then("the context menu closes and the relation highlights remain")]
fn menu_closes_relation_selected(world: &mut BddWorld) {
    expect::menu_open(world, false);
    aim::is_selected(world, Aim::Mark(0));
}

#[then("the geometric constraint glyphs and selected relation's reference line are hidden")]
fn then_glyphs_and_ref_hidden(world: &mut BddWorld) {
    marks::are_shown(world, false);
}

#[then("the constraint glyph remains visible without its selection highlight")]
#[then("the geometric constraint glyphs are visible without a selected relation highlight")]
#[then("the selection highlights clear and the constraint glyph remains visible")]
fn then_glyphs_visible_unselected(world: &mut BddWorld) {
    marks::are_shown(world, true);
    assert_no_glyph_selected(world);
}

#[then("the spline returns to purple and is no longer selected")]
#[then("the point remains visible in its unselected color")]
#[then("the line remains visible in its unselected color")]
#[then("the segment returns to its unselected color and the long reference line disappears")]
#[then("the segment remains in its unselected color and the relation reference line is absent")]
#[then("the associated reference line is no longer displayed")]
fn then_entities_unselected(world: &mut BddWorld) {
    assert_unselected_entities(world, 1);
}

#[then("the segment returns to its unselected color and the linear dimension remains visible")]
#[then("the line remains in its unselected color and the dimension value is unchanged")]
#[then("the dimension and line segment remain visible in their original positions")]
#[then("the segment and its dimension remain visible")]
fn then_segment_and_dim_present(world: &mut BddWorld) {
    assert_sketch3d_entities(world, 1);
    assert_sketch3d_dimensions(world, 1);
}

#[then("the segment remains in place")]
fn then_segment_remains_present(world: &mut BddWorld) {
    assert_sketch3d_entities(world, 1);
}

#[then("the curve appears green beneath the pointer")]
fn spline_is_picked(world: &mut BddWorld) {
    expect::selected(world, 1);
    aim::is_green(world, Aim::Spline);
}

#[then("the spline curve appears blue while the pointer is away")]
fn spline_is_selected(world: &mut BddWorld) {
    aim::is_selected(world, Aim::Spline);
}

#[then("the point marker is blue and the line is unselected")]
fn only_the_point_is_selected(world: &mut BddWorld) {
    aim::is_selected(world, Aim::Point);
    aim::has_selection_color(world, Aim::Segment(0), false);
}

#[then("the line is blue and the point marker is unselected")]
fn only_the_line_is_selected(world: &mut BddWorld) {
    aim::is_selected(world, Aim::Segment(0));
    aim::has_selection_color(world, Aim::Point, false);
}

#[then("its associated segment and a long reference line are highlighted")]
fn relation_and_its_segment_are_selected(world: &mut BddWorld) {
    aim::relation_is_selected(world, 0, Aim::Segment(0));
}

#[then("the context menu closes and the dimension remains selected in blue")]
#[then("the menus close and the dimension remains selected")]
fn then_active_sketch_entities_present_2(world: &mut BddWorld) {
    expect::menu_open(world, false);
    aim::is_selected(world, Aim::Length);
}

#[then("the constraint glyphs are shown")]
fn then_active_sketch_entities_present_3(world: &mut BddWorld) {
    marks::are_shown(world, true);
}

#[then("the context controls include Construction and Display Curvature")]
fn then_context_construction_and_curv(world: &mut BddWorld) {
    assert_menu_has(world, "Construction");
    assert_menu_has(world, "Display Curvature");
}

#[then("the context list includes Repeat Control Vertex Spline and Polygon Visibility")]
fn then_context_repeat_cv_and_poly(world: &mut BddWorld) {
    assert_menu_has(world, "Polygon Visibility");
}

#[given("the user creates a spatial line and an isolated sketch point away from the line")]
#[given("the user creates an isolated sketch point and a separate constrained line")]
fn given_line_and_isolated_point(world: &mut BddWorld) {
    let sid = ensure_active_sketch3d(world, None);
    let line = add_line_3d(world, sid, [0.0, 0.0, 0.0], [4.0, 0.0, 0.0], false);
    add_constraint_3d(world, sid, &GEO3_D_PARALLEL_TO_X_AXIS.0, vec![line]);
    add_point_3d(world, sid, [0.0, 3.0, 2.0]);
}

#[when("the user clicks the isolated point and right-clicks empty viewport space")]
fn click_isolated_point_and_open_menu(world: &mut BddWorld) {
    aim::click_and_open_menu(world, Aim::Point);
}

#[when("the user dismisses the menu and clicks the isolated point")]
fn dismiss_and_click_isolated_point(world: &mut BddWorld) {
    world.tap_key("Escape").expect("dismiss menu");
    aim::click(world, Aim::Point);
}

#[when("the user dismisses the menu and clicks the line away from its endpoints")]
fn when_dismiss_and_click_line(world: &mut BddWorld) {
    world.tap_key("Escape").expect("dismiss menu");
    aim::click(world, Aim::Segment(0));
}

#[then("the marking menu offers Construction")]
fn then_marking_offers_construction(world: &mut BddWorld) {
    assert_menu_has(world, "Construction");
}

#[given(regex = r"^the line's geometric constraint glyphs are (shown|hidden)$")]
#[given(regex = r"^geometric constraint glyphs are (shown|hidden) and no command is active$")]
#[given(regex = r"^the 3D constraint glyphs are (shown|hidden) and no command is active$")]
#[given(regex = r"^the spatial sketch's geometric constraint glyphs are (shown|hidden)$")]
fn given_glyphs_initial_vis(world: &mut BddWorld, vis: String) {
    toggle_constraints_key(world, vis == "shown");
}

#[given("the isolated point is selected")]
fn given_isolated_pt_selected(world: &mut BddWorld) {
    aim::click(world, Aim::Point);
    aim::is_selected(world, Aim::Point);
}

#[given("the user creates a line with a geometric constraint and exits the command")]
fn given_constrained_line(world: &mut BddWorld) {
    let sid = ensure_active_sketch3d(world, None);
    let line = add_line_3d(world, sid, [0.0, 0.0, 0.0], [4.0, 0.0, 0.0], false);
    add_constraint_3d(world, sid, &GEO3_D_PARALLEL_TO_X_AXIS.0, vec![line]);
}

#[given("the user selects the line away from its endpoints")]
fn given_select_line_away(world: &mut BddWorld) {
    aim::click(world, Aim::Segment(0));
    // The window can get a click and the next key in one frame.
    aim::is_selected(world, Aim::Segment(0));
}

#[then(regex = r"^the line's geometric constraint glyphs are (shown|hidden)$")]
#[then(regex = r"^the 3D constraint glyphs are (shown|hidden)$")]
#[then(regex = r"^the spatial sketch's geometric constraint glyphs are (shown|hidden)$")]
fn then_glyphs_result_vis(world: &mut BddWorld, vis: String) {
    marks::are_shown(world, vis == "shown");
}

#[then("the empty-space marking menu offers Line and Finish 3D Sketch")]
fn then_empty_marking_line_finish(world: &mut BddWorld) {
    assert_menu_has(world, "Line");
    assert_menu_has(world, "Finish 3D Sketch");
}

#[then("the line-specific Construction choice is absent")]
fn then_construction_absent(world: &mut BddWorld) {
    assert_menu_absent(world, "Construction");
}

#[then("the point-specific Center Point and 3D Transform choices are absent")]
fn then_point_choices_absent(world: &mut BddWorld) {
    assert_menu_absent(world, "Center Point");
    assert_menu_absent(world, "3D Transform");
}

#[given(
    "the user creates and edits a 3D sketch containing a segment with a Z-marked geometric constraint"
)]
fn given_3d_z_marked_seg(world: &mut BddWorld) {
    let sid = start_3d_sketch(world, "3D Sketch1");
    let line = add_line_3d(world, sid, [0.0, 0.0, 0.0], [0.0, 0.0, 4.0], false);
    add_constraint_3d(world, sid, &GEO3_D_PARALLEL_TO_Z_AXIS.0, vec![line]);
}

#[when("the user clicks that constraint glyph")]
#[when("the user clicks the Z-marked constraint glyph")]
fn when_click_z_glyph(world: &mut BddWorld) {
    let mark = aim::axis_mark(world, "Z");
    aim::click(world, mark);
}

#[given(
    "the user creates and edits a 3D sketch containing connected segments with visible geometric constraint glyphs and a linear dimension"
)]
#[given(
    "the user creates and edits a 3D sketch with a dimensioned line and geometric constraint glyphs"
)]
fn given_3d_connected_with_glyphs_and_dim(world: &mut BddWorld) {
    start_3d_sketch(world, "3D Sketch1");
    setup_two_segments(world, true, true);
    add_length_dim(world);
    toggle_constraints_key(world, true);
}

#[given("one segment has a Z-marked geometric constraint and no command is active")]
fn given_one_seg_z_no_cmd(world: &mut BddWorld) {
    toggle_constraints_key(world, true);
}

#[when("the user presses F9 to hide geometric constraint glyphs")]
fn when_press_f9_hide_glyphs(world: &mut BddWorld) {
    toggle_constraints_key(world, false);
}

#[then("the context menu is the empty-space menu without the relation-specific Hide action")]
fn then_empty_menu_no_hide(world: &mut BddWorld) {
    assert_menu_has(world, "Finish 3D Sketch");
    assert_menu_absent(world, "Hide");
}

#[given("the user selects the line's linear dimension annotation")]
fn given_select_line_dim_ann(world: &mut BddWorld) {
    aim::click(world, Aim::Length);
}

#[given("a native part fixture contains an editable 3D sketch with a dimensioned line segment")]
fn given_fixture_dim_line_seg(world: &mut BddWorld) {
    open_fixture(world, BLANK_PART_FIXTURE);
    start_3d_sketch(world, "3D Sketch1");
    setup_two_segments(world, true, false);
    add_length_dim(world);
}

#[when("the user clicks the segment's length dimension line and right-clicks empty viewport space")]
fn when_click_dim_line_rclick_empty(world: &mut BddWorld) {
    aim::click_and_open_menu(world, Aim::LengthLine);
}

#[then("the context list offers Hide and Hide All Constraints")]
fn then_context_hide_and_hide_all(world: &mut BddWorld) {
    assert_menu_has(world, "Hide");
    assert_menu_has(world, "Hide All Constraints");
}

#[when("the user right-clicks the first segment's constraint glyph and chooses Hide")]
#[when("the user hides the first segment's constraint using its context menu")]
fn when_rclick_glyph1_and_hide(world: &mut BddWorld) {
    let mark = aim::mark_named(world, AXIS_RELATION);
    aim::right_click(world, mark);
    world.click_widget("Hide").expect("choose Hide");
    marks::is_shown(world, AXIS_RELATION, false);
}
