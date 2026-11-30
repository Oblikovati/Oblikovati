// SPDX-License-Identifier: GPL-2.0-only
//! Circle symmetry BDD scenarios: symmetric-06, 07, and 08.
use super::horizontal_fixtures::{last_geometry, set_last_geometry, synthetic_click};
use super::symmetric_fixtures::{
    click_line, click_point, invoke_constraint, invoke_symmetric, symmetric_count,
};
use super::tangent_fixtures::{circle_boundary_pixel, close_measure, open_measure};
use super::*;
use cucumber::{given, then, when};
use oblikovati_gui::GuiSketchConstraint;
use oblikovati_model::sketch::{PlanarConstraint, Sketch2D, SketchEntityId};

fn two_circles(geometry: &Sketch2D) -> (SketchEntityId, SketchEntityId) {
    assert_eq!(geometry.circles().len(), 2, "expected 2 circles");
    (geometry.circles()[0].id, geometry.circles()[1].id)
}

fn click_circle(world: &mut ApplicationWorld, id: SketchEntityId) {
    let pixel = circle_boundary_pixel(world, id, 0.25);
    synthetic_click(world, pixel);
}

fn apply_equal_to_circles(world: &mut ApplicationWorld) {
    let (c1, c2) = two_circles(&world.edited_geometry());
    invoke_constraint(world, GuiSketchConstraint::Equal);
    click_circle(world, c1);
    click_circle(world, c2);
    world.escape();
    world.pump(Vec::new());
}

#[given("the user applies Equal to the two circles")]
#[given("the user applies Equal to the circles")]
fn given_equal_circles(world: &mut ApplicationWorld) {
    apply_equal_to_circles(world);
    set_last_geometry(world.edited_geometry());
}

#[given("the two circles have an Equal relation")]
#[given("the two 12 mm diameter circles have an Equal relation")]
fn given_circles_have_equal(world: &mut ApplicationWorld) {
    let geometry = world.edited_geometry();
    assert!(
        geometry
            .constraints()
            .iter()
            .any(|c| matches!(c.relation, PlanarConstraint::EqualRadius { .. }))
    );
}

#[when("the user invokes the tooltip-identified Symmetric command and select the first circle")]
fn invoke_symmetric_select_first_circle(world: &mut ApplicationWorld) {
    set_last_geometry(world.edited_geometry());
    let (c1, _) = two_circles(&world.edited_geometry());
    invoke_symmetric(world);
    click_circle(world, c1);
}

#[then("the prompt requests the second sketch element")]
fn prompt_requests_second_element(world: &mut ApplicationWorld) {
    world.expect_status("Symmetric: Select second sketch element");
}

#[then("the sketch returns to Ready without visible circle movement")]
fn ready_without_circle_movement(world: &mut ApplicationWorld) {
    assert!(world.state().sketch_at_ready);
    let before = last_geometry();
    let after = world.edited_geometry();
    let (c1, c2) = two_circles(&after);
    assert_eq!(
        before
            .point(before.circle(c1).unwrap().center)
            .unwrap()
            .position,
        after
            .point(after.circle(c1).unwrap().center)
            .unwrap()
            .position
    );
    assert_eq!(
        before
            .point(before.circle(c2).unwrap().center)
            .unwrap()
            .position,
        after
            .point(after.circle(c2).unwrap().center)
            .unwrap()
            .position
    );
}

#[when("the user invokes Symmetric again and select the first circle then the second circle")]
fn invoke_symmetric_select_both_circles(world: &mut ApplicationWorld) {
    let (c1, c2) = two_circles(&world.edited_geometry());
    invoke_symmetric(world);
    click_circle(world, c1);
    click_circle(world, c2);
}

#[then("the prompt requests a symmetry line")]
fn prompt_requests_symmetry_line(world: &mut ApplicationWorld) {
    world.expect_status("Symmetric: Select symmetry line");
}

#[when("the user presses Escape before selecting an axis")]
fn escape_before_axis(world: &mut ApplicationWorld) {
    world.escape();
    world.pump(Vec::new());
}

#[then("both circles retain their previous visible positions")]
fn both_circles_retain_positions(world: &mut ApplicationWorld) {
    ready_without_circle_movement(world);
}

#[when("the user invokes Symmetric and select the left circle then the right circle")]
fn invoke_symmetric_left_then_right_circle(world: &mut ApplicationWorld) {
    set_last_geometry(world.edited_geometry());
    let (c1, c2) = two_circles(&world.edited_geometry());
    invoke_symmetric(world);
    click_circle(world, c1);
    click_circle(world, c2);
}

#[when("the user selects a separate rectangle's vertical edge as the symmetry line")]
fn select_rectangle_vertical_edge(world: &mut ApplicationWorld) {
    let axis = world.edited_geometry().lines()[0].id;
    click_line(world, axis, 0.5);
}

#[then("the first circle moves to the opposite side of that line")]
fn first_circle_moves_opposite_side(world: &mut ApplicationWorld) {
    let geometry = world.edited_geometry();
    let (c1, c2) = two_circles(&geometry);
    let p1 = geometry
        .point(geometry.circle(c1).unwrap().center)
        .unwrap()
        .position;
    let p2 = geometry
        .point(geometry.circle(c2).unwrap().center)
        .unwrap()
        .position;
    let axis = geometry.lines()[0];
    let a = geometry.point(axis.endpoints[0]).unwrap().position;
    assert!((p1[1] - a[1]) * (p2[1] - a[1]) < 0.0);
}

