// SPDX-License-Identifier: GPL-2.0-only
//! Selection switching, overlap chooser, right-click hover, and fixture steps for 3D Sketch Arc (#4303).

use super::live::{
    add_arc_mm, add_line_mm, assert_a11y_absent, assert_a11y_contains, click_control, count_kind,
    ensure_active_sketch3d, open_fixture_and_enter_sketch3d, record_entity_baseline,
    right_click_viewport, tap_key_checked, verify_frame,
};
use crate::steps::expect;
use crate::world::BddWorld;
use cucumber::{given, then, when};
use oblikovati_api::types::{GEO3_D_PARALLEL_TO_X_AXIS, SKETCH3_D_ENTITY_ARC};

#[given("the user creates a three-point arc in open space and ends arc placement")]
fn create_open_space_arc_and_end(world: &mut BddWorld) {
    add_arc_mm(world, [20.0, 0.0, 0.0], [10.0, 0.0, 0.0], [30.0, 0.0, 0.0]);
    tap_key_checked(world, "Escape");
    record_entity_baseline(world);
}

#[given("the arc curve and its center marker are separately pickable")]
#[given("no sketch command is active and the arc center and arc body are independently pickable")]
fn arc_and_center_separately_pickable(world: &mut BddWorld) {
    ensure_active_sketch3d(world);
    assert!(
        count_kind(world, SKETCH3_D_ENTITY_ARC.0.as_ref()) > 0,
        "expected an arc with separately pickable center marker"
    );
    tap_key_checked(world, "Escape");
}

#[when("the user clicks the arc away from its endpoints")]
#[when("the user clicks the arc curve away from its endpoints without a modifier")]
#[given("the user selects the arc curve away from its endpoints")]
fn click_arc_away_from_endpoints(world: &mut BddWorld) {
    crate::steps::sketch3d::constraint_ops::aim_and_click_nth_entity(
        world,
        SKETCH3_D_ENTITY_ARC.0.as_ref(),
        0,
    );
}

#[then("the whole arc is blue while its center marker remains in its ordinary color")]
#[then("the arc curve is blue and its center marker remains in its ordinary color")]
fn arc_blue_center_ordinary(world: &mut BddWorld) {
    verify_frame(world, "arc-curve-selected");
    assert_a11y_contains(world, "Curve");
}

#[then("the arc context menu offers Display Curvature and the marking menu offers Construction")]
#[then("the marking menu offers Construction and the context menu offers Display Curvature")]
#[then("the curve context menu offers Display Curvature and the marking menu offers Construction")]
fn arc_menu_curvature_and_construction(world: &mut BddWorld) {
    assert_a11y_contains(world, "Display Curvature");
    assert_a11y_contains(world, "Construction");
}

#[when("the user dismisses the menu and clicks the arc center marker without a modifier")]
fn dismiss_and_click_arc_center(world: &mut BddWorld) {
    tap_key_checked(world, "Escape");
    let (center, _, _) = crate::steps::sketch3d::constraint_ops::arc_points_3d(world, 0);
    crate::steps::sketch3d::constraint_ops::aim_and_click_3d_point(world, center);
}

#[then("the center marker is blue and the arc curve returns to its ordinary color")]
#[then("the endpoint marker is blue while the arc curve remains in its ordinary color")]
#[then("the endpoint is selected in blue and the arc curve returns to its ordinary color")]
#[then("the endpoint is selected and the arc curve remains in its ordinary color")]
fn point_blue_arc_ordinary(world: &mut BddWorld) {
    verify_frame(world, "arc-point-selected");
    assert_a11y_contains(world, "Point");
}

#[then("the marking menu offers Center Point and 3D Transform")]
#[then("the point marking menu offers Center Point and 3D Transform")]
fn point_menu_center_and_3d_transform(world: &mut BddWorld) {
    assert_a11y_contains(world, "Center Point");
    assert_a11y_contains(world, "3D Transform");
}

#[when("the user clicks an arc endpoint")]
#[when("the user clicks an isolated arc endpoint")]
#[when("the user selects the arc endpoint as a point")]
#[given("the arc endpoint is selected as a point")]
fn click_arc_endpoint(world: &mut BddWorld) {
    let (_, start, _) = crate::steps::sketch3d::constraint_ops::arc_points_3d(world, 0);
    crate::steps::sketch3d::constraint_ops::aim_and_click_3d_point(world, start);
}

#[then("the compact pick cue identifies a Point in the active 3D sketch")]
fn compact_pick_cue_point(world: &mut BddWorld) {
    assert_a11y_contains(world, "Point (3D Sketch");
}

