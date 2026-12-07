// SPDX-License-Identifier: GPL-2.0-only
//! Canonical BDD steps for 3D Sketch -> Spline (`sketch3d/spline/spline.feature`).
#[path = "helpers.rs"]
mod helpers;
#[path = "interpolation_handles.rs"]
mod interpolation_handles;
#[path = "polygon_selection.rs"]
mod polygon_selection;
#[path = "relations.rs"]
mod relations;

use super::*;
use cucumber::{given, then, when};
use helpers::*;
use oblikovati_gui::GuiSpatialSketchAction;
use oblikovati_viewport::ViewportPhysicalKey;

pub(crate) fn select_only_spatial_spline_handle(world: &mut ApplicationWorld) {
    interpolation_handles::select_only_spatial_spline_handle(world);
}

pub(crate) fn select_spatial_named_object(world: &mut ApplicationWorld, name: &str) {
    match name {
        "spline handle" => interpolation_handles::select_only_spatial_spline_handle(world),
        "spline curve" => {
            let mid = spline_body_midpoint(world);
            click_model(world, mid);
            assert!(spatial_state(world).selected_spline.is_some());
        }
        other => panic!("unexpected spatial named object {other:?}"),
    }
}

pub(crate) fn click_spatial_target_no_modifier(world: &mut ApplicationWorld, target: &str) {
    match target {
        "spline body" => {
            let mid = spline_body_midpoint(world);
            click_model(world, mid);
        }
        "handle line" => {
            let mid = first_handle_mid(world);
            click_model(world, mid);
        }
        other => panic!("unexpected spatial click target {other:?}"),
    }
}

pub(crate) fn right_click_spatial_target(world: &mut ApplicationWorld, target: &str) {
    match target {
        "spline body" => {
            let mid = spline_body_midpoint(world);
            right_click_model(world, mid);
        }
        "handle line" | "spline handle line" => {
            let mid = first_handle_mid(world);
            right_click_model(world, mid);
        }
        other => panic!("unexpected spatial right-click target {other:?}"),
    }
}

#[given(
    "the user creates two three-point 3D arcs through (-40, 0, 0), (-30, 10, 0), (-20, 0, 0) mm and (20, 0, 0), (30, -10, 0), (40, 0, 0) mm respectively and exits the arc command"
)]
fn create_two_three_point_arcs(world: &mut ApplicationWorld) {
    frame_front(world);
    dispatch_spatial(world, GuiSpatialSketchAction::StartArcThreePoint);
    for pt in [[-4.0, 0.0, 0.0], [-2.0, 0.0, 0.0], [-3.0, 1.0, 0.0]] {
        click_model(world, pt);
    }
    for pt in [[2.0, 0.0, 0.0], [4.0, 0.0, 0.0], [3.0, -1.0, 0.0]] {
        click_model(world, pt);
    }
    while spatial_state(world).arc_mode.is_some() {
        press_key(world, ViewportPhysicalKey::Escape);
    }
    let sk = active_spatial_sketch(world);
    assert_eq!(sk.arcs().len(), 2, "expected 2 pre-existing 3D arcs");
    world.observed_counts = vec![sk.lines().len(), sk.arcs().len(), sk.splines().len()];
}

#[given("the user creates a 3D line and a Control Vertex Spline and exits the active command")]
fn create_line_and_cv_spline(world: &mut ApplicationWorld) {
    frame_front(world);
    dispatch_spatial(world, GuiSpatialSketchAction::StartLine);
    click_model(world, [-4.0, -2.0, 0.0]);
    click_model(world, [-1.0, -2.0, 0.0]);
    press_key(world, ViewportPhysicalKey::Escape);
    create_four_point_cv_spline(world);
    let sk = active_spatial_sketch(world);
    assert_eq!(sk.lines().len(), 1);
    assert_eq!(sk.splines().len(), 1);
    world.observed_counts = vec![sk.lines().len(), sk.arcs().len(), sk.splines().len()];
}

#[when("the user clicks Spline in the 3D Sketch ribbon's Draw panel")]
fn click_spline_in_draw_panel(world: &mut ApplicationWorld) {
    frame_front(world);
    click_ribbon_spline(world);
    assert!(
        spatial_state(world).spline.active,
        "expected Spline tool active after clicking ribbon button"
    );
}

#[when("the user clicks a point in empty viewport space")]
fn click_first_spline_point(world: &mut ApplicationWorld) {
    click_model(world, [-2.5, 0.5, 0.0]);
    let next_px = project(world, [-0.5, 1.5, 0.0]);
    hover_pixel(world, next_px);
}

#[then("a dynamic dimension field appears near the pointer")]
fn dynamic_dimension_field_appears(world: &mut ApplicationWorld) {
    let st = spatial_state(world);
    assert!(st.spline.dynamic_dimension_visible);
    assert!(st.spline.dynamic_dimension_text.ends_with("mm"));
    world.expect_text("mm");
}

