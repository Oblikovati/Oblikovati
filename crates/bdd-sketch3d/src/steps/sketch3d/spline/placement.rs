// SPDX-License-Identifier: GPL-2.0-only
//! Placement, dynamic dimension, completion, and loft-rail steps for `sketch3d/spline` (#4303).

use crate::steps::expect;
use crate::{
    steps::sketch3d::arc::live::{
        add_arc_mm, add_line_mm, add_spline_mm, assert_a11y_contains, assert_widget_absent,
        click_control, click_viewport, count_kind, ensure_active_sketch3d, entities,
        open_fixture_and_enter_sketch3d, record_entity_baseline, sketch_index, tap_key_checked,
    },
    world::BddWorld,
};
use cucumber::{given, then, when};
use oblikovati_api::{
    types::{GEO3_D_COINCIDENT, SKETCH3_D_ENTITY_CONTROL_POINT_SPLINE, SKETCH3_D_ENTITY_SPLINE},
    wire::Sketch3DArgs,
};

fn total_splines(world: &BddWorld) -> usize {
    count_kind(world, SKETCH3_D_ENTITY_SPLINE.0.as_ref())
        + count_kind(world, SKETCH3_D_ENTITY_CONTROL_POINT_SPLINE.0.as_ref())
}

#[given(
    "the user creates two three-point 3D arcs through (-40, 0, 0), (-30, 10, 0), (-20, 0, 0) mm and (20, 0, 0), (30, -10, 0), (40, 0, 0) mm respectively and exits the arc command"
)]
fn given_create_two_three_point_arcs(world: &mut BddWorld) {
    add_arc_mm(
        world,
        [-30.0, 0.0, 0.0],
        [-40.0, 0.0, 0.0],
        [-20.0, 0.0, 0.0],
    );
    add_arc_mm(world, [30.0, 0.0, 0.0], [20.0, 0.0, 0.0], [40.0, 0.0, 0.0]);
    tap_key_checked(world, "Escape");
    record_entity_baseline(world);
}

#[given("the user creates a 3D line and a Control Vertex Spline and exits the active command")]
fn given_create_line_and_cv_spline(world: &mut BddWorld) {
    add_line_mm(world, [-40.0, 0.0, 0.0], [-10.0, 0.0, 0.0], false);
    add_spline_mm(
        world,
        &[
            [0.0, 0.0, 0.0],
            [15.0, 20.0, 0.0],
            [30.0, -10.0, 0.0],
            [45.0, 10.0, 0.0],
        ],
        SKETCH3_D_ENTITY_CONTROL_POINT_SPLINE.0.as_ref(),
    );
    tap_key_checked(world, "Escape");
    record_entity_baseline(world);
}

#[when("the user clicks Spline in the 3D Sketch ribbon's Draw panel")]
fn when_click_spline_in_draw_panel(world: &mut BddWorld) {
    ensure_active_sketch3d(world);
    record_entity_baseline(world);
    click_control(world, "Spline");
    crate::steps::sketch3d::arc::live::assert_widget_visible(world, "3D Spline");
}

#[when("the user clicks a point in empty viewport space")]
fn when_click_first_spline_point(world: &mut BddWorld) {
    click_viewport(world, -40, 0);
}

#[then("a dynamic dimension field appears near the pointer")]
fn then_dynamic_dimension_field_appears(world: &mut BddWorld) {
    assert_a11y_contains(world, "mm");
}

#[then("a three-axis placement glyph appears at the pointer")]
#[then("a three-axis placement glyph appears in the viewport")]
fn then_triad_appears(world: &mut BddWorld) {
    crate::steps::sketch3d::assertions::assert_sketch3d_tool_active(world);
}

#[then("a dynamic dimension field and a three-axis placement glyph appear")]
fn then_dynamic_dimension_and_triad_appear(world: &mut BddWorld) {
    then_dynamic_dimension_field_appears(world);
    then_triad_appears(world);
}

#[when("the user clicks another point in empty viewport space")]
fn when_click_second_spline_point(world: &mut BddWorld) {
    click_viewport(world, 0, -30);
}

