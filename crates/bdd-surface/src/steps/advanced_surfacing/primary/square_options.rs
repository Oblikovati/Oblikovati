// SPDX-License-Identifier: GPL-2.0-only
//! Steps for the options of the square surface (#4405). The panel makes the surface, and the surface
//! has the tangents and the places that the option gives.

use crate::{
    steps::{
        advanced_surfacing::{
            audit::{collections::add_flat_patch, reopened_surfaces::reopen_and_edit},
            domain_checks::create_keypoint_line,
            edit_panel::{self, options_of, set_open_choice, show_field},
            geometry_probe::{Point3, distance, dot, edge_spans, surface_at},
            shared::create_cv_curve,
            tool_picks::{accept, begin, made, pick_edge_near},
            tool_windows::{fill_field, set_checked},
        },
        expect,
        part::panel_scroll::is_present,
    },
    world::BddWorld,
};
use cucumber::{given, then, when};

const SQUARE: &str = "Surface.Square";
const SIDE_CM: f64 = 10.0;
/// The middles in cm of the boundaries, around the surface from the one at Y = 0.
const MIDDLES: [(&str, Point3); 4] = [
    ("Boundary 1", [5.0, 0.0, 0.0]),
    ("Boundary 2", [0.0, 5.0, 0.0]),
    ("Boundary 3", [5.0, SIDE_CM, BACK_CM]),
    ("Boundary 4", [SIDE_CM, 5.0, RIGHT_CM]),
];
/// The height in cm of the one control point that lifts each curved boundary, and of its middle.
const BACK_LIFT_CM: f64 = 4.0;
const RIGHT_LIFT_CM: f64 = 3.0;
const BACK_CM: f64 = 0.375 * BACK_LIFT_CM;
const RIGHT_CM: f64 = 0.375 * RIGHT_LIFT_CM;
const NEAR_CM: f64 = 1e-3;
/// The tangent tolerance of the class A tools.
const TANGENT_DEG: f64 = 0.1;
const ORDERS: [&str; 6] = [
    "Free Boundary",
    "G0 Position",
    "G1 Tangent",
    "G2 Curvature",
    "Implied Tangent",
    "Implied Curvature",
];
const INFLUENCES: [&str; 2] = ["1-3 Influence Factor", "2-4 Influence Factor"];
const WEIGHTS: [&str; 2] = ["1-3 Boundary Blend", "2-4 Boundary Blend"];

/// Boundary 3 and boundary 4 rise near their common corner; they start level at the other ends.
fn add_far_curves(world: &mut BddWorld) {
    let third = SIDE_CM / 3.0;
    let back = [
        [0.0, SIDE_CM, 0.0],
        [third, SIDE_CM, 0.0],
        [2.0 * third, SIDE_CM, BACK_LIFT_CM],
        [SIDE_CM, SIDE_CM, 0.0],
    ];
    let right = [
        [SIDE_CM, 0.0, 0.0],
        [SIDE_CM, third, 0.0],
        [SIDE_CM, 2.0 * third, RIGHT_LIFT_CM],
        [SIDE_CM, SIDE_CM, 0.0],
    ];
    create_cv_curve(world, "BackCurve", &back);
    create_cv_curve(world, "RightCurve", &right);
}

/// Level patches make boundary 1 and boundary 2.
fn add_patch_scene(world: &mut BddWorld) {
    add_flat_patch(world, "P1", [0.0, SIDE_CM], [-SIDE_CM, 0.0]);
    add_flat_patch(world, "P2", [-SIDE_CM, 0.0], [0.0, SIDE_CM]);
    add_far_curves(world);
}

/// Lines make boundary 1 and boundary 2.
fn add_curve_scene(world: &mut BddWorld) {
    create_keypoint_line(world, "FrontLine", [0.0; 3], [SIDE_CM, 0.0, 0.0]);
    create_keypoint_line(world, "LeftLine", [0.0; 3], [0.0, SIDE_CM, 0.0]);
    add_far_curves(world);
}