#[when("the user opens the selection chooser")]
fn open_selection_chooser(world: &mut BddWorld) {
    click_control(world, "Show candidates");
}

#[then("the chooser lists a Point followed by a Curve in the active 3D sketch")]
#[then("the captured list contains a Point entry followed by a Curve entry for the active sketch")]
fn chooser_lists_point_then_curve(world: &mut BddWorld) {
    let nodes = world.query_widgets().expect("query accessible widgets");
    let text = crate::a11y::collect_accessible_text(&nodes);
    let point_idx = text
        .find("Point")
        .unwrap_or_else(|| panic!("expected Point candidate in chooser:\n{text}"));
    let curve_idx = text
        .find("Curve")
        .unwrap_or_else(|| panic!("expected Curve candidate in chooser:\n{text}"));
    assert!(
        point_idx < curve_idx,
        "expected Point before Curve in chooser:\n{text}"
    );
}

#[when("the user chooses the Curve candidate")]
fn choose_curve_candidate(world: &mut BddWorld) {
    click_control(world, "Curve");
}

#[given("the arc curve is selected and its center marker is separately pickable")]
#[given("geometric constraint glyphs are hidden and the arc curve is selected")]
fn arc_curve_is_selected(world: &mut BddWorld) {
    ensure_active_sketch3d(world);
    crate::steps::sketch3d::constraint_ops::aim_and_click_nth_entity(
        world,
        SKETCH3_D_ENTITY_ARC.0.as_ref(),
        0,
    );
}

#[when("the user right-clicks the arc center marker")]
fn right_click_arc_center(world: &mut BddWorld) {
    let (center, _, _) = crate::steps::sketch3d::constraint_ops::arc_points_3d(world, 0);
    crate::steps::sketch3d::constraint_ops::aim_and_right_click_3d_point(world, center);
}

#[then("the arc remains selected in blue")]
fn arc_remains_selected_blue(world: &mut BddWorld) {
    verify_frame(world, "arc-remains-selected");
    assert_a11y_contains(world, "Curve");
}

#[then("the arc remains selected in blue and the curve context controls are shown")]
fn arc_remains_selected_and_curve_controls_shown(world: &mut BddWorld) {
    arc_remains_selected_blue(world);
    assert_a11y_contains(world, "Construction");
}

#[then("the point-specific 3D Transform action is absent")]
fn point_3d_transform_absent(world: &mut BddWorld) {
    assert_a11y_absent(world, "3D Transform");
}

#[when("the user right-clicks the arc endpoint")]
fn right_click_arc_endpoint(world: &mut BddWorld) {
    let (_, start, _) = crate::steps::sketch3d::constraint_ops::arc_points_3d(world, 0);
    crate::steps::sketch3d::constraint_ops::aim_and_right_click_3d_point(world, start);
}

#[then("the context menu offers Select Other for the overlapping endpoint and curve")]
fn menu_offers_select_other(world: &mut BddWorld) {
    assert_a11y_contains(world, "Select Other");
}

#[when("the user chooses Select Other and expands its candidate list")]
fn choose_select_other(world: &mut BddWorld) {
    world
        .click_widget("Select Other...")
        .or_else(|_| world.click_widget("Show candidates"))
        .expect("choose Select Other to expand candidate list");
}

#[when("the user chooses the Point candidate and right-clicks empty viewport space")]
fn choose_point_candidate_and_right_click_empty(world: &mut BddWorld) {
    world
        .click_widget("1. Point (3D Sketch1)")
        .or_else(|_| world.click_widget_with_role("Point", "list item"))
        .expect("choose Point candidate in selection chooser");
    right_click_viewport(world, -140, -140);
}

#[given("the user selects the arc body and then selects its center without a modifier")]
fn select_arc_body_then_center(world: &mut BddWorld) {
    crate::steps::sketch3d::constraint_ops::aim_and_click_nth_entity(
        world,
        SKETCH3_D_ENTITY_ARC.0.as_ref(),
        0,
    );
    let (center, _, _) = crate::steps::sketch3d::constraint_ops::arc_points_3d(world, 0);
    crate::steps::sketch3d::constraint_ops::aim_and_click_3d_point(world, center);
}

#[given("the arc center is the only selected object")]
#[then("the arc center remains the only selected object")]
fn arc_center_only_selected(world: &mut BddWorld) {
    expect::selected(world, 1);
    assert_a11y_contains(world, "Point (3D Sketch");
    assert_a11y_absent(world, "Curve (3D Sketch");
}

#[when("the user right-clicks the arc body away from its endpoints")]
#[when("the user right-clicks the arc curve away from its endpoints")]
#[when("the user right-clicks the arc body at the captured pick location away from its endpoints")]
fn right_click_arc_body(world: &mut BddWorld) {
    crate::steps::sketch3d::constraint_ops::aim_and_right_click_nth_entity(
        world,
        SKETCH3_D_ENTITY_ARC.0.as_ref(),
        0,
    );
}