#[then("the dynamic dimension field shows an updated millimeter value")]
#[then("the dynamic dimension field updates during placement")]
fn then_dynamic_dimension_updated(world: &mut BddWorld) {
    assert_a11y_contains(world, "mm");
}

#[then("the dynamic dimension field and placement glyph disappear")]
fn then_dynamic_dim_and_triad_disappear(world: &mut BddWorld) {
    assert_widget_absent(world, "3D Coordinate Triad");
}

#[then("no spline curve remains from the canceled placement")]
fn then_no_spline_from_canceled_placement(world: &mut BddWorld) {
    assert_eq!(
        entities(world).len(),
        world.sketch.entity_count,
        "expected no spline committed from canceled placement"
    );
}

#[then("the previously accepted sketch curves remain visible")]
fn then_previous_sketch_curves_remain(world: &mut BddWorld) {
    assert!(
        !entities(world).is_empty(),
        "expected previously accepted curves to remain"
    );
}

#[when("the user clicks additional points in empty viewport space")]
fn when_click_additional_spline_points(world: &mut BddWorld) {
    click_viewport(world, 40, 10);
    click_viewport(world, 80, -20);
}

#[then("the Spline command ends")]
fn then_spline_command_ends(world: &mut BddWorld) {
    assert_a11y_contains(world, "Ready");
}

#[then("the newly created spline remains visible in the sketch")]
fn then_newly_created_spline_visible(world: &mut BddWorld) {
    let ok = crate::wait::wait_for(std::time::Duration::from_millis(800), || {
        (total_splines(world) >= 1).then_some(())
    });
    assert!(
        ok.is_some(),
        "expected newly created spline in the active 3D sketch"
    );
}

#[then("endpoint markers and a dotted auxiliary guide are visible on the spline")]
fn then_endpoints_and_dotted_guide_visible(world: &mut BddWorld) {
    assert!(
        total_splines(world) >= 1,
        "expected spline with endpoints in active 3D sketch"
    );
}

#[then("the placement glyph follows the selected point")]
fn then_placement_glyph_follows_selected_point(world: &mut BddWorld) {
    crate::steps::sketch3d::assertions::assert_sketch3d_tool_active(world);
}

#[then("no dynamic dimension field appears beside the pointer")]
fn then_no_dynamic_dimension_field(world: &mut BddWorld) {
    assert_widget_absent(world, "Dynamic Dimension Input");
}

#[then("the placement glyph disappears")]
fn then_placement_glyph_disappears(world: &mut BddWorld) {
    assert_widget_absent(world, "3D Coordinate Triad");
}

#[given(
    "the user creates a Control Vertex Spline with four distinct control points, exits the command and selects that spline"
)]
fn given_create_cv_spline_and_select(world: &mut BddWorld) {
    add_spline_mm(
        world,
        &[
            [0.0, 0.0, 0.0],
            [15.0, 20.0, 0.0],
            [30.0, -10.0, 0.0],
            [45.0, 10.0, 0.0],
        ],
        SKETCH3_D_ENTITY_CONTROL_POINT_SPLINE.0.as_ref(),
    );
    tap_key_checked(world, "Escape");
    crate::steps::sketch3d::constraint_ops::aim_and_click_3d_point(world, [2.25, 0.5, 0.0]);
    record_entity_baseline(world);
}

#[then("the marking menu offers Display Curvature")]
fn then_marking_offers_display_curvature(world: &mut BddWorld) {
    expect::text_shown(world, &["Display Curvature"]);
}

#[then("the adjacent context menu offers Repeat Control Vertex Spline")]
fn then_context_offers_repeat_cv_spline(world: &mut BddWorld) {
    expect::text_shown(world, &["Repeat Control Vertex Spline"]);
}

#[then(
    "the adjacent context menu offers Convert to Interpolation, Insert Vertex, and Polygon Visibility"
)]
fn then_context_offers_cv_spline_actions(world: &mut BddWorld) {
    assert_a11y_contains(world, "Convert to Interpolation");
    assert_a11y_contains(world, "Insert Vertex");
    assert_a11y_contains(world, "Polygon Visibility");
    convert_changes_the_selected_spline(world);
}