fn pick_boundaries(world: &mut BddWorld) {
    begin(world, SQUARE);
    for (field, middle) in MIDDLES {
        pick_edge_near(world, field, middle);
    }
}

fn set_order(world: &mut BddWorld, boundary: usize, order: &str) {
    set_open_choice(world, &format!("Boundary {boundary} Continuity"), order);
}

fn fill(world: &mut BddWorld, fields: [&str; 2], values: [&str; 2]) {
    for (field, value) in fields.into_iter().zip(values) {
        show_field(world, field);
        fill_field(world, field, value);
    }
}

fn assert_shown(world: &mut BddWorld, fields: [&str; 2], values: [&str; 2]) {
    for (field, value) in fields.into_iter().zip(values) {
        show_field(world, field);
        expect::field_value(world, field, value);
    }
}

/// The angle in degrees between the surface normal and the normal of a level patch.
fn slope_at(world: &BddWorld, at: [f64; 2]) -> f64 {
    let normal = surface_at(world, &made(world), at).1;
    let share = dot(normal, [0.0, 0.0, 1.0]).abs();
    share.min(1.0).acos().to_degrees()
}

fn assert_slopes(world: &BddWorld, to_place: fn(f64) -> [f64; 2], wanted: f64) {
    for at in [0.1, 0.3, 0.5, 0.7, 0.9].map(to_place) {
        let slope = slope_at(world, at);
        let is_near = (slope - wanted).abs() <= TANGENT_DEG;
        assert!(
            is_near,
            "{at:?}: {slope} degrees from the patch, expected {wanted}"
        );
    }
}

fn assert_centre(world: &BddWorld, height: f64) {
    let centre = surface_at(world, &made(world), [0.5, 0.5]).0;
    let gap = distance(centre, [5.0, 5.0, height]);
    assert!(
        gap <= NEAR_CM,
        "centre {centre:?}, expected the height {height} cm"
    );
}

#[given("the four-sided region is bounded on two sides by edges of patches P1 and P2")]
fn given_region_between_patches(world: &mut BddWorld) {
    add_patch_scene(world);
}

#[when("I set those two boundaries to G1 Tangent")]
fn when_set_two_tangent(world: &mut BddWorld) {
    pick_boundaries(world);
    set_order(world, 1, "G1 Tangent");
    set_order(world, 2, "G1 Tangent");
    accept(world);
}

#[then("the continuity check reports tangent continuity along both edges")]
fn then_both_edges_are_tangent(world: &mut BddWorld) {
    assert_slopes(world, |at| [at, 0.0], 0.0);
    assert_slopes(world, |at| [0.0, at], 0.0);
}

#[given("one boundary lies on the model's symmetry plane")]
fn given_boundary_on_symmetry_plane(world: &mut BddWorld) {
    add_curve_scene(world);
}

#[when("I set that boundary to Implied Tangent")]
fn when_set_implied_tangent(world: &mut BddWorld) {
    pick_boundaries(world);
    set_order(world, 1, "Implied Tangent");
    accept(world);
}

/// The mirror image changes the sign of the Y part of the normal. Thus that part must be zero.
#[then("mirroring the result produces no crease across the centre-line")]
fn then_mirror_has_no_crease(world: &mut BddWorld) {
    for across in [0.1, 0.3, 0.5, 0.7, 0.9] {
        let normal = surface_at(world, &made(world), [across, 0.0]).1;
        let crease = 2.0 * normal[1].abs().min(1.0).asin().to_degrees();
        assert!(
            crease <= TANGENT_DEG,
            "crease of {crease} degrees at {across}"
        );
    }
}

#[then("four numbered boundary rows each default to Free Boundary with a rebuild checkbox")]
fn then_boundary_defaults(world: &mut BddWorld) {
    for boundary in 1..=4 {
        let (order, rebuild) = (
            format!("Boundary {boundary} Continuity"),
            format!("Boundary {boundary} Rebuild"),
        );
        show_field(world, &order);
        expect::field_value(world, &order, ORDERS[0]);
        show_field(world, &rebuild);
        expect::widget_checked(world, &[&rebuild], false);
    }
}

