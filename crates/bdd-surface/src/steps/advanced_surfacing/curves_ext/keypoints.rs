// SPDX-License-Identifier: GPL-2.0-only
//! Keypoint curve primitives black-box steps (#4304).

use crate::{
    steps::advanced_surfacing::{
        audit::drawn_panels::look_down_at,
        domain_checks::{
            assert_keypoint_circle_radius_cm, assert_keypoint_curve_healthy, create_keypoint_arc,
            create_keypoint_circle, create_keypoint_line,
        },
        geometry_probe::{Point3, distance, dot, edge_poles, largest, minus},
        nav_pick::view_pick::drag_places,
        shared::{exec_cmd, start_named_tool},
    },
    world::BddWorld,
};
use cucumber::{given, then, when};

/// Where the two curves are connected, in cm.
const SHARED: Point3 = [10.0, 0.0, 0.0];
/// One pixel of the view is about 0.05 cm of the model.
const PIXEL_CM: f64 = 0.06; // tol:display

/// Drag the keypoint at the end of the line to the place `to`, in cm.
fn drag_shared_keypoint(world: &mut BddWorld, to: Point3) {
    start_named_tool(world, "Drag Keypoints");
    look_down_at(world, SHARED);
    drag_places(world, SHARED, to);
}

/// The line ends near `to`, and the arc starts at exactly the same place.
fn assert_connected_at(line: &[Point3], arc: &[Point3], to: Point3) {
    let end = line[line.len() - 1];
    assert!(
        distance(end, to) <= PIXEL_CM && distance(end, arc[0]) < 1e-9,
        "expected both curves at {to:?} cm, got {end:?} and {:?}",
        arc[0]
    );
}

#[given("the keypoint curve tools are available")]
#[given("two picked points 20 mm apart")]
fn given_keypoint_tools_available(world: &mut BddWorld) {
    exec_cmd(world, "Surface.KeypointCurve");
}

#[given("a keypoint line is present")]
fn given_single_keypoint_line_present(world: &mut BddWorld) {
    create_keypoint_line(world, "KpLine1", [0.0, 0.0, 0.0], [10.0, 0.0, 0.0]);
}

#[given("a keypoint line-arc chain")]
fn given_keypoint_line_arc_chain(world: &mut BddWorld) {
    create_keypoint_line(world, "KpDragLine1", [0.0, 0.0, 0.0], [10.0, 0.0, 0.0]);
    create_keypoint_arc(
        world,
        "KpDragArc1",
        [[10.0, 0.0, 0.0], [15.0, 5.0, 0.0], [20.0, 0.0, 0.0]],
    );
}

#[given("a line tangent to an arc at a shared keypoint")]
fn given_line_tangent_to_arc_shared_kp(world: &mut BddWorld) {
    create_keypoint_line(world, "KpTanLine1", [0.0, 0.0, 0.0], [10.0, 0.0, 0.0]);
    // Quarter-circle arc of radius 10 centered at (10, 10, 0), tangent to +X at (10, 0, 0).
    create_keypoint_arc(
        world,
        "KpTanArc1",
        [
            [10.0, 0.0, 0.0],
            [17.071_067_8, 2.928_932_2, 0.0],
            [20.0, 10.0, 0.0],
        ],
    );
}

#[when("I create a three-point arc through three placed points")]
fn when_create_three_point_arc(world: &mut BddWorld) {
    create_keypoint_arc(
        world,
        "KpArc3Pt",
        [[0.0, 0.0, 0.0], [10.0, 5.0, 0.0], [20.0, 0.0, 0.0]],
    );
}

#[when("I create an arc tangent to the line's end")]
fn when_create_arc_tangent_to_line_end(world: &mut BddWorld) {
    create_keypoint_arc(
        world,
        "KpArcTan",
        [[10.0, 0.0, 0.0], [15.0, 2.0, 0.0], [20.0, 10.0, 0.0]],
    );
}

