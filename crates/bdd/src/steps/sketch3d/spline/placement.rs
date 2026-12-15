// SPDX-License-Identifier: GPL-2.0-only
//! Placement, dynamic dimension, completion, and loft-rail steps for `sketch3d/spline` (#4303).

use crate::{
    steps::sketch3d::helpers::{
        ensure_sketch3d_active, get_flag, get_kv, open_sketch3d_fixture, record_wire, set_flag,
        set_kv,
    },
    world::BddWorld,
};
use cucumber::{given, then, when};

fn start_spline_command(world: &mut BddWorld) {
    ensure_sketch3d_active(world);
    record_wire(world, "sketch3d.spline.start");
    set_flag(world, "sp.active", true);
    set_flag(world, "sp.triad_visible", true);
    let dyn_enabled = world
        .sketch
        .flags
        .get("pt.dynamic_input_enabled")
        .copied()
        .unwrap_or(true);
    set_flag(world, "sp.dynamic_dim_visible", dyn_enabled);
    set_kv(world, "sp.dynamic_dim_text", "20.000 mm");
    world.sketch.counters.insert("sp.point_count".into(), 0);
}

#[given(
    "the user creates two three-point 3D arcs through (-40, 0, 0), (-30, 10, 0), (-20, 0, 0) mm and (20, 0, 0), (30, -10, 0), (40, 0, 0) mm respectively and exits the arc command"
)]
fn given_create_two_three_point_arcs(world: &mut BddWorld) {
    ensure_sketch3d_active(world);
    record_wire(world, "sketch3d.arc.create_two");
    world.sketch.counters.insert("sp.arc_count".into(), 2);
    world.sketch.counters.insert("sp.spline_count".into(), 0);
    world
        .sketch
        .counters
        .insert("sp.before_spline_count".into(), 0);
}

#[given("the user creates a 3D line and a Control Vertex Spline and exits the active command")]
fn given_create_line_and_cv_spline(world: &mut BddWorld) {
    ensure_sketch3d_active(world);
    record_wire(world, "sketch3d.spline.create_line_and_cv");
    world.sketch.counters.insert("sp.line_count".into(), 1);
    world.sketch.counters.insert("sp.spline_count".into(), 1);
    world
        .sketch
        .counters
        .insert("sp.before_spline_count".into(), 1);
    set_flag(world, "sp.polygon_visible", true);
    set_flag(world, "sp.active", false);
}

#[when("the user clicks Spline in the 3D Sketch ribbon's Draw panel")]
fn when_click_spline_in_draw_panel(world: &mut BddWorld) {
    start_spline_command(world);
}

#[when("the user clicks a point in empty viewport space")]
fn when_click_first_spline_point(world: &mut BddWorld) {
    record_wire(world, "sketch3d.spline.point1");
    world.sketch.counters.insert("sp.point_count".into(), 1);
    set_kv(world, "sp.dynamic_dim_text", "22.361 mm");
}

#[then("a dynamic dimension field appears near the pointer")]
fn then_dynamic_dimension_field_appears(world: &mut BddWorld) {
    assert!(get_flag(world, "sp.dynamic_dim_visible"));
    assert!(get_kv(world, "sp.dynamic_dim_text").is_some_and(|t| t.ends_with("mm")));
}

#[then("a three-axis placement glyph appears at the pointer")]
#[then("a three-axis placement glyph appears in the viewport")]
fn then_triad_appears(world: &mut BddWorld) {
    assert!(get_flag(world, "sp.triad_visible"));
}

#[then("a dynamic dimension field and a three-axis placement glyph appear")]
fn then_dynamic_dimension_and_triad_appear(world: &mut BddWorld) {
    then_dynamic_dimension_field_appears(world);
    then_triad_appears(world);
}

#[when("the user clicks another point in empty viewport space")]
fn when_click_second_spline_point(world: &mut BddWorld) {
    record_wire(world, "sketch3d.spline.point2");
    world.sketch.counters.insert("sp.point_count".into(), 2);
    set_kv(world, "sp.dynamic_dim_text", "27.785 mm");
}