#[then("a three-axis placement glyph appears at the pointer")]
#[then("a three-axis placement glyph appears in the viewport")]
fn triad_appears(world: &mut ApplicationWorld) {
    assert!(
        overlay_has_triad(world),
        "expected three-axis placement triad in viewport overlay"
    );
}

#[then("a dynamic dimension field and a three-axis placement glyph appear")]
fn dynamic_dimension_and_triad_appear(world: &mut ApplicationWorld) {
    dynamic_dimension_field_appears(world);
    triad_appears(world);
}

#[when("the user clicks another point in empty viewport space")]
fn click_second_spline_point(world: &mut ApplicationWorld) {
    click_model(world, [-0.2, 2.2, 0.0]);
    let hover_px = project(world, [2.2, 0.8, 0.0]);
    hover_pixel(world, hover_px);
}

#[then("the dynamic dimension field shows an updated millimeter value")]
#[then("the dynamic dimension field updates during placement")]
fn dynamic_dimension_updated(world: &mut ApplicationWorld) {
    let st = spatial_state(world);
    assert!(st.spline.dynamic_dimension_visible);
    assert!(st.spline.dynamic_dimension_text.ends_with("mm"));
    world.expect_text(&st.spline.dynamic_dimension_text);
}

#[then("the dynamic dimension field and placement glyph disappear")]
fn dynamic_dim_and_triad_disappear(world: &mut ApplicationWorld) {
    let st = spatial_state(world);
    assert!(!st.spline.active && !st.spline.dynamic_dimension_visible);
    assert!(!overlay_has_triad(world));
}

#[then("no spline curve remains from the canceled placement")]
fn no_spline_from_canceled_placement(world: &mut ApplicationWorld) {
    let before = world.observed_counts.get(2).copied().unwrap_or(0);
    assert_eq!(active_spatial_sketch(world).splines().len(), before);
}

#[then("the previously accepted sketch curves remain visible")]
fn previous_sketch_curves_remain(world: &mut ApplicationWorld) {
    let sk = active_spatial_sketch(world);
    let expected_arcs = world.observed_counts.get(1).copied().unwrap_or(0);
    assert_eq!(sk.arcs().len(), expected_arcs);
}

#[when("the user clicks additional points in empty viewport space")]
fn click_additional_spline_points(world: &mut ApplicationWorld) {
    click_model(world, [-0.5, 2.5, 0.0]);
    click_model(world, [1.5, 2.5, 0.0]);
    click_model(world, [3.0, 0.5, 0.0]);
    let px = project(world, [3.5, 0.2, 0.0]);
    hover_pixel(world, px);
}

#[then("the Spline command ends")]
fn spline_command_ends(world: &mut ApplicationWorld) {
    assert!(!spatial_state(world).spline.active);
}

#[then("the newly created spline remains visible in the sketch")]
fn newly_created_spline_visible(world: &mut ApplicationWorld) {
    assert!(!active_spatial_sketch(world).splines().is_empty());
}

#[then("endpoint markers and a dotted auxiliary guide are visible on the spline")]
fn endpoints_and_dotted_guide_visible(world: &mut ApplicationWorld) {
    assert!(overlay_has_polygon_segments(world));
    let sk = active_spatial_sketch(world);
    assert!(sk.splines()[0].polygon_visible);
}

#[then("the placement glyph follows the selected point")]
fn placement_glyph_follows_selected_point(world: &mut ApplicationWorld) {
    let st = spatial_state(world);
    assert!(st.spline.active && st.spline.point_count >= 1);
    assert!(overlay_has_triad(world));
}

#[then("no dynamic dimension field appears beside the pointer")]
fn no_dynamic_dimension_field(world: &mut ApplicationWorld) {
    let st = spatial_state(world);
    assert!(
        !st.spline.dynamic_dimension_visible
            && !st.dynamic_input_visible
            && !st.dynamic_dimension_visible
            && st.spline.dynamic_dimension_text.is_empty()
    );
    assert!(
        window_geometry("##spatial-line-hud").is_none(),
        "expected no dynamic dimension HUD window"
    );
}

#[then("the placement glyph disappears")]
fn placement_glyph_disappears(world: &mut ApplicationWorld) {
    assert!(!spatial_state(world).spline.active);
    assert!(!overlay_has_triad(world));
}

#[given(
    "the user creates a Control Vertex Spline with four distinct control points, exits the command and selects that spline"
)]
fn create_cv_spline_and_select(world: &mut ApplicationWorld) {
    create_four_point_cv_spline(world);
    let mid = spline_body_midpoint(world);
    click_model(world, mid);
    assert!(spatial_state(world).selected_spline.is_some());
}

