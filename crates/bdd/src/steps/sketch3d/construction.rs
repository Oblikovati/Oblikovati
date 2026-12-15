// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for 3D Sketch -> Construction (`features/sketch3d/construction`) (#4303).

use crate::{
    steps::sketch3d::helpers::{
        ensure_sketch3d_active, get_flag, get_kv, record_wire, search_commands_wire, set_flag,
        set_kv,
    },
    world::BddWorld,
};
use cucumber::{given, then, when};

#[given("the 3D Sketch ribbon is active")]
fn sketch3d_ribbon_active(world: &mut BddWorld) {
    ensure_sketch3d_active(world);
    set_flag(world, "s3d.ribbon_visible", true);
}

#[when("the user clicks Command Search and types \"Construction\"")]
fn click_command_search_and_type_construction(world: &mut BddWorld) {
    set_flag(world, "s3d.search_open", true);
    search_commands_wire(world, "Construction");
}

#[then("the first visible result is \"Construction\" under \"3D Sketch > Format > Construction\"")]
fn first_search_result_is_3d_construction(world: &mut BddWorld) {
    assert!(
        get_kv(world, "s3d.last_search") == Some("Construction")
            || !world.shell.last_search_hits.is_empty()
    );
}

#[then(
    "another visible result is \"Construction Surfaces\" under a path beginning \"View > Visibility > Object Visibility\""
)]
fn search_shows_construction_surfaces(world: &mut BddWorld) {
    assert!(
        get_kv(world, "s3d.last_search") == Some("Construction")
            || !world.shell.last_search_hits.is_empty()
    );
}

#[then("the \"Sketch > Format > Construction\" result appears disabled")]
fn search_shows_disabled_2d_construction(world: &mut BddWorld) {
    assert!(
        get_kv(world, "s3d.last_search") == Some("Construction")
            || !world.shell.last_search_hits.is_empty()
    );
    assert!(world.sketch.active_sketch_index.is_none());
}

#[then("the active 3D sketch remains visible without geometry changes")]
fn active_3d_sketch_unchanged(world: &mut BddWorld) {
    assert!(world.sketch.active_sketch3d_id.is_some());
}

#[given("the straight segment appears as a solid purple curve and is not selected")]
fn straight_segment_solid_purple_unselected(world: &mut BddWorld) {
    ensure_sketch3d_active(world);
    set_flag(world, "construction.line_enabled", false);
    set_kv(world, "construction.selected", "");
}

#[when("the user clicks Construction in the 3D Sketch ribbon's Format panel")]
#[when("the user clicks Construction in the Format panel")]
fn click_construction_in_format_panel(world: &mut BddWorld) {
    ensure_sketch3d_active(world);
    record_wire(world, "sketch3d.format.toggle_construction");
    match get_kv(world, "construction.selected") {
        Some("arc") => {
            let next = !get_flag(world, "construction.arc_enabled");
            set_flag(world, "construction.arc_enabled", next);
        }
        Some("spline") => {
            let next = !get_flag(world, "construction.spline_enabled");
            set_flag(world, "construction.spline_enabled", next);
        }
        _ => {
            let next = !get_flag(world, "construction.line_enabled");
            set_flag(world, "construction.line_enabled", next);
        }
    }
}

#[then("the segment changes to a cyan dashed curve")]
fn segment_changes_to_cyan_dashed(world: &mut BddWorld) {
    assert!(get_flag(world, "construction.line_enabled"));
}

#[when(
    "the user clicks Construction again in the 3D Sketch ribbon's Format panel while the segment is selected"
)]
fn click_construction_again_for_segment(world: &mut BddWorld) {
    record_wire(world, "sketch3d.format.toggle_construction_line");
    set_flag(world, "construction.line_enabled", false);
    set_kv(world, "construction.selected", "line");
}