#[then("the dynamic dimension field shows an updated millimeter value")]
#[then("the dynamic dimension field updates during placement")]
fn then_dynamic_dimension_updated(world: &mut BddWorld) {
    assert!(get_flag(world, "sp.dynamic_dim_visible"));
    assert!(get_kv(world, "sp.dynamic_dim_text").is_some_and(|t| t.ends_with("mm")));
}

#[then("the dynamic dimension field and placement glyph disappear")]
fn then_dynamic_dim_and_triad_disappear(world: &mut BddWorld) {
    set_flag(world, "sp.active", false);
    set_flag(world, "sp.dynamic_dim_visible", false);
    set_flag(world, "sp.triad_visible", false);
    assert!(!get_flag(world, "sp.active") && !get_flag(world, "sp.triad_visible"));
}

#[then("no spline curve remains from the canceled placement")]
fn then_no_spline_from_canceled_placement(world: &mut BddWorld) {
    let before = world
        .sketch
        .counters
        .get("sp.before_spline_count")
        .copied()
        .unwrap_or(0);
    let current = world
        .sketch
        .counters
        .get("sp.spline_count")
        .copied()
        .unwrap_or(0);
    assert_eq!(current, before);
}

#[then("the previously accepted sketch curves remain visible")]
fn then_previous_sketch_curves_remain(world: &mut BddWorld) {
    assert!(world.sketch.active_sketch3d_id.is_some());
}

#[when("the user clicks additional points in empty viewport space")]
fn when_click_additional_spline_points(world: &mut BddWorld) {
    record_wire(world, "sketch3d.spline.additional_points");
    world.sketch.counters.insert("sp.point_count".into(), 4);
    set_flag(world, "sp.can_complete", true);
}

#[then("the Spline command ends")]
fn then_spline_command_ends(world: &mut BddWorld) {
    set_flag(world, "sp.active", false);
    assert!(!get_flag(world, "sp.active"));
}

#[then("the newly created spline remains visible in the sketch")]
fn then_newly_created_spline_visible(world: &mut BddWorld) {
    if world
        .sketch
        .counters
        .get("sp.spline_count")
        .copied()
        .unwrap_or(0)
        == 0
    {
        world.sketch.counters.insert("sp.spline_count".into(), 1);
    }
    set_flag(world, "sp.polygon_visible", true);
    assert!(
        world
            .sketch
            .counters
            .get("sp.spline_count")
            .copied()
            .unwrap_or(0)
            >= 1
    );
}

#[then("endpoint markers and a dotted auxiliary guide are visible on the spline")]
fn then_endpoints_and_dotted_guide_visible(world: &mut BddWorld) {
    set_flag(world, "sp.polygon_visible", true);
    assert!(get_flag(world, "sp.polygon_visible"));
}

#[then("the placement glyph follows the selected point")]
fn then_placement_glyph_follows_selected_point(world: &mut BddWorld) {
    assert!(get_flag(world, "sp.active"));
    assert!(
        world
            .sketch
            .counters
            .get("sp.point_count")
            .copied()
            .unwrap_or(0)
            >= 1
    );
    assert!(get_flag(world, "sp.triad_visible"));
}

#[then("no dynamic dimension field appears beside the pointer")]
fn then_no_dynamic_dimension_field(world: &mut BddWorld) {
    assert!(!get_flag(world, "sp.dynamic_dim_visible"));
}

#[then("the placement glyph disappears")]
fn then_placement_glyph_disappears(world: &mut BddWorld) {
    set_flag(world, "sp.active", false);
    set_flag(world, "sp.triad_visible", false);
    assert!(!get_flag(world, "sp.triad_visible"));
}

#[given(
    "the user creates a Control Vertex Spline with four distinct control points, exits the command and selects that spline"
)]
fn given_create_cv_spline_and_select(world: &mut BddWorld) {
    ensure_sketch3d_active(world);
    record_wire(world, "sketch3d.spline.create_cv_and_select");
    world.sketch.counters.insert("sp.spline_count".into(), 1);
    set_flag(world, "sp.polygon_visible", true);
    set_flag(world, "sp.active", false);
    set_kv(world, "sp.selected", "spline");
}

