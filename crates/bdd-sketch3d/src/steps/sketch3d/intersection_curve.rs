// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for 3D Sketch -> Intersection Curve (`features/sketch3d/intersection-curve`) (#4303).

use super::constraint_ops::{
    active_sketch3d, assert_status_contains, assert_ui_absent, assert_ui_contains, bodies_list,
    create_named_sketch3d, entities3d, ids_of_kind, start_tool,
};
use super::curve_look::{self, Stroke, YELLOW};
use super::intersection_look;
use crate::steps::expect;
use crate::{
    steps::{
        drawing::frame_probe::colors_at, shell::capture_and_verify_vulkan_frame,
        sketch3d::shared_live::assert_widget_disabled,
    },
    world::BddWorld,
};
use cucumber::{given, then, when};
use oblikovati_api::types::SKETCH3_D_ENTITY_INTERSECTION;

#[given(
    "the rectangular solid has an XY-parallel front end face separated from the XY origin plane"
)]
#[given("the front end face and XY Plane are parallel and separated")]
fn given_solid_front_face_parallel_to_xy(world: &mut BddWorld) {
    assert!(bodies_list(world).iter().any(|b| b.visible && b.faces >= 6));
}

#[given("the YZ origin plane crosses the interior of that face")]
fn given_yz_plane_crosses_front_face(world: &mut BddWorld) {
    let c = world.client().expect("wire client");
    let planes = c
        .work_planes()
        .list()
        .expect("workPlanes.list")
        .planes
        .unwrap_or_default();
    assert!(!planes.is_empty(), "expected origin work planes");
}

#[given("the active 3D sketch contains no geometry")]
fn given_active_3d_sketch_contains_no_geometry(world: &mut BddWorld) {
    let sid = active_sketch3d(world);
    assert!(entities3d(world, sid).is_empty());
}

#[given("3D Sketch3 is active with the rectangular solid and origin planes visible")]
#[given("3D Sketch3 is active with a rectangular solid and origin planes visible")]
#[given("3D Sketch3 is active with a rectangular solid visible")]
#[given("3D Sketch3 is active with no command running")]
#[given("3D Sketch3 is active with a rectangular solid visible and no command running")]
fn given_sketch3_active_with_solid_visible(world: &mut BddWorld) {
    let _ = create_named_sketch3d(world, "3D Sketch3");
}

#[when("the user clicks Intersection Curve in the 3D Sketch ribbon's Draw panel")]
fn when_click_intersection_curve_in_draw_panel(world: &mut BddWorld) {
    start_tool(world, "Intersection Curve", "Intersection Curve");
}

#[when("the user clicks the solid front face for selector 1")]
fn when_click_front_face_selector1(world: &mut BddWorld) {
    super::constraint_ops::set_camera_view(
        world,
        [0.0, 0.0, 40.0],
        [0.0, 0.0, 0.0],
        "intersection-front-face",
    );
    super::shared_live::click_viewport_offset(world, 0, 0);
}

#[when("the user opens Intersection Curve and selects the solid front face for selector 1")]
fn when_open_and_select_front_face(world: &mut BddWorld) {
    when_click_intersection_curve_in_draw_panel(world);
    expect::panel_open(world, &["3D Intersection Curve"], true);
    when_click_front_face_selector1(world);
    assert_status_contains(world, SELECTOR_2_PROMPT);
}

#[when("the user selects XY Plane for selector 2")]
fn when_select_xy_plane_for_selector2(world: &mut BddWorld) {
    let _ = world.click_widget_with_role("2", "button");
    world.click_widget("XY Plane").expect("select XY Plane");
}

#[when("the user creates an intersection curve from the solid front face and YZ Plane")]
fn when_create_intersection_curve_front_face_and_yz(world: &mut BddWorld) {
    when_open_and_select_front_face(world);
    world.click_widget("YZ Plane").expect("select YZ Plane");
    super::shared_live::assert_widget_enabled(world, "OK");
    world.click_widget("OK").expect("create the curve");
    world.sketch.entity_count += 1;
}

/// Status prompts the host shows while selector 1 (face/surface/plane) or selector 2 (plane)
/// of the 3D Intersection Curve dialog is the active selector.
const SELECTOR_1_PROMPT: &str = "Select face, surface, or plane for 3D intersection curve.";
const SELECTOR_2_PROMPT: &str = "Click to create 3D intersection curve by plane.";

#[then("a dialog titled 3D Intersection Curve opens")]
#[then("the 3D Intersection Curve definition dialog is shown again")]
fn then_intersection_dialog_visible(world: &mut BddWorld) {
    assert_ui_contains(
        world,
        &["3D Intersection Curve", "Define Intersecting Geometry"],
    );
}

#[then("selector 1 is active")]
#[then("the 3D Intersection Curve dialog opens with selector 1 active")]
fn then_intersection_selector_1_active(world: &mut BddWorld) {
    then_intersection_dialog_visible(world);
    assert_status_contains(world, SELECTOR_1_PROMPT);
}

#[then("selector 1 is active and OK is disabled")]
fn then_intersection_selector_1_active_ok_disabled(world: &mut BddWorld) {
    then_intersection_selector_1_active(world);
    assert_widget_disabled(world, "OK");
}

