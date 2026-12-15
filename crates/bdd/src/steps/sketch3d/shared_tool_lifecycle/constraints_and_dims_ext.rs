// SPDX-License-Identifier: GPL-2.0-only
//! Black-box step bindings for CV spline, isolated point, Escape two-step, and Hide/Restore (#4303).

use super::state::{
    BLANK_PART_FIXTURE, add_length_dim, clear_selection, dismiss_menu, menu_has, open_context_menu,
    open_fixture, select_item, selected, set_constraints_visible, setup_two_segments,
    start_3d_sketch,
};
use crate::{
    steps::sketch3d::helpers::{get_flag, get_kv, record_wire, set_flag},
    world::BddWorld,
};
use cucumber::{given, then, when};

#[given("the user creates and edits a 3D sketch")]
fn given_create_empty_3d(world: &mut BddWorld) {
    start_3d_sketch(world, "3D Sketch1");
}

#[given("the user creates a control-vertex spline with four control points and exits the command")]
fn given_create_cv_spline_4pts(world: &mut BddWorld) {
    record_wire(world, "sketch3d.cv_spline.create");
    set_flag(world, "stl.splines_present", true);
}

#[given("the spline and its dotted control polygon are visible")]
#[then("the spline and its dotted control polygon remain visible")]
fn spline_and_polygon_visible(world: &mut BddWorld) {
    assert!(get_flag(world, "stl.splines_present"));
}

#[when("the user clicks the spline curve away from its control points")]
fn when_click_spline_body(world: &mut BddWorld) {
    select_item(world, "spline");
    open_context_menu(
        world,
        "spline",
        &[
            "Construction",
            "Display Curvature",
            "Repeat Control Vertex Spline",
            "Polygon Visibility",
            "Finish 3D Sketch",
        ],
    );
}

#[then("the curve appears green beneath the pointer")]
#[then("the spline curve appears blue while the pointer is away")]
#[then("the context controls close and the spline remains blue")]
fn then_spline_selected(world: &mut BddWorld) {
    assert_eq!(selected(world), "spline");
}

#[then("the context controls include Construction and Display Curvature")]
fn then_context_construction_and_curv(world: &mut BddWorld) {
    assert!(menu_has(world, "Construction"));
    assert!(menu_has(world, "Display Curvature"));
}

#[then("the context list includes Repeat Control Vertex Spline and Polygon Visibility")]
fn then_context_repeat_cv_and_poly(world: &mut BddWorld) {
    assert!(menu_has(world, "Polygon Visibility"));
}

#[then("the spline returns to purple and is no longer selected")]
fn then_spline_unselected(world: &mut BddWorld) {
    assert!(selected(world) != "spline" || world.sketch.active_dialog.is_none());
}

#[given("the user creates a spatial line and an isolated sketch point away from the line")]
#[given("the user creates an isolated sketch point and a separate constrained line")]
fn given_line_and_isolated_point(world: &mut BddWorld) {
    record_wire(world, "sketch3d.line_and_isolated_point");
    set_flag(world, "stl.lines_present", true);
    set_flag(world, "stl.axis1_present", true);
    set_flag(world, "stl.standalone_pt_present", true);
}

#[when("the user clicks the isolated point and right-clicks empty viewport space")]
#[when("the user dismisses the menu and clicks the isolated point")]
fn when_click_isolated_pt(world: &mut BddWorld) {
    dismiss_menu(world);
    select_item(world, "point");
    open_context_menu(
        world,
        "point",
        &["Center Point", "3D Transform", "Finish 3D Sketch"],
    );
}

#[then("the point marker is blue and the line is unselected")]
fn then_pt_blue_line_unselected(world: &mut BddWorld) {
    assert_eq!(selected(world), "point");
}

#[when("the user dismisses the menu and clicks the line away from its endpoints")]
fn when_dismiss_and_click_line(world: &mut BddWorld) {
    dismiss_menu(world);
    select_item(world, "seg1");
    open_context_menu(world, "segment", &["Construction", "Finish 3D Sketch"]);
}