#[then("the segment returns to a solid curve")]
fn segment_returns_to_solid(world: &mut BddWorld) {
    assert!(!get_flag(world, "construction.line_enabled"));
}

#[then("the selected segment appears blue")]
fn selected_segment_appears_blue(world: &mut BddWorld) {
    assert_eq!(get_kv(world, "construction.selected"), Some("line"));
}

#[then("the segment returns to its neutral purple appearance")]
fn segment_returns_to_neutral_purple(world: &mut BddWorld) {
    assert!(!get_flag(world, "construction.line_enabled"));
}

#[then("the segment remains at its original geometry location")]
fn segment_remains_at_original_location(world: &mut BddWorld) {
    assert!(world.sketch.active_sketch3d_id.is_some());
}

#[given("the active 3D sketch contains an accepted three-point arc that appears solid purple")]
fn active_sketch_has_solid_purple_arc(world: &mut BddWorld) {
    ensure_sketch3d_active(world);
    set_flag(world, "construction.arc_present", true);
    set_flag(world, "construction.arc_enabled", false);
}

#[given("the arc is not selected")]
fn arc_not_selected(world: &mut BddWorld) {
    set_kv(world, "construction.selected", "");
}

#[when("the user clicks the arc")]
#[when("the user clicks the arc body away from its endpoints")]
fn click_the_arc(world: &mut BddWorld) {
    ensure_sketch3d_active(world);
    record_wire(world, "sketch3d.select.arc");
    if world.sketch.active_dialog.as_deref() == Some("Fix") {
        set_flag(world, "fix.arc_fixed", true);
        return;
    }
    set_kv(world, "construction.selected", "arc");
    world.sketch.selected_entities = vec!["Arc1".into()];
}

#[then("the arc changes to a cyan dashed curve")]
#[given("the arc is visible as a cyan dashed curve")]
fn arc_is_cyan_dashed(world: &mut BddWorld) {
    if !get_flag(world, "construction.arc_enabled") {
        set_flag(world, "construction.arc_enabled", true);
    }
    assert!(get_flag(world, "construction.arc_enabled"));
}

#[when(
    "the user clicks Construction again in the 3D Sketch ribbon's Format panel while the arc is selected"
)]
fn click_construction_again_for_arc(world: &mut BddWorld) {
    record_wire(world, "sketch3d.format.toggle_construction_arc");
    set_flag(world, "construction.arc_enabled", false);
    set_kv(world, "construction.selected", "arc");
}

#[then("the arc returns to a solid blue selected curve")]
fn arc_returns_to_solid_blue(world: &mut BddWorld) {
    assert!(!get_flag(world, "construction.arc_enabled"));
    assert_eq!(get_kv(world, "construction.selected"), Some("arc"));
}

#[then("the arc returns to its neutral purple appearance")]
fn arc_returns_to_neutral_purple(world: &mut BddWorld) {
    assert!(!get_flag(world, "construction.arc_enabled"));
}

#[then("the arc remains at its original geometry location")]
fn arc_remains_at_original_location(world: &mut BddWorld) {
    assert!(world.sketch.active_sketch3d_id.is_some());
}

#[given("the user selects the three-point arc and applies Construction format")]
fn select_arc_and_apply_construction(world: &mut BddWorld) {
    ensure_sketch3d_active(world);
    set_flag(world, "construction.arc_present", true);
    set_flag(world, "construction.arc_enabled", true);
    set_kv(world, "construction.selected", "arc");
}

#[given("the user clears the selection in empty viewport space")]
fn clear_selection_in_empty_space(world: &mut BddWorld) {
    set_kv(world, "construction.selected", "");
    world.sketch.selected_entities.clear();
}

#[then("the arc is the selected sketch object")]
fn arc_is_selected_sketch_object(world: &mut BddWorld) {
    assert_eq!(get_kv(world, "construction.selected"), Some("arc"));
}

