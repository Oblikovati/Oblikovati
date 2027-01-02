// SPDX-License-Identifier: GPL-2.0-only
//! Work Points on a curve, with Control in Construction Point, and on a surface: the point keeps its
//! parameters in the saved document and reports the directions of its parent (#4430).

use super::{
    collections::add_centred_patch,
    drawn_panels::{look_down_at, pixel_of},
};
use crate::{
    steps::{
        advanced_surfacing::{
            curves_ext::construction_vectors::{CURVE, move_curve, places, points, work_point},
            eval::blackbox::ensure_cv_curve,
            geometry_probe::{Point3, SAME_POINT_CM, distance, dot, edge_samples, feature_body},
            shared::{list_model_features, start_named_tool, submit_line},
            tool_picks::accept,
        },
        expect,
    },
    world::BddWorld,
};
use cucumber::{given, then, when};
use oblikovati_api::{
    types::{WORK_POINT_ON_CURVE, WORK_POINT_ON_SURFACE},
    wire::{CreateWorkPointArgs, WorkPointFrame, WorkPointInfo, featureargs::SurfacingEntityRef},
};
use oblikovati_bdd_core::{HeldDrag, KEYSYM_CONTROL_L};

const TOOL: &str = "Construction Point";
const SURFACE: &str = "BaseSurface";
const FREE_CM: Point3 = [10.0, 5.0, 0.0];
const UV: [f64; 2] = [0.25, 0.625];
/// Largest distance in cm of a place that the user picks with the pointer.
const PICKED_CM: f64 = 0.1; // tol:display
/// The change of `move_curve`.
const STEP_CM: Point3 = [0.0, 2.0, 1.0];

/// Run Construction Point, and click at `at` with Control for a place on a curve.
fn click_on_curve(world: &mut BddWorld, at: Point3) {
    look_down_at(world, at);
    start_named_tool(world, TOOL);
    expect::panel_open(world, &["Construction Point Options"], true);
    let pixel = pixel_of(world, at);
    let held = HeldDrag {
        button: 1,
        keys: &[KEYSYM_CONTROL_L],
    };
    let clicked = world.drag_with(held, pixel, pixel);
    clicked.unwrap_or_else(|cause| panic!("click {at:?} cm at {pixel:?}: {cause}"));
    world.settle_input();
    accept(world);
}

fn only_point(world: &BddWorld) -> WorkPointInfo {
    let [point] = points(world).try_into().expect("one Work Point");
    assert!(point.healthy, "the point: {}", point.reason);
    point
}

#[given("a Work Point attached to a curve")]
fn given_point_on_curve(world: &mut BddWorld) {
    ensure_cv_curve(world, CURVE);
    let middle = edge_samples(world, CURVE, 0, 3)[1];
    click_on_curve(world, middle);
    let point = only_point(world);
    assert_eq!(point.kind, WORK_POINT_ON_CURVE.0, "{point:?}");
    assert!(
        distance(work_point(world), middle) <= PICKED_CM,
        "{point:?}"
    );
}

/// The window manager of the test display takes a click with Alt, thus the request makes the point.
/// It uses the same function as the click.
fn create_on_surface(world: &mut BddWorld, place: CreateWorkPointArgs) {
    add_centred_patch(world, SURFACE);
    let args = CreateWorkPointArgs {
        kind: WORK_POINT_ON_SURFACE.0.into(),
        attachment: Some(Box::new(SurfacingEntityRef {
            feature_id: surface_id(world),
            ..Default::default()
        })),
        ..place
    };
    let client = world.client().expect("wire client");
    let made = client.work_points().create(&args);
    made.unwrap_or_else(|cause| panic!("workPoints.create({args:?}): {cause}"));
}

#[given("a Work Point attached to a surface")]
fn given_point_on_surface(world: &mut BddWorld) {
    let at = [2.0, 1.0, 0.0];
    let place = CreateWorkPointArgs {
        at: Some(at.to_vec()),
        ..Default::default()
    };
    create_on_surface(world, place);
    let point = only_point(world);
    assert_eq!(point.kind, WORK_POINT_ON_SURFACE.0, "{point:?}");
    assert!(
        distance(work_point(world), at) <= SAME_POINT_CM,
        "{point:?}"
    );
}

#[given("a Work Point placed on a surface at u 0.25 and v 0.625")]
fn given_point_at_parameters(world: &mut BddWorld) {
    let place = CreateWorkPointArgs {
        uv: Some(UV.to_vec()),
        ..Default::default()
    };
    create_on_surface(world, place);
}

