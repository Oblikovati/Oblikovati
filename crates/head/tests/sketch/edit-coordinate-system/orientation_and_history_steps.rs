// SPDX-License-Identifier: GPL-2.0-only
//! Step bindings for Scenarios 03, 06, and 07 of `edit-coordinate-system`.
use super::super::super::ApplicationWorld;
use super::helpers::{
    COORD_MEM, active_coord_view, assert_vec3_near, click_canvas_menu_item, click_model_point,
    click_triad_x_arrow, click_triad_y_arrow, expand_origin_and_click_axis,
    invoke_edit_coordinate_system_from_browser, sketch3_plane, sketch3_point_world,
    sketch3_slot_line_world, solid_circular_face_center,
};
use cucumber::{given, then, when};
use oblikovati_model::sketch::SketchEntityId;

#[given("the original sketch orientation has X upward and Y leftward")]
fn assert_original_orientation(world: &mut ApplicationWorld) {
    let recipe = sketch3_plane(world).recipe();
    // In RIGHT view (+Y up, +Z left), X=(0,1,0) is upward and Y=(0,0,1) is leftward.
    assert_vec3_near(recipe.x_axis, [0.0, 1.0, 0.0], 1.0e-4, "original X upward");
    assert_vec3_near(
        recipe.y_axis,
        [0.0, 0.0, 1.0],
        1.0e-4,
        "original Y leftward",
    );
}

#[when("the user select the X-axis arrow and then Origin > Z Axis in the model browser")]
fn align_x_to_origin_z(world: &mut ApplicationWorld) {
    click_triad_x_arrow(world);
    expand_origin_and_click_axis(world, "Z Axis");
}

#[then("the preview has X leftward and Y downward")]
fn preview_x_left_y_down(world: &mut ApplicationWorld) {
    let view = active_coord_view(world).expect("active preview");
    let x_dir = unit_dir(view.origin_world, view.x_tip_world);
    let y_dir = unit_dir(view.origin_world, view.y_tip_world);
    // In RIGHT view: +Z=(0,0,1) is leftward, -Y=(0,-1,0) is downward.
    assert_vec3_near(x_dir, [0.0, 0.0, 1.0], 1.0e-4, "preview X leftward");
    assert_vec3_near(y_dir, [0.0, -1.0, 0.0], 1.0e-4, "preview Y downward");
}

#[when("the user right-click and choose Flip Axis")]
fn flip_axis_menu(world: &mut ApplicationWorld) {
    click_canvas_menu_item(world, "Flip Axis");
}

#[then("the preview has X rightward and Y upward")]
fn preview_x_right_y_up(world: &mut ApplicationWorld) {
    let view = active_coord_view(world).expect("active preview");
    let x_dir = unit_dir(view.origin_world, view.x_tip_world);
    let y_dir = unit_dir(view.origin_world, view.y_tip_world);
    // In RIGHT view: -Z=(0,0,-1) is rightward, +Y=(0,1,0) is upward.
    assert_vec3_near(x_dir, [0.0, 0.0, -1.0], 1.0e-4, "preview X rightward");
    assert_vec3_near(y_dir, [0.0, 1.0, 0.0], 1.0e-4, "preview Y upward");
}

#[then("Sketch3 rotates while the solid circular face stays stationary")]
fn sketch_rotates_solid_stationary(world: &mut ApplicationWorld) {
    assert!(active_coord_view(world).is_none());
    let recipe = sketch3_plane(world).recipe();
    assert_vec3_near(
        recipe.x_axis,
        [0.0, 0.0, -1.0],
        1.0e-4,
        "committed X rightward",
    );
    assert_vec3_near(recipe.y_axis, [0.0, 1.0, 0.0], 1.0e-4, "committed Y upward");
    let expected_solid =
        COORD_MEM.with(|m| m.borrow().initial_solid_center.expect("initial solid"));
    assert_vec3_near(
        solid_circular_face_center(world),
        expected_solid,
        1.0e-4,
        "solid face stays stationary",
    );
}

#[then("the upright rectangle becomes horizontal")]
fn rectangle_becomes_horizontal(world: &mut ApplicationWorld) {
    // Rectangle long edge is point 6 (0,0) -> point 7 (2,0).
    let p0 = sketch3_point_world(world, SketchEntityId(6));
    let p1 = sketch3_point_world(world, SketchEntityId(7));
    let dy = (p1[1] - p0[1]).abs();
    let dz = (p1[2] - p0[2]).abs();
    assert!(
        dz > dy + 1.0,
        "expected horizontal rectangle (dz={dz:.3} > dy={dy:.3})"
    );
}

#[given("the tracked 6 mm sketch circle has global center (0, 30, 5) mm")]
fn assert_initial_tracked_circle(world: &mut ApplicationWorld) {
    let center_cm = sketch3_point_world(world, SketchEntityId(28));
    assert_vec3_near(
        center_cm,
        [0.0, 3.0, 0.5],
        1.0e-3,
        "initial circle center cm",
    );
}

#[when("the user select the green Y-axis arrow")]
fn select_green_y_arrow(world: &mut ApplicationWorld) {
    click_triad_y_arrow(world);
}