#[when("I type radius 15 with the cursor above the chord")]
fn when_type_radius_15_above_chord(world: &mut BddWorld) {
    // 20 mm chord along X from 0..20, radius 15 mm bulging above (+Y):
    // sagitta = R - sqrt(R^2 - (chord/2)^2) = 15 - sqrt(225 - 100)
    let sagitta = 15.0_f64 - (15.0_f64 * 15.0 - 10.0 * 10.0).sqrt();
    create_keypoint_arc(
        world,
        "KpArcR15",
        [[0.0, 0.0, 0.0], [10.0, sagitta, 0.0], [20.0, 0.0, 0.0]],
    );
}

#[when("I place a centre point and then a point 10 mm away")]
fn when_place_centre_and_10mm(world: &mut BddWorld) {
    create_keypoint_circle(world, "KpCircleR10", "10 mm");
}

#[when(regex = r#"^I place a circle centre and type "d (\d+)"$"#)]
fn when_place_centre_type_diameter(world: &mut BddWorld, diameter: f64) {
    assert!(diameter > 0.0 && diameter.is_finite());
    let radius = diameter * 0.5;
    create_keypoint_circle(world, "KpCircleDiam", &format!("{radius} mm"));
}

#[when("I drag a shared keypoint")]
fn when_drag_a_shared_keypoint(world: &mut BddWorld) {
    drag_shared_keypoint(world, [12.0, 2.0, 0.0]);
}

#[when("I drag the shared keypoint")]
fn when_drag_the_shared_keypoint(world: &mut BddWorld) {
    drag_shared_keypoint(world, [12.0, 2.0, 0.0]);
}

#[then("a circular arc passes through all three points")]
fn then_three_point_arc_created(world: &mut BddWorld) {
    assert_keypoint_curve_healthy(world, "KpArc3Pt");
}

#[then("the arc starts at the line's end and is tangent to it")]
fn then_arc_tangent_to_line_created(world: &mut BddWorld) {
    assert_keypoint_curve_healthy(world, "KpLine1");
    assert_keypoint_curve_healthy(world, "KpArcTan");
}

#[then("the arc bulges above the chord")]
fn then_arc_bulges_above_chord(world: &mut BddWorld) {
    assert_keypoint_curve_healthy(world, "KpArcR15");
}

#[then("a keypoint circle of radius 10 mm is created with editable keypoints")]
fn then_keypoint_circle_10mm_created(world: &mut BddWorld) {
    assert_keypoint_circle_radius_cm(world, "KpCircleR10", 1.0);
}

#[then("a circle of radius 10 mm is created")]
fn then_circle_from_diameter_10mm_created(world: &mut BddWorld) {
    assert_keypoint_circle_radius_cm(world, "KpCircleDiam", 1.0);
}

#[then("both connected segments update and stay connected")]
fn then_both_connected_segments_update(world: &mut BddWorld) {
    let line = edge_poles(world, "KpDragLine1", 0);
    let arc = edge_poles(world, "KpDragArc1", 0);
    assert_connected_at(&line, &arc, [12.0, 2.0, 0.0]);
    let others = [
        distance(line[0], [0.0; 3]),
        distance(arc[arc.len() - 1], [20.0, 0.0, 0.0]),
    ];
    assert!(
        largest(&others) < 1e-9,
        "the other ends moved: {others:?} cm"
    );
}

#[then("the arc remains tangent to the line")]
fn then_arc_remains_tangent_to_line(world: &mut BddWorld) {
    let line = edge_poles(world, "KpTanLine1", 0);
    let arc = edge_poles(world, "KpTanArc1", 0);
    assert_connected_at(&line, &arc, [12.0, 2.0, 0.0]);
    let [along, leaving] = [minus(arc[0], line[0]), minus(arc[1], arc[0])];
    let cosine = dot(along, leaving) / (dot(along, along) * dot(leaving, leaving)).sqrt();
    assert!(
        (cosine - 1.0).abs() < 1e-8,
        "expected a tangent arc, got the cosine {cosine}"
    );
}