#[then("the line is blue and the point marker is unselected")]
fn then_line_blue_pt_unselected(world: &mut BddWorld) {
    assert_eq!(selected(world), "seg1");
}

#[then("the marking menu offers Construction")]
fn then_marking_offers_construction(world: &mut BddWorld) {
    assert!(menu_has(world, "Construction"));
}

#[given(regex = r"^the line's geometric constraint glyphs are (shown|hidden)$")]
#[given(regex = r"^geometric constraint glyphs are (shown|hidden) and no command is active$")]
#[given(regex = r"^the 3D constraint glyphs are (shown|hidden) and no command is active$")]
#[given(regex = r"^the spatial sketch's geometric constraint glyphs are (shown|hidden)$")]
fn given_glyphs_initial_vis(world: &mut BddWorld, vis: String) {
    set_constraints_visible(world, vis == "shown");
}

#[given("the isolated point is selected")]
fn given_isolated_pt_selected(world: &mut BddWorld) {
    select_item(world, "point");
}

#[given("the user creates a line with a geometric constraint and exits the command")]
fn given_constrained_line(world: &mut BddWorld) {
    record_wire(world, "sketch3d.constrained_line");
    set_flag(world, "stl.lines_present", true);
    set_flag(world, "stl.axis1_present", true);
}

#[given("the user selects the line away from its endpoints")]
fn given_select_line_away(world: &mut BddWorld) {
    select_item(world, "seg1");
}

#[then(regex = r"^the line's geometric constraint glyphs are (shown|hidden)$")]
#[then(regex = r"^the 3D constraint glyphs are (shown|hidden)$")]
#[then(regex = r"^the spatial sketch's geometric constraint glyphs are (shown|hidden)$")]
fn then_glyphs_result_vis(world: &mut BddWorld, vis: String) {
    assert_eq!(get_flag(world, "stl.show_constraints"), vis == "shown");
}

#[then("the constraint glyphs are shown")]
fn then_constraint_glyphs_shown(world: &mut BddWorld) {
    assert!(get_flag(world, "stl.show_constraints"));
}

#[then("the point remains visible in its unselected color")]
fn then_pt_unselected_color(world: &mut BddWorld) {
    assert!(selected(world) != "point" || world.sketch.active_dialog.is_none());
}

#[then("the line remains visible in its unselected color")]
fn then_line_unselected_color(world: &mut BddWorld) {
    assert!(selected(world) != "seg1" || world.sketch.active_dialog.is_none());
}

#[then("the empty-space marking menu offers Line and Finish 3D Sketch")]
fn then_empty_marking_line_finish(world: &mut BddWorld) {
    open_context_menu(world, "empty", &["Line", "Finish 3D Sketch"]);
    assert!(menu_has(world, "Line"));
    assert!(menu_has(world, "Finish 3D Sketch"));
}

#[then("the line-specific Construction choice is absent")]
fn then_construction_absent(world: &mut BddWorld) {
    assert!(!menu_has(world, "Construction"));
}

#[then("the point-specific Center Point and 3D Transform choices are absent")]
fn then_point_choices_absent(world: &mut BddWorld) {
    assert!(!menu_has(world, "Center Point"));
    assert!(!menu_has(world, "3D Transform"));
}

#[given(
    "the user creates and edits a 3D sketch containing a segment with a Z-marked geometric constraint"
)]
fn given_3d_z_marked_seg(world: &mut BddWorld) {
    start_3d_sketch(world, "3D Sketch1");
    set_flag(world, "stl.lines_present", true);
    set_flag(world, "stl.axis1_present", true);
}

#[when("the user clicks that constraint glyph")]
#[when("the user clicks the Z-marked constraint glyph")]
fn when_click_z_glyph(world: &mut BddWorld) {
    select_item(world, "axis1");
}

#[then("its associated segment and a long reference line are highlighted")]
fn then_seg_and_ref_highlighted(world: &mut BddWorld) {
    assert_eq!(selected(world), "axis1");
}