/// The tangent angle is a field of a tangent boundary.
#[then(
    "the continuity choices are Free Boundary, G0 Position, G1 Tangent, G2 Curvature, Implied Tangent, Implied Curvature and Tangent Angle"
)]
fn then_continuity_choices(world: &mut BddWorld) {
    assert_eq!(options_of(world, "Boundary 1 Continuity"), ORDERS);
    set_order(world, 1, "G1 Tangent");
    show_field(world, "Boundary 1 Tangent Angle");
    expect::field_value(world, "Boundary 1 Tangent Angle", "0 deg");
}

#[then("Blend Type offers Linear and Cubic, with 1-3 and 2-4 Boundary Blend values of 0.5")]
fn then_blend_defaults(world: &mut BddWorld) {
    assert_eq!(options_of(world, "Blend Type"), ["Linear", "Cubic"]);
    assert_shown(world, WEIGHTS, ["0.5", "0.5"]);
}

#[given("a square surface with boundary 1 at G1 Tangent")]
fn given_tangent_boundary(world: &mut BddWorld) {
    add_patch_scene(world);
    pick_boundaries(world);
    set_order(world, 1, "G1 Tangent");
    accept(world);
    assert_slopes(world, |at| [at, 0.0], 0.0);
}

#[when("I set that boundary's Tangent Angle to 10 degrees")]
fn when_set_tangent_angle(world: &mut BddWorld) {
    let name = made(world);
    edit_panel::open(world, &name);
    show_field(world, "Boundary 1 Tangent Angle");
    fill_field(world, "Boundary 1 Tangent Angle", "10 deg");
    edit_panel::close_with(world, "OK");
}

#[then("the surface leaves boundary 1 at 10 degrees to the adjacent tangent plane")]
fn then_surface_leaves_at_angle(world: &mut BddWorld) {
    // The other boundaries start level, thus the angle is not possible at the two corners.
    let slope = slope_at(world, [0.5, 0.0]);
    assert!(
        (slope - 10.0).abs() <= TANGENT_DEG,
        "{slope} degrees at the middle"
    );
}

#[when("I save the document, reopen it and choose Edit Feature on the square surface")]
fn when_reopen_square(world: &mut BddWorld) {
    let name = made(world);
    reopen_and_edit(world, &name);
}

fn make_cubic(world: &mut BddWorld, fields: [&str; 2], values: [&str; 2]) {
    add_curve_scene(world);
    pick_boundaries(world);
    set_open_choice(world, "Blend Type", "Cubic");
    fill(world, fields, values);
    accept(world);
}

/// The share of the second boundary of a pair is 1/2 + 3/16 (1 - 2 weight) at the middle.
#[given(
    "a committed square surface with Blend Type Cubic, 1-3 Boundary Blend 0.3 and 2-4 Boundary Blend 0.7"
)]
fn given_weighted_square(world: &mut BddWorld) {
    make_cubic(world, WEIGHTS, ["0.3", "0.7"]);
    assert_centre(world, 0.575 * BACK_CM + 0.425 * RIGHT_CM);
}

#[then("Blend Type shows Cubic, 1-3 Boundary Blend shows 0.3 and 2-4 Boundary Blend shows 0.7")]
fn then_weights_shown(world: &mut BddWorld) {
    show_field(world, "Blend Type");
    expect::field_value(world, "Blend Type", "Cubic");
    assert_shown(world, WEIGHTS, ["0.3", "0.7"]);
}

#[given("Square is active and four boundaries are selected")]
fn given_selected_boundaries(world: &mut BddWorld) {
    add_curve_scene(world);
    pick_boundaries(world);
}

#[when("I set Blend Type to Cubic")]
fn when_set_cubic(world: &mut BddWorld) {
    set_open_choice(world, "Blend Type", "Cubic");
}