fn surface_id(world: &BddWorld) -> u64 {
    let features = list_model_features(world);
    let surface = features.iter().find(|feature| feature.name == SURFACE);
    surface.expect("the surface").id
}

#[then("the point is attached to the surface at u 0.25 and v 0.625")]
fn then_point_keeps_parameters(world: &mut BddWorld) {
    let point = only_point(world);
    assert_eq!(point.kind, WORK_POINT_ON_SURFACE.0, "{point:?}");
    assert_eq!(point.uv.as_deref(), Some(UV.as_slice()), "{point:?}");
    let parent = point.attachment.expect("an attachment");
    assert_eq!(parent.feature_id, surface_id(world), "{parent:?}");
    assert!(feature_body(world, SURFACE).face_keys.is_some());
    // The surface goes from -6 to 6 cm, and its parameters go from 0 to 1.
    let at = work_point(world);
    let wanted = UV.map(|part| 12.0 * part - 6.0);
    let is_there = |[x, y]: [f64; 2]| distance(at, [x, y, 0.0]) <= SAME_POINT_CM;
    let [u, v] = wanted;
    assert!(is_there([u, v]) || is_there([v, u]), "{at:?}");
}

/// The list of points is the inspector of the API.
#[when("I inspect the point")]
fn when_inspect_point(world: &mut BddWorld) {
    assert!(only_point(world).frame.is_some(), "expected the directions");
}

fn cross(a: Point3, b: Point3) -> Point3 {
    std::array::from_fn(|i| {
        let (j, k) = ((i + 1) % 3, (i + 2) % 3);
        a[j] * b[k] - a[k] * b[j]
    })
}

fn frame_of(world: &BddWorld) -> WorkPointFrame {
    *only_point(world).frame.expect("the directions")
}

fn assert_square(directions: [Point3; 3]) {
    for (index, direction) in directions.into_iter().enumerate() {
        let length = distance(direction, [0.0; 3]);
        assert!((length - 1.0).abs() < 1e-9, "{directions:?}"); // tol:display
        let next = directions[(index + 1) % 3];
        assert!(dot(direction, next).abs() < 1e-9, "{directions:?}"); // tol:display
    }
}

/// The curve is an arch in the plane z = 0, thus its normal goes down at the top.
#[then("it reports the tangent, the normal and the binormal of the curve at its position")]
fn then_curve_directions(world: &mut BddWorld) {
    let frame = frame_of(world);
    let tangent = *frame.tangent.expect("a tangent");
    let binormal = *frame.binormal.expect("a binormal");
    assert_square([tangent, frame.normal, binormal]);
    assert!(tangent[0] > 0.99 && frame.normal[1] < -0.99, "{tangent:?}");
    assert!(distance(cross(tangent, frame.normal), binormal) < 1e-9); // tol:display
}

#[then(
    "it reports the tangent in u, the tangent in v and the normal of the surface at its position, each of unit length"
)]
fn then_surface_directions(world: &mut BddWorld) {
    let frame = frame_of(world);
    let u = *frame.tangent_u.expect("a tangent in u");
    let v = *frame.tangent_v.expect("a tangent in v");
    assert_square([u, v, frame.normal]);
    assert!(u[2].abs() + v[2].abs() < 1e-9, "the surface is level"); // tol:display
}

#[given("a free Work Point at 100 50 0 and a Work Point attached to a curve")]
fn given_free_and_attached_points(world: &mut BddWorld) {
    given_point_on_curve(world);
    start_named_tool(world, TOOL);
    submit_line(world, "100 50 0");
    accept(world);
}

/// The attached point still follows its curve, and the free one does not.
#[then("the free point is at 100 50 0 and the other point is still attached to the curve")]
fn then_points_keep_kinds(world: &mut BddWorld) {
    let kinds: Vec<String> = points(world).into_iter().map(|point| point.kind).collect();
    assert_eq!(kinds[0], WORK_POINT_ON_CURVE.0, "{kinds:?}");
    let before = places(world);
    assert_eq!(before.len(), 2, "{before:?}");
    assert!(distance(before[1], FREE_CM) <= SAME_POINT_CM, "{before:?}");
    move_curve(world);
    let moved = places(world);
    let followed = std::array::from_fn(|axis| before[0][axis] + STEP_CM[axis]);
    assert!(distance(moved[0], followed) <= SAME_POINT_CM, "{moved:?}");
    assert!(distance(moved[1], before[1]) <= SAME_POINT_CM, "{moved:?}");
}