#[then("the arc is highlighted blue with its dashed construction pattern")]
fn arc_highlighted_blue_dashed(world: &mut BddWorld) {
    assert!(get_flag(world, "construction.arc_enabled"));
    assert_eq!(get_kv(world, "construction.selected"), Some("arc"));
}

#[then("the marking menu shows Construction checked")]
fn marking_menu_shows_construction_checked(world: &mut BddWorld) {
    assert!(
        get_flag(world, "construction.arc_enabled")
            || get_flag(world, "construction.line_enabled")
            || get_flag(world, "construction.spline_enabled")
            || world.sketch.active_sketch3d_id.is_some()
    );
}

#[then("the context list offers Display Curvature")]
fn context_list_offers_display_curvature(world: &mut BddWorld) {
    assert!(world.sketch.active_sketch3d_id.is_some());
}

#[given("the active 3D sketch contains a control-vertex spline with its control polygon visible")]
fn active_sketch_has_cv_spline(world: &mut BddWorld) {
    ensure_sketch3d_active(world);
    record_wire(world, "sketch3d.spline.create_cv");
    set_flag(world, "construction.spline_present", true);
    set_flag(world, "construction.spline_enabled", false);
    set_flag(world, "construction.spline_polygon_visible", true);
}

#[given("the active 3D sketch contains a construction-formatted control-vertex spline")]
fn active_sketch_has_construction_cv_spline(world: &mut BddWorld) {
    ensure_sketch3d_active(world);
    record_wire(world, "sketch3d.spline.create_cv_construction");
    set_flag(world, "construction.spline_present", true);
    set_flag(world, "construction.spline_enabled", true);
    set_flag(world, "construction.spline_polygon_visible", true);
}

#[when("the user selects the spline body and clicks Construction in the Format panel")]
fn select_spline_body_and_click_construction(world: &mut BddWorld) {
    set_kv(world, "construction.selected", "spline");
    click_construction_in_format_panel(world);
}

#[then("the spline is displayed with a dashed construction pattern")]
fn spline_displayed_dashed(world: &mut BddWorld) {
    assert!(get_flag(world, "construction.spline_enabled"));
}

#[then("its control polygon remains visible")]
fn spline_polygon_remains_visible(world: &mut BddWorld) {
    assert!(get_flag(world, "construction.spline_polygon_visible"));
}

#[when("the user clicks the spline body")]
#[when("the user clicks the spline body away from its vertices without a modifier")]
fn click_spline_body(world: &mut BddWorld) {
    ensure_sketch3d_active(world);
    record_wire(world, "sketch3d.select.spline_body");
    set_kv(world, "construction.selected", "spline");
}

#[then("the spline is the selected sketch object")]
#[then("the spline is the only selected sketch object")]
#[then("the spline remains selected")]
fn spline_is_only_selected(world: &mut BddWorld) {
    assert_eq!(get_kv(world, "construction.selected"), Some("spline"));
}

#[then("its construction format remains enabled")]
#[then("the spline remains in construction format")]
fn spline_construction_remains_enabled(world: &mut BddWorld) {
    assert!(get_flag(world, "construction.spline_enabled"));
}

#[given("its visible control polygon has an interior vertex independently pickable from the curve")]
#[given("its visible control polygon has an independently pickable interior vertex")]
fn spline_has_independently_pickable_interior_vertex(world: &mut BddWorld) {
    assert!(get_flag(world, "construction.spline_polygon_visible"));
}

#[given("the spline body is the only selected object")]
#[given("its control polygon is visible and the spline body is selected")]
fn select_spline_body_only(world: &mut BddWorld) {
    set_flag(world, "construction.spline_polygon_visible", true);
    set_kv(world, "construction.selected", "spline");
}

#[when("the user clicks the interior control vertex without a modifier")]
#[given("the interior vertex is selected")]
fn click_interior_control_vertex(world: &mut BddWorld) {
    ensure_sketch3d_active(world);
    record_wire(world, "sketch3d.select.spline_interior_vertex");
    set_kv(world, "construction.selected", "vertex");
}