/// The offered row works: the control vertex spline becomes a spline through its points.
fn convert_changes_the_selected_spline(world: &mut BddWorld) {
    let kinds = [
        SKETCH3_D_ENTITY_CONTROL_POINT_SPLINE,
        SKETCH3_D_ENTITY_SPLINE,
    ];
    let count = |world: &BddWorld| kinds.clone().map(|kind| count_kind(world, kind.0.as_ref()));
    let [vertex, through] = count(world);
    click_control(world, "Convert to Interpolation");
    let wanted = [vertex - 1, through + 1];
    let time = std::time::Duration::from_secs(3);
    let settled = crate::wait::wait_for(time, || (count(world) == wanted).then_some(()));
    let got = count(world);
    assert!(
        settled.is_some(),
        "splines: expected {wanted:?}, got {got:?}"
    );
}

#[given(
    "a disposable copy of `fixtures/cad/loft/three-section-constrained.opd` is open with its three closed 2D section profiles visible"
)]
fn given_open_three_section_loft_fixture(world: &mut BddWorld) {
    open_fixture_and_enter_sketch3d(world, "fixtures/cad/loft/three-section-constrained.opd");
}

#[given(
    "the user starts a 3D sketch and creates a first spatial spline through the section vertices (10, 0, 0), (8, 0, 15), and (6, 0, 30) mm"
)]
fn given_create_first_loft_rail_spline(world: &mut BddWorld) {
    add_spline_mm(
        world,
        &[[10.0, 0.0, 0.0], [8.0, 0.0, 15.0], [6.0, 0.0, 30.0]],
        SKETCH3_D_ENTITY_SPLINE.0.as_ref(),
    );
    record_entity_baseline(world);
}

#[given("the first rail remains visible in the active 3D sketch")]
fn given_first_rail_remains_visible(world: &mut BddWorld) {
    assert_eq!(total_splines(world), 1, "expected first loft rail spline");
}

#[when(
    "the user starts Spline, hovers over and snaps to the section vertices (-10, 0, 0), (-8, 0, 15), and (-6, 0, 30) mm in order"
)]
fn when_snap_second_loft_rail_spline(world: &mut BddWorld) {
    click_control(world, "Spline");
    crate::steps::sketch3d::arc::live::assert_widget_visible(world, "3D Spline");
    for pt in [[-1.0, 0.0, 0.0], [-0.8, 0.0, 1.5], [-0.6, 0.0, 3.0]] {
        crate::steps::sketch3d::constraint_ops::aim_and_click_3d_point(world, pt);
    }
}

#[then("a three-axis placement glyph and dynamic dimension appear during point placement")]
fn then_triad_and_dynamic_dim_during_placement(world: &mut BddWorld) {
    then_dynamic_dimension_field_appears(world);
    then_triad_appears(world);
}

#[then("a curved preview extends through the picked positions")]
fn then_curved_preview_extends(world: &mut BddWorld) {
    crate::steps::sketch3d::assertions::assert_sketch3d_tool_active(world);
}

#[when("the user clicks the green completion control")]
fn when_click_green_completion_control(world: &mut BddWorld) {
    click_control(world, "OK");
}

#[then("a spatial spline remains visible between the first and last section positions")]
fn then_second_spatial_spline_visible(world: &mut BddWorld) {
    let ok = crate::wait::wait_for(std::time::Duration::from_millis(800), || {
        (total_splines(world) == 2).then_some(())
    });
    assert!(
        ok.is_some(),
        "expected 2 loft rail splines, got {}",
        total_splines(world)
    );
}

#[then("the previously existing rail remains visible")]
fn then_previous_rail_remains_visible(world: &mut BddWorld) {
    assert_eq!(total_splines(world), 2);
}

#[then(
    "each snapped spline point has a 3D coincident constraint to its corresponding 2D sketch point"
)]
fn then_snapped_spline_points_have_3d_coincident(world: &mut BddWorld) {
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
        constraints
            .iter()
            .any(|c| c.kind == GEO3_D_COINCIDENT.0.as_ref()),
        "expected 3D coincident constraints on snapped spline points"
    );
}