#[then("two influence factor fields are available")]
fn then_influences_available(world: &mut BddWorld) {
    assert_shown(world, INFLUENCES, ["1", "1"]);
}

#[then("with Blend Type Linear the two influence factor fields are not available")]
fn then_influences_hidden(world: &mut BddWorld) {
    set_open_choice(world, "Blend Type", "Linear");
    show_field(world, "Insert at Midpoint");
    for field in INFLUENCES {
        assert!(!is_present(world, field), "{field:?} is in the panel");
    }
}

/// The factors change the four inner control points, which have 9/64 each at the middle. Only the
/// one near the common corner of the curved boundaries has a height.
#[given("a committed square surface with Blend Type Cubic and the influence factors 0.2 and 0.5")]
fn given_influenced_square(world: &mut BddWorld) {
    make_cubic(world, INFLUENCES, ["0.2", "0.5"]);
    let boundaries = (BACK_CM + RIGHT_CM) / 8.0;
    let inner = 0.2 * BACK_LIFT_CM + 0.5 * RIGHT_LIFT_CM;
    assert_centre(world, boundaries + inner * 9.0 / 64.0);
}

#[then("the first influence factor shows 0.2 and the second influence factor shows 0.5")]
fn then_influences_shown(world: &mut BddWorld) {
    assert_shown(world, INFLUENCES, ["0.2", "0.5"]);
}

#[given("a committed square surface whose boundary 1 is G1 Tangent with Rebuild on")]
fn given_rebuilt_tangent_boundary(world: &mut BddWorld) {
    add_patch_scene(world);
    pick_boundaries(world);
    set_order(world, 1, "G1 Tangent");
    show_field(world, "Boundary 1 Rebuild");
    set_checked(world, "Boundary 1 Rebuild", true);
}

#[given("whose boundaries 2, 3 and 4 are G0 Position with Rebuild off")]
fn given_position_boundaries(world: &mut BddWorld) {
    for boundary in 2..=4 {
        set_order(world, boundary, "G0 Position");
    }
    accept(world);
    assert_slopes(world, |at| [at, 0.0], 0.0);
}

fn assert_boundary(world: &mut BddWorld, boundary: usize, order: &str, is_rebuilt: bool) {
    let (field, rebuild) = (
        format!("Boundary {boundary} Continuity"),
        format!("Boundary {boundary} Rebuild"),
    );
    show_field(world, &field);
    expect::field_value(world, &field, order);
    show_field(world, &rebuild);
    expect::widget_checked(world, &[&rebuild], is_rebuilt);
}

#[then("boundary 1 shows G1 Tangent with Rebuild on")]
fn then_first_boundary_shown(world: &mut BddWorld) {
    assert_boundary(world, 1, "G1 Tangent", true);
}

#[then("boundaries 2, 3 and 4 show G0 Position with Rebuild off")]
fn then_other_boundaries_shown(world: &mut BddWorld) {
    for boundary in 2..=4 {
        assert_boundary(world, boundary, "G0 Position", false);
    }
}

/// A crown needs more inner control points than a cubic surface has. They come from the degree.
#[given("a committed square surface with Insert at Midpoint off")]
fn given_undivided_square(world: &mut BddWorld) {
    add_curve_scene(world);
    pick_boundaries(world);
    show_field(world, "Insert at Midpoint");
    set_checked(world, "Insert at Midpoint", false);
    show_field(world, "Crown");
    fill_field(world, "Crown", "5 mm");
    accept(world);
    let name = made(world);
    let spans = [0, 1, 2, 3].map(|edge| edge_spans(world, &name, edge));
    assert_eq!(spans, [1; 4], "spans of the edges");
}

#[then("Insert at Midpoint is off")]
fn then_midpoint_off(world: &mut BddWorld) {
    show_field(world, "Insert at Midpoint");
    expect::widget_checked(world, &["Insert at Midpoint"], false);
}