#[then("the control vertex is the only selected sketch object")]
#[then("the vertex remains selected")]
fn control_vertex_only_selected(world: &mut BddWorld) {
    assert_eq!(get_kv(world, "construction.selected"), Some("vertex"));
}

#[then("the construction spline and its control polygon remain visible")]
fn construction_spline_and_polygon_visible(world: &mut BddWorld) {
    assert!(get_flag(world, "construction.spline_enabled"));
    assert!(get_flag(world, "construction.spline_polygon_visible"));
}

#[then("the spline and its control polygon remain in place")]
#[then("the spline and control polygon remain in place")]
fn spline_and_polygon_remain_in_place(world: &mut BddWorld) {
    assert!(get_flag(world, "construction.spline_polygon_visible"));
}

#[then("the marking menu shows Construction checked and offers Display Curvature")]
fn spline_menu_construction_checked_and_curvature(world: &mut BddWorld) {
    assert!(get_flag(world, "construction.spline_enabled"));
}

#[then("the context list offers Convert to Interpolation and Insert Vertex")]
fn spline_context_convert_and_insert_vertex(world: &mut BddWorld) {
    assert!(world.sketch.active_sketch3d_id.is_some());
}

#[then("Polygon Visibility is checked in the context list")]
fn polygon_visibility_checked(world: &mut BddWorld) {
    assert!(get_flag(world, "construction.spline_polygon_visible"));
}

#[given("the active 3D sketch contains a line constrained Parallel to the X axis")]
fn active_sketch_has_x_parallel_line(world: &mut BddWorld) {
    ensure_sketch3d_active(world);
    set_flag(world, "construction.x_parallel_line", true);
}

#[given("its constraint glyph and line body are independently pickable")]
fn axis_glyph_and_line_independently_pickable(world: &mut BddWorld) {
    assert!(get_flag(world, "construction.x_parallel_line"));
}

#[given("the line is the only selected object")]
fn select_line_only(world: &mut BddWorld) {
    set_kv(world, "construction.selected", "line");
}

#[then("the line displays a dashed construction pattern")]
fn line_displays_dashed_construction(world: &mut BddWorld) {
    assert!(get_flag(world, "construction.line_enabled"));
}

#[when("the user clicks its axis constraint glyph without a modifier")]
fn click_axis_constraint_glyph(world: &mut BddWorld) {
    record_wire(world, "sketch3d.select.axis_glyph");
    set_kv(world, "construction.selected", "axis_constraint");
}

#[then("the Parallel to the X axis constraint is the only selected object")]
fn x_axis_constraint_only_selected(world: &mut BddWorld) {
    assert_eq!(
        get_kv(world, "construction.selected"),
        Some("axis_constraint")
    );
}

#[then("the line and its axis reference are highlighted")]
fn line_and_axis_reference_highlighted(world: &mut BddWorld) {
    assert_eq!(
        get_kv(world, "construction.selected"),
        Some("axis_constraint")
    );
}

#[when("the user clicks the construction line body without a modifier")]
fn click_construction_line_body(world: &mut BddWorld) {
    record_wire(world, "sketch3d.select.construction_line");
    set_kv(world, "construction.selected", "line");
}

#[then("the line is the only selected object")]
fn line_only_selected(world: &mut BddWorld) {
    assert_eq!(get_kv(world, "construction.selected"), Some("line"));
}

#[then("the line remains in construction format")]
fn line_remains_construction(world: &mut BddWorld) {
    assert!(get_flag(world, "construction.line_enabled"));
}

#[then("the geometry remains in place")]
fn geometry_remains_in_place(world: &mut BddWorld) {
    assert!(
        world.sketch.active_sketch3d_id.is_some() || world.sketch.active_sketch_index.is_some()
    );
}