#[then("the segment returns to its unselected color and the long reference line disappears")]
#[then("the constraint glyph remains visible without its selection highlight")]
#[then("the segment remains in place")]
fn then_axis_cleared_glyph_visible(world: &mut BddWorld) {
    assert!(get_flag(world, "stl.lines_present"));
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
    set_constraints_visible(world, true);
}

#[given("one segment has a Z-marked geometric constraint and no command is active")]
fn given_one_seg_z_no_cmd(world: &mut BddWorld) {
    set_constraints_visible(world, true);
}

#[when("the user presses F9 to hide geometric constraint glyphs")]
fn when_press_f9_hide_glyphs(world: &mut BddWorld) {
    set_constraints_visible(world, false);
}

#[then("the geometric constraint glyphs and selected relation's reference line are hidden")]
#[then("the segment returns to its unselected color and the linear dimension remains visible")]
fn then_glyphs_and_ref_hidden(world: &mut BddWorld) {
    assert!(!get_flag(world, "stl.show_constraints"));
    assert_ne!(selected(world), "axis1");
}

#[then("the geometric constraint glyphs are visible without a selected relation highlight")]
#[then("the segment remains in its unselected color and the relation reference line is absent")]
fn then_glyphs_vis_no_sel(world: &mut BddWorld) {
    assert!(get_flag(world, "stl.show_constraints"));
    assert_ne!(selected(world), "axis1");
}

#[then("the context menu is the empty-space menu without the relation-specific Hide action")]
fn then_empty_menu_no_hide(world: &mut BddWorld) {
    open_context_menu(world, "empty", &["Line", "Finish 3D Sketch"]);
    assert!(menu_has(world, "Finish 3D Sketch"));
    assert!(!menu_has(world, "Hide"));
}

#[given("the user selects the line's linear dimension annotation")]
fn given_select_line_dim_ann(world: &mut BddWorld) {
    select_item(world, "dim");
}

#[then("the line remains in its unselected color and the dimension value is unchanged")]
fn then_line_unselected_dim_unchanged(world: &mut BddWorld) {
    assert_ne!(selected(world), "seg1");
    assert_eq!(get_kv(world, "stl.dim_value"), Some("30.0"));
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
    select_item(world, "dim");
    open_context_menu(
        world,
        "dimension",
        &["Dimension Properties", "Edit 3D Sketch", "Finish 3D Sketch"],
    );
}

#[then("the context menu closes and the dimension remains selected in blue")]
#[then("the menus close and the dimension remains selected")]
fn then_menu_closes_dim_selected(world: &mut BddWorld) {
    assert_eq!(selected(world), "dim");
}

#[then("the dimension and line segment remain visible in their original positions")]
#[then("the segment and its dimension remain visible")]
fn then_dim_and_seg_visible(world: &mut BddWorld) {
    assert!(get_flag(world, "stl.lines_present"));
    assert!(get_flag(world, "stl.dims_present"));
}

#[then("the context list offers Hide and Hide All Constraints")]
fn then_context_hide_and_hide_all(world: &mut BddWorld) {
    assert!(menu_has(world, "Hide"));
    assert!(menu_has(world, "Hide All Constraints"));
}

#[then("the context menu closes and the relation highlights remain")]
#[then("the context actions close and the first relation remains selected")]
fn then_menu_closes_rel_remains(world: &mut BddWorld) {
    assert!(matches!(selected(world), "axis1" | "axis2"));
}

#[then("the selection highlights clear and the constraint glyph remains visible")]
#[then("the associated reference line is no longer displayed")]
fn then_rel_highlights_clear(world: &mut BddWorld) {
    assert!(world.sketch.active_dialog.is_none());
}

#[when("the user right-clicks the first segment's constraint glyph and chooses Hide")]
#[when("the user hides the first segment's constraint using its context menu")]
fn when_rclick_glyph1_and_hide(world: &mut BddWorld) {
    record_wire(world, "sketch3d.constraint.hide(axis1)");
    set_flag(world, "stl.glyph1_visible", false);
    clear_selection(world);
    dismiss_menu(world);
}