#[then("the prompt requests Edge, WorkAxis or SketchLine")]
fn prompt_requests_axis_reference(world: &mut ApplicationWorld) {
    let view = active_coord_view(world).expect("active Edit Coordinate System");
    assert!(
        view.prompt.contains("Edge")
            && view.prompt.contains("WorkAxis")
            && view.prompt.contains("SketchLine"),
        "unexpected axis prompt: {:?}",
        view.prompt
    );
}

#[when("the user expand Origin and choose Y Axis")]
fn expand_origin_choose_y(world: &mut ApplicationWorld) {
    expand_origin_and_click_axis(world, "Y Axis");
}

#[then("the triad orientation changes in preview while Sketch3 retains its placement")]
fn preview_triad_changes_sketch_unchanged(world: &mut ApplicationWorld) {
    let view = active_coord_view(world).expect("active preview");
    let y_dir = unit_dir(view.origin_world, view.y_tip_world);
    assert_vec3_near(
        y_dir,
        [0.0, 1.0, 0.0],
        1.0e-4,
        "preview Y aligned to Origin Y",
    );
    let initial = COORD_MEM.with(|m| m.borrow().initial_plane.expect("initial plane"));
    let current = sketch3_plane(world);
    assert_vec3_near(
        current.recipe().y_axis,
        initial.recipe().y_axis,
        1.0e-4,
        "Sketch3 must retain placement during preview",
    );
}

#[then("the editor closes and Sketch3 rotates")]
fn editor_closes_and_sketch_rotates(world: &mut ApplicationWorld) {
    assert!(active_coord_view(world).is_none());
    let recipe = sketch3_plane(world).recipe();
    assert_vec3_near(recipe.y_axis, [0.0, 1.0, 0.0], 1.0e-4, "rotated Y axis");
    assert_vec3_near(recipe.x_axis, [0.0, 0.0, -1.0], 1.0e-4, "rotated X axis");
}

#[when("the user measure the tracked circle")]
fn measure_tracked_circle(world: &mut ApplicationWorld) {
    world.click_text("Measure");
    world.pump(Vec::new());
    let plane = sketch3_plane(world);
    // Circle 29 has local center (3.0, 0.5) cm and radius 0.3 cm; click a point on its rim.
    let rim = plane.to_model([3.3, 0.5]).expect("circle rim point");
    click_model_point(world, rim);
}

#[then("its global center is (0, 5, -30) mm and its diameter remains 6 mm")]
fn verify_measured_circle(world: &mut ApplicationWorld) {
    let center_cm = sketch3_point_world(world, SketchEntityId(28));
    assert_vec3_near(
        center_cm,
        [0.0, 0.5, -3.0],
        1.0e-3,
        "rotated circle center cm",
    );
    world.expect_measure("Center (0.000, 5.000, -30.000) mm");
    world.expect_measure("Diameter 6.000 mm");
}

#[given("Sketch3 contains the upright slot")]
fn assert_upright_slot(world: &mut ApplicationWorld) {
    let [a, b] = sketch3_slot_line_world(world);
    let dy = (b[1] - a[1]).abs();
    let dz = (b[2] - a[2]).abs();
    assert!(
        dy > dz + 1.0,
        "expected upright slot (dy={dy:.3} > dz={dz:.3})"
    );
}

#[when("the user open Edit Coordinate System, select the Y-axis arrow and choose Origin > Y Axis")]
fn open_select_y_and_origin_y(world: &mut ApplicationWorld) {
    invoke_edit_coordinate_system_from_browser(world);
    click_triad_y_arrow(world);
    expand_origin_and_click_axis(world, "Y Axis");
}

#[then("the sketch geometry has the accepted rotated placement")]
fn assert_rotated_slot_placement(world: &mut ApplicationWorld) {
    let [a, b] = sketch3_slot_line_world(world);
    let dy = (b[1] - a[1]).abs();
    let dz = (b[2] - a[2]).abs();
    assert!(
        dz > dy + 1.0,
        "expected rotated horizontal slot (dz={dz:.3} > dy={dy:.3})"
    );
    COORD_MEM.with(|m| m.borrow_mut().rotated_slot_line_world = Some([a, b]));
}

#[then("the prior upright-slot placement returns")]
#[then("the prior visible placement is restored")]
fn assert_upright_slot_restored(world: &mut ApplicationWorld) {
    let expected = COORD_MEM.with(|m| m.borrow().initial_slot_line_world.expect("initial slot"));
    let actual = sketch3_slot_line_world(world);
    assert_vec3_near(actual[0], expected[0], 1.0e-3, "slot start restored");
    assert_vec3_near(actual[1], expected[1], 1.0e-3, "slot end restored");
}

#[then("the rotated placement returns")]
fn assert_rotated_slot_restored(world: &mut ApplicationWorld) {
    let expected = COORD_MEM.with(|m| m.borrow().rotated_slot_line_world.expect("rotated slot"));
    let actual = sketch3_slot_line_world(world);
    assert_vec3_near(actual[0], expected[0], 1.0e-3, "slot start redone");
    assert_vec3_near(actual[1], expected[1], 1.0e-3, "slot end redone");
}

fn unit_dir(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    let d = [b[0] - a[0], b[1] - a[1], b[2] - a[2]];
    let len = d[0].hypot(d[1]).hypot(d[2]);
    [d[0] / len, d[1] / len, d[2] / len]
}
