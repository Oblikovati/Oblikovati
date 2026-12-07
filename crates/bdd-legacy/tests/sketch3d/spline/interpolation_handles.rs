// SPDX-License-Identifier: GPL-2.0-only
//! BDD steps for 3D Sketch Interpolation Spline handle and handle-constraint selection scenarios.
use super::helpers::*;
use super::*;
use cucumber::{given, then, when};
use oblikovati_gui::GuiSpatialSketchAction;
use oblikovati_model::spatial_sketch::SpatialAxis;
use oblikovati_viewport::ViewportPhysicalKey;

pub(super) fn select_only_spatial_spline_handle(world: &mut ApplicationWorld) {
    frame_zoomed_handle(world);
    let mid = first_handle_mid(world);
    click_model(world, mid);
    assert!(
        spatial_state(world).spline.selected_handle.is_some(),
        "expected spatial spline handle selected"
    );
}

#[given("the user creates and edits a 3D sketch with a three-point interpolation spline")]
fn create_3d_sketch_with_three_point_interp_spline(world: &mut ApplicationWorld) {
    dispatch_spatial(world, GuiSpatialSketchAction::Start);
    create_three_point_interpolation_spline(world);
}

#[given("the user activates an endpoint handle and constrains it parallel to the Z axis")]
fn activate_endpoint_handle_and_constrain_z(world: &mut ApplicationWorld) {
    frame_oblique(world);
    click_model(world, INTERP_P0);
    dispatch_spatial(world, GuiSpatialSketchAction::ActivateSplineHandle);
    let (ep, tip) = first_handle_segment(world);
    let handle_mid = [
        (ep[0] + tip[0]) * 0.5,
        (ep[1] + tip[1]) * 0.5,
        (ep[2] + tip[2]) * 0.5,
    ];
    dispatch_spatial(
        world,
        GuiSpatialSketchAction::StartParallelAxis(SpatialAxis::Z),
    );
    // Click along the activated initial handle segment
    let ov = world.app().owner.datum_overlay_for_test();
    let pick_pt = ov
        .axes
        .iter()
        .find(|a| a.color.r < 0.25 && a.color.g > 0.75 && a.color.b > 0.65)
        .map(|a| {
            [
                (a.endpoints[0][0] + a.endpoints[1][0]) * 0.5,
                (a.endpoints[0][1] + a.endpoints[1][1]) * 0.5,
                (a.endpoints[0][2] + a.endpoints[1][2]) * 0.5,
            ]
        })
        .unwrap_or(handle_mid);
    click_model(world, pick_pt);
    press_key(world, ViewportPhysicalKey::Escape);
    dispatch_spatial(world, GuiSpatialSketchAction::ToggleShowConstraints(true));
    assert!(
        !spatial_state(world).visible_axis_glyphs.is_empty(),
        "expected visible Z-parallel handle constraint glyph"
    );
}

#[given("the spline body and the handle constraint glyph are separately pickable")]
#[given("the spline's opposite endpoint and the handle constraint glyph are separately pickable")]
fn spline_and_handle_glyph_pickable(world: &mut ApplicationWorld) {
    frame_oblique(world);
    let g_pt = first_handle_glyph_pos(world);
    let c_pt = spline_body_midpoint(world);
    let p_g = project(world, g_pt);
    let p_c = project(world, c_pt);
    assert!((p_g[0] - p_c[0]).abs() + (p_g[1] - p_c[1]).abs() > 15);
}

#[given("the view is zoomed so part of the handle line is separated from the spline and constraint glyph")]
#[given("the view separates part of the handle line from the constraint glyph")]
fn zoom_view_for_separated_handle(world: &mut ApplicationWorld) {
    frame_zoomed_handle(world);
    let h_pt = first_handle_mid(world);
    let g_pt = first_handle_glyph_pos(world);
    let p_h = project(world, h_pt);
    let p_g = project(world, g_pt);
    assert!((p_h[0] - p_g[0]).abs() + (p_h[1] - p_g[1]).abs() > 15);
}

#[given("the spline is the only selected object and its handle constraint glyph is separately pickable")]
fn select_interp_spline_only(world: &mut ApplicationWorld) {
    frame_oblique(world);
    let mid = spline_body_midpoint(world);
    click_model(world, mid);
    assert!(spatial_state(world).selected_spline.is_some());
}

#[given("the handle constraint is the only selected object and the spline body is separately pickable")]
fn select_handle_constraint_only_step(world: &mut ApplicationWorld) {
    frame_oblique(world);
    let pos = first_handle_glyph_pos(world);
    click_model(world, pos);
    assert!(spatial_state(world).spline.selected_handle_constraint.is_some());
}

#[given(regex = r"^the (handle constraint|handle|endpoint) is the only selected object$")]
fn select_interp_first_entity(world: &mut ApplicationWorld, entity: String) {
    match entity.as_str() {
        "handle constraint" => {
            let pos = first_handle_glyph_pos(world);
            click_model(world, pos);
            assert!(spatial_state(world).spline.selected_handle_constraint.is_some());
        }
        "handle" => select_only_spatial_spline_handle(world),
        "endpoint" => {
            click_model(world, INTERP_P2);
            assert!(spatial_state(world).selected_point.is_some());
        }
        other => panic!("unexpected entity {other:?}"),
    }
}