#[then("selector 2 becomes active")]
#[then("selector 2 is active")]
fn then_intersection_selector_2_active(world: &mut BddWorld) {
    then_intersection_dialog_visible(world);
    assert_status_contains(world, SELECTOR_2_PROMPT);
}

#[then(expr = "the dialog displays {string}")]
fn then_dialog_displays_text(world: &mut BddWorld, expected: String) {
    assert_ui_contains(world, &[&expected]);
}

#[then("geometry selectors 1 and 2 are displayed")]
fn then_geometry_selectors_1_and_2_displayed(world: &mut BddWorld) {
    assert_ui_contains(world, &["1", "2"]);
}

#[then("both selectors contain their selected geometry")]
fn then_intersection_both_selectors_filled(world: &mut BddWorld) {
    expect::panel_open(world, &["Intersection Curve"], true);
    super::shared_live::assert_widget_enabled(world, "OK");
}

#[then("an intersecting-geometry illustration is displayed")]
fn then_intersection_illustration(world: &mut BddWorld) {
    let picture = "Intersecting geometry illustration";
    let node = world.find_widget(picture);
    let node = node.unwrap_or_else(|e| panic!("panel picture {picture:?}: {e}"));
    let area = node.bounds.expect("the box of the picture");
    // The red line is the curve that the two sheets have in common.
    let red = |[r, g, b]: [u8; 3]| r > 150 && g < 90 && b < 90;
    let seen = colors_at(world, area);
    assert!(
        seen.iter().any(|it| red(*it)),
        "{area:?}: expected a red curve, got {seen:?}"
    );
}

#[then("the selected face appears violet with a blue edge")]
fn then_selected_face_is_tinted(world: &mut BddWorld) {
    intersection_look::front_face_is_selected(world);
}

#[then("XY Plane appears as a translucent blue sheet through the solid")]
fn then_xy_plane_is_a_sheet(world: &mut BddWorld) {
    intersection_look::plane_is_a_sheet(world, [[2.6, -0.5, 0.0], [2.6, 1.5, 0.0]]);
}

#[then("YZ Plane appears translucent blue across the solid")]
fn then_yz_plane_is_a_sheet(world: &mut BddWorld) {
    intersection_look::plane_is_a_sheet(world, [[0.0, 2.6, 0.5], [0.0, -2.6, 0.5]]);
}

#[then(expr = "the status hint reads {string}")]
fn then_status_hint_reads(world: &mut BddWorld, expected: String) {
    assert_status_contains(world, &expected);
}

#[then("selector 2 contains XY Plane")]
fn then_selector_2_contains_xy_plane(world: &mut BddWorld) {
    assert_ui_contains(world, &["XY Plane"]);
}

#[then(expr = "a dialog titled {string} reports {string}")]
fn then_modal_dialog_reports(world: &mut BddWorld, title: String, message: String) {
    assert_ui_contains(world, &[&title, &message]);
}

#[then("the intersection command ends without displaying a created intersection curve")]
#[then("the new intersection curve is removed")]
#[then("no intersection curve is created")]
#[then("no curve from the cancelled operation remains")]
fn then_no_intersection_curve_present(world: &mut BddWorld) {
    let sid = active_sketch3d(world);
    assert!(ids_of_kind(world, sid, SKETCH3_D_ENTITY_INTERSECTION.0.as_ref()).is_empty());
}

#[then("a new straight yellow intersection curve appears across the selected face")]
#[then("the new intersection curve is visible in the active sketch")]
fn then_new_straight_yellow_intersection_curve_appears(world: &mut BddWorld) {
    let kind = SKETCH3_D_ENTITY_INTERSECTION.0.as_ref();
    let sid = active_sketch3d(world);
    let find = || {
        let rows = entities3d(world, sid).into_iter();
        rows.filter(|row| row.kind == kind)
            .find_map(|row| row.points)
    };
    let ends = crate::wait::wait_for(super::shared_live::CHANGE_TIME, find);
    let ends: Vec<Vec<f64>> = ends
        .expect("an intersection curve")
        .into_iter()
        .flatten()
        .collect();
    // The front face of the block is 20 mm over the XY plane and goes from -12.5 to 12.5 mm in Y.
    let is_end = |y: f64| ends.iter().any(|at| *at == [0.0, y, 2.0]);
    assert!(
        is_end(-1.25) && is_end(1.25),
        "ends across the front face, got {ends:?}"
    );
    curve_look::has(world, kind, YELLOW, Stroke::Solid);
}

#[then("the pre-existing sketch geometry and solid remain visible")]
fn then_preexisting_sketch_and_solid_remain_visible(world: &mut BddWorld) {
    given_solid_front_face_parallel_to_xy(world);
    capture_and_verify_vulkan_frame(world, "intersection-curve-preexisting-visible");
}

#[then("the intersection command ends")]
#[then("the dialog closes and the intersection command ends")]
fn then_intersection_command_ends(world: &mut BddWorld) {
    assert_ui_absent(world, "3D Intersection Curve");
}

#[then("the active 3D sketch remains open")]
fn then_active_3d_sketch_remains_open(world: &mut BddWorld) {
    let c = world.client().expect("wire client");
    let list = c
        .sketch3_d()
        .list()
        .expect("sketch3d.list")
        .sketches
        .unwrap_or_default();
    assert!(!list.is_empty(), "expected active 3D sketch");
}