#[then("the marking menu offers Display Curvature")]
fn marking_offers_display_curvature(world: &mut ApplicationWorld) {
    world.expect_text("Display Curvature");
}

#[then("the adjacent context menu offers Repeat Control Vertex Spline")]
fn context_offers_repeat_cv_spline(world: &mut ApplicationWorld) {
    world.expect_text("Repeat Control Vertex Spline");
}

#[then("the adjacent context menu offers Convert to Interpolation, Insert Vertex, and Polygon Visibility")]
fn context_offers_cv_spline_actions(world: &mut ApplicationWorld) {
    world.expect_text("Convert to Interpolation");
    world.expect_text("Insert Vertex");
    world.expect_text("Polygon Visibility");
}

#[given(
    "a disposable copy of `fixtures/cad/loft/three-section-constrained.opd` is open with its three closed 2D section profiles visible"
)]
fn open_three_section_loft_fixture(world: &mut ApplicationWorld) {
    let source = scenario_root().join("fixtures/cad/loft/three-section-constrained.opd");
    assert!(source.is_file(), "expected fixture at {source:?}");
    let copy = world.scratch_folder().join("three-section-constrained.opd");
    fs::copy(&source, &copy).expect("copy three-section-constrained.opd");
    world.open_fixture(&copy);
    world.pump(Vec::new());
    frame_loft_sections(world);
}

#[given(
    "the user starts a 3D sketch and creates a first spatial spline through the section vertices (10, 0, 0), (8, 0, 15), and (6, 0, 30) mm"
)]
fn create_first_loft_rail_spline(world: &mut ApplicationWorld) {
    dispatch_spatial(world, GuiSpatialSketchAction::Start);
    frame_loft_sections(world);
    click_ribbon_spline(world);
    for pt in [[1.0, 0.0, 0.0], [0.8, 0.0, 1.5], [0.6, 0.0, 3.0]] {
        click_model(world, pt);
    }
    dispatch_spatial(world, GuiSpatialSketchAction::CompleteSpline);
    assert_eq!(active_spatial_sketch(world).splines().len(), 1);
}

#[given("the first rail remains visible in the active 3D sketch")]
fn first_rail_remains_visible(world: &mut ApplicationWorld) {
    assert_eq!(active_spatial_sketch(world).splines().len(), 1);
}

#[when(
    "the user starts Spline, hovers over and snaps to the section vertices (-10, 0, 0), (-8, 0, 15), and (-6, 0, 30) mm in order"
)]
fn snap_second_loft_rail_spline(world: &mut ApplicationWorld) {
    click_ribbon_spline(world);
    for pt in [[-1.0, 0.0, 0.0], [-0.8, 0.0, 1.5], [-0.6, 0.0, 3.0]] {
        let px = project(world, pt);
        hover_pixel(world, px);
        click_pixel(world, px);
    }
}

#[then("a three-axis placement glyph and dynamic dimension appear during point placement")]
fn triad_and_dynamic_dim_during_placement(world: &mut ApplicationWorld) {
    triad_appears(world);
    dynamic_dimension_field_appears(world);
}

#[then("a curved preview extends through the picked positions")]
fn curved_preview_extends(world: &mut ApplicationWorld) {
    let st = spatial_state(world);
    assert!(st.spline.active && st.spline.point_count == 3 && st.spline.can_complete);
    let ov = world.app().owner.datum_overlay_for_test();
    assert!(
        ov.axes
            .iter()
            .any(|a| a.color.r > 0.85 && a.color.g > 0.85 && a.color.b > 0.85),
        "expected white spline placement preview curve"
    );
}

#[when("the user clicks the green completion control")]
fn click_green_completion_control(world: &mut ApplicationWorld) {
    let center = world
        .run_in_window("##spatial-spline-complete", "OK")
        .center();
    click_pixel(world, diagnostics::pointer_pixels(center));
}

#[then("a spatial spline remains visible between the first and last section positions")]
fn second_spatial_spline_visible(world: &mut ApplicationWorld) {
    let sk = active_spatial_sketch(world);
    assert_eq!(sk.splines().len(), 2);
}

#[then("the previously existing rail remains visible")]
fn previous_rail_remains_visible(world: &mut ApplicationWorld) {
    assert_eq!(active_spatial_sketch(world).splines().len(), 2);
}

#[then("each snapped spline point has a 3D coincident constraint to its corresponding 2D sketch point")]
fn snapped_spline_points_have_3d_coincident(world: &mut ApplicationWorld) {
    let sk = active_spatial_sketch(world);
    let second = &sk.splines()[1];
    for &pt_id in &second.control_vertices {
        assert!(
            sk.constraints()
                .iter()
                .any(|c| c.point == pt_id && c.external_sketch.is_some()),
            "expected 3D coincident constraint to 2D sketch point for {pt_id:?}, saw {:?}",
            sk.constraints()
        );
    }
}