#[then("the arc body appears in the hover color under the pointer")]
#[then("the arc curve is highlighted green under the pointer")]
fn arc_body_hovered_green(world: &mut BddWorld) {
    expect::selected(world, 1);
    assert!(count_kind(world, SKETCH3_D_ENTITY_ARC.0.as_ref()) >= 1);
}

fn open_prepared_spatial_arc_fixture(world: &mut BddWorld, with_constrained_line: bool) {
    open_fixture_and_enter_sketch3d(world, "fixtures/cad/blank-metric-part.opd");
    if with_constrained_line {
        let line = add_line_mm(world, [-40.0, -20.0, 0.0], [-10.0, -20.0, 0.0], false);
        let sid = super::live::sketch_index(world);
        crate::steps::sketch3d::shared_live::add_constraint_3d_live(
            world,
            sid,
            GEO3_D_PARALLEL_TO_X_AXIS.0.as_ref(),
            vec![line.entity_id],
        );
    }
    add_arc_mm(world, [20.0, 0.0, 0.0], [10.0, 0.0, 0.0], [30.0, 0.0, 0.0]);
    record_entity_baseline(world);
}

#[given(
    "a native part fixture contains an editable 3D sketch with an arc and a separate constrained line"
)]
fn fixture_arc_and_constrained_line(world: &mut BddWorld) {
    open_prepared_spatial_arc_fixture(world, true);
}

#[given(
    "a native part fixture contains an editable 3D sketch with an arc whose endpoint is not a center point"
)]
#[given(
    "a native part fixture contains an editable 3D sketch with a separately pickable arc and endpoint"
)]
#[given(
    "a native part fixture reproduces the captured arc and its separately pickable center marker"
)]
fn fixture_editable_3d_arc(world: &mut BddWorld) {
    open_prepared_spatial_arc_fixture(world, false);
}

#[given("the sketch is being edited with no active command")]
#[given("the user is editing that 3D sketch")]
fn editing_3d_sketch_idle(world: &mut BddWorld) {
    ensure_active_sketch3d(world);
    tap_key_checked(world, "Escape");
}

#[given(expr = "geometric constraint glyphs are {word}")]
#[when(expr = "geometric constraint glyphs are {word}")]
fn set_constraint_glyphs_visibility(world: &mut BddWorld, visibility: String) {
    let shown = matches!(visibility.as_str(), "shown" | "visible");
    let key = if shown { "F8" } else { "F9" };
    world.tap_key(key).expect("key of the glyphs");
}

#[then(expr = "the geometric constraint glyphs are {word}")]
fn assert_constraint_glyphs_visibility(world: &mut BddWorld, visibility: String) {
    let shown = matches!(visibility.as_str(), "shown" | "visible");
    crate::steps::sketch3d::marks::are_shown(world, shown);
}

#[given("no displayed constraint glyph overlaps the arc endpoint at the captured pick location")]
fn no_constraint_overlaps_arc_endpoint(world: &mut BddWorld) {
    assert_a11y_absent(world, "Constraint Glyph");
}

#[when("the user clicks the arc endpoint and opens the selection candidate list")]
fn click_endpoint_and_open_candidates(world: &mut BddWorld) {
    let (_, start, _) = crate::steps::sketch3d::constraint_ops::arc_points_3d(world, 0);
    crate::steps::sketch3d::constraint_ops::aim_and_click_3d_point(world, start);
    click_control(world, "Show candidates");
}

#[then("Center Point is not checked")]
fn center_point_not_checked(world: &mut BddWorld) {
    assert_a11y_contains(world, "Center Point");
    assert_a11y_absent(world, "Center Point (Checked)");
}

#[then("the endpoint remains selected")]
fn endpoint_remains_selected(world: &mut BddWorld) {
    assert_a11y_contains(world, "Point");
}

#[then("the arc curve is selected instead of the endpoint")]
fn arc_selected_instead_of_endpoint(world: &mut BddWorld) {
    assert_a11y_contains(world, "Curve");
}

#[given("the arc center point is selected")]
fn select_arc_center_point(world: &mut BddWorld) {
    let (center, _, _) = crate::steps::sketch3d::constraint_ops::arc_points_3d(world, 0);
    crate::steps::sketch3d::constraint_ops::aim_and_click_3d_point(world, center);
}

#[then("the center point remains selected")]
fn center_point_remains_selected(world: &mut BddWorld) {
    assert_a11y_contains(world, "Point");
}