#[when(regex = r"^the user clicks the (constraint glyph|opposite endpoint) without a modifier$")]
fn click_interp_second_target(world: &mut ApplicationWorld, target: String) {
    match target.as_str() {
        "constraint glyph" => {
            let pos = first_handle_glyph_pos(world);
            click_model(world, pos);
        }
        "opposite endpoint" => click_model(world, INTERP_P2),
        other => panic!("unexpected target {other:?}"),
    }
}

#[when("the user clicks that separated part of the handle line")]
fn click_separated_handle_line(world: &mut ApplicationWorld) {
    let mid = first_handle_mid(world);
    click_model(world, mid);
}

#[then(regex = r"^the (handle constraint|endpoint|handle) is the only selected object$")]
fn assert_interp_sole_selection(world: &mut ApplicationWorld, expected: String) {
    let st = spatial_state(world);
    match expected.as_str() {
        "handle constraint" => {
            assert!(st.spline.selected_handle_constraint.is_some());
            assert!(st.selected_spline.is_none() && st.spline.selected_handle.is_none());
        }
        "endpoint" => {
            assert!(st.selected_point.is_some());
            assert!(st.spline.selected_handle_constraint.is_none() && st.selected_spline.is_none());
        }
        "handle" => {
            assert!(st.spline.selected_handle.is_some());
            assert!(st.selected_spline.is_none() && st.spline.selected_handle_constraint.is_none());
        }
        other => panic!("unexpected expected {other:?}"),
    }
}

#[then("the spline curve is not selected")]
fn spline_curve_not_selected(world: &mut ApplicationWorld) {
    assert!(spatial_state(world).selected_spline.is_none());
}

#[then("the Construction control is checked")]
fn construction_control_checked(world: &mut ApplicationWorld) {
    world.expect_text("Construction");
    assert!(spatial_state(world).spline.selected_handle.is_some());
}

#[then("the spline and its handle remain in place")]
fn spline_and_handle_remain_in_place(world: &mut ApplicationWorld) {
    assert!(!active_spatial_sketch(world).splines().is_empty());
}

#[when("the user right-clicks the handle constraint glyph")]
#[when("the user right-clicks the constraint glyph")]
fn right_click_handle_constraint_glyph(world: &mut ApplicationWorld) {
    let pos = first_handle_glyph_pos(world);
    right_click_model(world, pos);
}

#[then("the spline remains the only selected object")]
fn interp_spline_remains_sole_selected(world: &mut ApplicationWorld) {
    let st = spatial_state(world);
    assert!(st.selected_spline.is_some());
    assert!(st.spline.selected_handle_constraint.is_none());
}

#[then("the spline context offers Convert to CV Spline, Fit Method, Insert Point, and Spline Tension")]
fn interp_spline_context_actions(world: &mut ApplicationWorld) {
    world.expect_text("Convert to CV Spline");
    world.expect_text("Fit Method");
    world.expect_text("Insert Point");
    world.expect_text("Spline Tension");
}

#[then("the handle and its reference direction appear in the hover color")]
fn handle_and_ref_in_hover_color(world: &mut ApplicationWorld) {
    assert!(
        spatial_state(world)
            .spline
            .hovered_handle_constraint
            .is_some()
    );
    let ov = world.app().owner.datum_overlay_for_test();
    assert!(ov.axes.iter().any(|a| is_green(&a.color)));
}

#[then("the handle constraint remains the only selected object")]
fn handle_constraint_remains_sole_selected(world: &mut ApplicationWorld) {
    let st = spatial_state(world);
    assert!(st.spline.selected_handle_constraint.is_some());
    assert!(st.selected_spline.is_none() && st.spline.selected_handle.is_none());
}

#[then("the handle remains the only selected object")]
fn handle_remains_sole_selected(world: &mut ApplicationWorld) {
    let st = spatial_state(world);
    assert!(st.spline.selected_handle.is_some());
    assert!(st.selected_spline.is_none() && st.spline.selected_handle_constraint.is_none());
}

#[then("the context menu offers Hide")]
fn context_menu_offers_hide(world: &mut ApplicationWorld) {
    world.expect_text("Hide");
}

#[then(regex = r"^its constraint glyph is (visible|hidden)$")]
fn handle_constraint_glyph_visibility(world: &mut ApplicationWorld, vis: String) {
    let expected = vis == "visible";
    let st = spatial_state(world);
    assert_eq!(st.show_constraints, expected);
    assert_eq!(!st.visible_axis_glyphs.is_empty(), expected);
}

#[given("the user right-clicks empty viewport space to open the handle context")]
fn right_click_empty_to_open_handle_context(world: &mut ApplicationWorld) {
    right_click_model(world, [3.0, -2.5, 0.0]);
    world.expect_text("Delete Constraints");
}

#[then("the handle context closes")]
fn handle_context_closes(world: &mut ApplicationWorld) {
    assert!(!world.shows("Delete Constraints"));
}