#[then("symmetry glyphs appear and the command requests the first sketch element again")]
fn glyphs_appear_and_first_element(world: &mut ApplicationWorld) {
    world.expect_annotation("Sym");
    world.expect_status("Symmetric: Select first sketch element");
}

#[then("both diameters are 12.000 mm")]
fn both_diameters_12(world: &mut ApplicationWorld) {
    world.expect_measure("Diameter 12.000 mm");
}

#[then("center distance is 54.923 mm at displayed precision")]
fn center_distance_54_923(world: &mut ApplicationWorld) {
    world.expect_measure("Center distance 54.923 mm");
}

#[then("minimum and maximum distances are 42.923 mm and 66.923 mm")]
fn min_max_42_923_and_66_923(world: &mut ApplicationWorld) {
    world.expect_measure("Minimum distance 42.923 mm");
    world.expect_measure("Maximum distance 66.923 mm");
}

#[when("the user measures each circle center and both endpoints of the selected symmetry axis")]
fn measure_circle_centers_and_axis_endpoints(world: &mut ApplicationWorld) {
    let geometry = world.edited_geometry();
    let (c1, c2) = two_circles(&geometry);
    let p1 = geometry.circle(c1).unwrap().center;
    let p2 = geometry.circle(c2).unwrap().center;
    close_measure(world);
    open_measure(world);
    click_point(world, p1);
    click_point(world, p2);
}

#[then("the circle centers share global X 0.000 mm and Y -7.023 mm")]
fn circle_centers_share_x_y(world: &mut ApplicationWorld) {
    world.expect_measure("0.000");
    world.expect_measure("-7.023");
}

#[then("their global Z coordinates are -12.949 mm and -67.873 mm")]
fn circle_centers_z(world: &mut ApplicationWorld) {
    world.expect_measure("-12.949");
    world.expect_measure("-67.873");
}

#[then("both axis endpoints have global X 0.000 mm and Z -40.411 mm")]
fn axis_endpoints_x_z(world: &mut ApplicationWorld) {
    let geometry = world.edited_geometry();
    let [a1, a2] = geometry.lines()[0].endpoints;
    close_measure(world);
    open_measure(world);
    click_point(world, a1);
    click_point(world, a2);
    world.expect_measure("0.000");
    world.expect_measure("-40.411");
}

#[then("the displayed circle-center midpoint lies on the supporting symmetry line")]
fn circle_center_midpoint_on_axis(world: &mut ApplicationWorld) {
    let geometry = world.edited_geometry();
    let (c1, c2) = two_circles(&geometry);
    let p1 = geometry
        .point(geometry.circle(c1).unwrap().center)
        .unwrap()
        .position;
    let p2 = geometry
        .point(geometry.circle(c2).unwrap().center)
        .unwrap()
        .position;
    let axis = geometry.lines()[0];
    let a = geometry.point(axis.endpoints[0]).unwrap().position;
    let mid_z = (p1[1] + p2[1]) * 0.5;
    assert!((mid_z - a[1]).abs() < 1e-4);
}

#[then("the circles return to their prior visible positions")]
fn circles_return_to_prior_positions(world: &mut ApplicationWorld) {
    ready_without_circle_movement(world);
    assert_eq!(symmetric_count(&world.edited_geometry()), 0);
}

#[then("the symmetric circle placement returns")]
fn symmetric_circle_placement_returns(world: &mut ApplicationWorld) {
    assert_eq!(symmetric_count(&world.edited_geometry()), 1);
    world.expect_annotation("Sym");
}

#[given(
    "the user applies Symmetric to the first circle, second circle and separate axis, then exits the command"
)]
fn given_apply_symmetric_circles_exit(world: &mut ApplicationWorld) {
    let geometry = world.edited_geometry();
    let (c1, c2) = two_circles(&geometry);
    let axis = geometry.lines()[0].id;
    invoke_symmetric(world);
    click_circle(world, c1);
    click_circle(world, c2);
    click_line(world, axis, 0.5);
    world.escape();
    world.pump(Vec::new());
    set_last_geometry(world.edited_geometry());
}

#[given("the circle pair retains symmetry about that axis")]
fn given_circles_retain_symmetry(world: &mut ApplicationWorld) {
    assert_eq!(symmetric_count(&world.edited_geometry()), 1);
}

#[when("the user invokes Symmetric and select the reflected first circle then the right circle")]
fn invoke_symmetric_reflected_circles(world: &mut ApplicationWorld) {
    let (c1, c2) = two_circles(&world.edited_geometry());
    invoke_symmetric(world);
    click_circle(world, c1);
    click_circle(world, c2);
}

#[when("the settled prompt requests a symmetry line")]
fn settled_prompt_requests_symmetry_line(world: &mut ApplicationWorld) {
    world.expect_status("Symmetric: Select symmetry line");
}

#[when("the user selects the same symmetry line")]
fn select_same_symmetry_line(world: &mut ApplicationWorld) {
    let axis = world.edited_geometry().lines()[0].id;
    click_line(world, axis, 0.5);
}

#[then("the command requests the first sketch element")]
fn command_requests_first_sketch_element(world: &mut ApplicationWorld) {
    world.expect_status("Symmetric: Select first sketch element");
}

#[then("Ready returns with the prior circle placement retained")]
fn ready_retains_prior_circle_placement(world: &mut ApplicationWorld) {
    ready_without_circle_movement(world);
    assert_eq!(symmetric_count(&world.edited_geometry()), 1);
}