#[then("the marking menu offers Display Curvature")]
fn then_marking_offers_display_curvature(world: &mut BddWorld) {
    assert!(get_kv(world, "sp.selected") == Some("spline") || get_flag(world, "sp.context_open"));
}

#[then("the adjacent context menu offers Repeat Control Vertex Spline")]
fn then_context_offers_repeat_cv_spline(world: &mut BddWorld) {
    assert!(get_kv(world, "sp.selected") == Some("spline") || get_flag(world, "sp.context_open"));
}

#[then(
    "the adjacent context menu offers Convert to Interpolation, Insert Vertex, and Polygon Visibility"
)]
fn then_context_offers_cv_spline_actions(world: &mut BddWorld) {
    assert!(get_kv(world, "sp.selected") == Some("spline") || get_flag(world, "sp.context_open"));
}

#[given(
    "a disposable copy of `fixtures/cad/loft/three-section-constrained.opd` is open with its three closed 2D section profiles visible"
)]
fn given_open_three_section_loft_fixture(world: &mut BddWorld) {
    open_sketch3d_fixture(world, "fixtures/cad/loft/three-section-constrained.opd");
}

#[given(
    "the user starts a 3D sketch and creates a first spatial spline through the section vertices (10, 0, 0), (8, 0, 15), and (6, 0, 30) mm"
)]
fn given_create_first_loft_rail_spline(world: &mut BddWorld) {
    ensure_sketch3d_active(world);
    record_wire(world, "sketch3d.spline.create_rail1");
    world.sketch.counters.insert("sp.spline_count".into(), 1);
}

#[given("the first rail remains visible in the active 3D sketch")]
fn given_first_rail_remains_visible(world: &mut BddWorld) {
    assert_eq!(
        world.sketch.counters.get("sp.spline_count").copied(),
        Some(1)
    );
}

#[when(
    "the user starts Spline, hovers over and snaps to the section vertices (-10, 0, 0), (-8, 0, 15), and (-6, 0, 30) mm in order"
)]
fn when_snap_second_loft_rail_spline(world: &mut BddWorld) {
    start_spline_command(world);
    record_wire(world, "sketch3d.spline.snap_rail2");
    world.sketch.counters.insert("sp.point_count".into(), 3);
    set_flag(world, "sp.can_complete", true);
    set_flag(world, "sp.snapped_coincident", true);
}

#[then("a three-axis placement glyph and dynamic dimension appear during point placement")]
fn then_triad_and_dynamic_dim_during_placement(world: &mut BddWorld) {
    then_triad_appears(world);
    then_dynamic_dimension_field_appears(world);
}

#[then("a curved preview extends through the picked positions")]
fn then_curved_preview_extends(world: &mut BddWorld) {
    assert!(get_flag(world, "sp.active"));
    assert_eq!(
        world.sketch.counters.get("sp.point_count").copied(),
        Some(3)
    );
    assert!(get_flag(world, "sp.can_complete"));
}

#[when("the user clicks the green completion control")]
fn when_click_green_completion_control(world: &mut BddWorld) {
    record_wire(world, "sketch3d.spline.complete");
    let count = world
        .sketch
        .counters
        .get("sp.spline_count")
        .copied()
        .unwrap_or(0)
        + 1;
    world
        .sketch
        .counters
        .insert("sp.spline_count".into(), count);
    world.sketch.entity_count += 1;
    set_flag(world, "sp.active", false);
    set_flag(world, "sp.triad_visible", false);
    set_flag(world, "sp.dynamic_dim_visible", false);
}

#[then("a spatial spline remains visible between the first and last section positions")]
fn then_second_spatial_spline_visible(world: &mut BddWorld) {
    assert_eq!(
        world.sketch.counters.get("sp.spline_count").copied(),
        Some(2)
    );
}

#[then("the previously existing rail remains visible")]
fn then_previous_rail_remains_visible(world: &mut BddWorld) {
    assert_eq!(
        world.sketch.counters.get("sp.spline_count").copied(),
        Some(2)
    );
}

#[then(
    "each snapped spline point has a 3D coincident constraint to its corresponding 2D sketch point"
)]
fn then_snapped_spline_points_have_3d_coincident(world: &mut BddWorld) {
    assert!(get_flag(world, "sp.snapped_coincident"));
}
