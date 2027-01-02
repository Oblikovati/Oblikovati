// SPDX-License-Identifier: GPL-2.0-only
//! Steps of Non-p Scale and Rotational Scale: each step measures the changed object (#4405).

use crate::{
    steps::{
        advanced_surfacing::{
            assertions::live_bodies,
            audit::{
                collections::{add_flat_patch, body_box},
                notes::{recall, remember},
            },
            eval_ext2::locators::add_points,
            geometry_probe::{Point3, distance, edge_poles, surface_at},
            nav_pick::view_pick::{drag_places, pick_all},
            shared::{add_named_feature, create_cv_curve, start_named_tool, submit_line_raw},
            tool_picks::{accept, begin, keep_features, made, pick_at},
            tool_windows::fill_field,
        },
        expect,
    },
    world::BddWorld,
};
use cucumber::{given, then, when};
use serde_json::json;

pub(super) const MM_IN_CM: f64 = 10.0;
/// Largest distance in cm between a measured place and the correct one. A box has a margin.
pub(super) const SAME_PLACE_CM: f64 = 1e-4; // tol:display
/// Largest difference of the scale from a release of the pointer: one pixel of the view is about
/// 0.3 mm of the 10 mm.
const DRAG_STEP: f64 = 0.05; // tol:display
pub(super) const CUBE: &str = "ScaleCube1";
const CURVE: &str = "ScaleCrv1";
const PATCH: &str = "MirrorPatch1";
/// The poles in cm of the curve, and the scale point away from it.
const POLES: [Point3; 4] = [
    [0.0, 0.0, 0.0],
    [3.0, 2.0, 0.0],
    [6.0, -1.0, 0.0],
    [9.0, 1.0, 0.0],
];
const SCALE_POINT: Point3 = [2.0, -4.0, 0.0];
/// Notes with the object before the tool changes it.
const BOX_BEFORE: &str = "scale-box-before";
const FACE_BEFORE: &str = "scale-face-before";
const ROTATIONAL: &str = "Rotational Scale";

/// A cube with its center at `center` in cm.
pub(super) fn add_cube(world: &mut BddWorld, side_mm: f64, center: Point3) {
    let side = format!("{side_mm} mm");
    let size = json!({
        "shape": "cube", "width": side, "depth": side, "height": side, "position": center,
    });
    add_named_feature(world, "surfacePrimitive", size, CUBE);
    let corners = body_box(world, CUBE).concat();
    remember(world, BOX_BEFORE, &corners);
}

pub(super) fn box_before(world: &BddWorld) -> [Point3; 2] {
    let corners = recall(world, BOX_BEFORE);
    [0, 3].map(|start| std::array::from_fn(|axis| corners[start + axis]))
}

#[given(regex = r#"^a (\d+(?:\.\d+)?) mm cube is picked$"#)]
fn given_picked_cube(world: &mut BddWorld, side_mm: f64) {
    add_cube(world, side_mm, [0.0; 3]);
    pick_all(world, &[CUBE]);
}

#[when(
    regex = r#"^I scale it non-proportionally by (-?\d+(?:\.\d+)?) (-?\d+(?:\.\d+)?) (-?\d+(?:\.\d+)?)$"#
)]
fn when_scale_non_proportional(world: &mut BddWorld, x: f64, y: f64, z: f64) {
    keep_features(world);
    start_named_tool(world, "Non-p Scale");
    let reply = submit_line_raw(world, &format!("{x} {y} {z}"));
    assert_eq!(reply.error, "", "the typed scales {x} {y} {z}");
}

/// The scenario has no step that makes the object. It is away from the plane X = 0, thus its image
/// is at another place.
#[when(regex = r#"^I enter "(-?\d+(?:\.\d+)?) (-?\d+(?:\.\d+)?) (-?\d+(?:\.\d+)?)"$"#)]
fn when_enter_scales(world: &mut BddWorld, x: f64, y: f64, z: f64) {
    add_flat_patch(world, PATCH, [2.0, 6.0], [1.0, 4.0]);
    let (_, normal) = surface_at(world, PATCH, [0.5, 0.5]);
    let corners = body_box(world, PATCH).concat();
    remember(world, BOX_BEFORE, &corners);
    remember(world, FACE_BEFORE, &normal);
    pick_all(world, &[PATCH]);
    when_scale_non_proportional(world, x, y, z);
}

/// The object itself changed: the part has no second body.
pub(super) fn changed_box(world: &BddWorld) -> [Point3; 2] {
    assert_eq!(live_bodies(world).len(), 1, "bodies after the scale");
    body_box(world, &made(world))
}

pub(super) fn assert_box(found: [Point3; 2], expected: [Point3; 2], tolerance: f64) {
    let gaps = [0, 1].map(|corner| distance(found[corner], expected[corner]));
    assert!(
        gaps.iter().all(|gap| *gap <= tolerance),
        "expected the corners {expected:?} cm, got {found:?} cm"
    );
}

#[then(regex = r#"^its size becomes (\d+(?:\.\d+)?) by (\d+(?:\.\d+)?) by (\d+(?:\.\d+)?) mm$"#)]
fn then_size_becomes_mm(world: &mut BddWorld, x: f64, y: f64, z: f64) {
    let [low, high] = changed_box(world);
    let size = [0, 1, 2].map(|axis| high[axis] - low[axis]);
    let expected = [x, y, z].map(|length| length / MM_IN_CM);
    assert!(
        distance(size, expected) <= SAME_PLACE_CM,
        "expected {expected:?} cm, got {size:?} cm"
    );
}

/// A mirror alone would turn the normal to the other side of the surface.
#[then("the object is mirrored in X with consistent normals")]
fn then_mirrored_in_x(world: &mut BddWorld) {
    let [low, high] = box_before(world);
    let image = [[-high[0], low[1], low[2]], [-low[0], high[1], high[2]]];
    assert_box(changed_box(world), image, SAME_PLACE_CM);
    let normal = recall(world, FACE_BEFORE);
    let expected = [-normal[0], normal[1], normal[2]];
    let (_, found) = surface_at(world, &made(world), [0.5, 0.5]);
    assert!(
        distance(found, expected) <= SAME_PLACE_CM,
        "expected the normal {expected:?}, got {found:?}"
    );
}

#[given("a curve and a chosen scale point away from it")]
fn given_curve_and_scale_point(world: &mut BddWorld) {
    create_cv_curve(world, CURVE, &POLES);
    add_points(world, &[SCALE_POINT]);
}

#[when(regex = r#"^I apply a rotational scale of (\d+(?:\.\d+)?) about the point$"#)]
fn when_rotational_scale(world: &mut BddWorld, factor: String) {
    begin(world, ROTATIONAL);
    pick_at(world, "Objects", POLES[0]);
    pick_at(world, "Pivot", SCALE_POINT);
    fill_field(world, "Scale Factor", &factor);
    accept(world);
}

#[then(regex = r#"^the curve grows by (\d+(?:\.\d+)?) relative to the point$"#)]
fn then_curve_grows(world: &mut BddWorld, factor: f64) {
    assert_eq!(live_bodies(world).len(), 1, "bodies after the scale");
    let found = edge_poles(world, &made(world), 0);
    let expected = POLES.map(|pole| about(SCALE_POINT, pole, factor));
    assert_eq!(found.len(), expected.len(), "poles: {found:?}");
    for (found, expected) in found.iter().zip(expected) {
        assert!(
            distance(*found, expected) <= SAME_PLACE_CM,
            "expected the pole {expected:?} cm, got {found:?} cm"
        );
    }
}

/// The place after a scale in the XY plane about `pivot`.
fn about(pivot: Point3, at: Point3, factor: f64) -> Point3 {
    let scaled = |axis: usize| pivot[axis] + (at[axis] - pivot[axis]) * factor;
    [scaled(0), scaled(1), at[2]]
}

/// The pivot is a corner of a cube with a side of `start`, thus the size starts at that distance.
#[given(regex = r#"^drag start (\d+(?:\.\d+)?) mm from the pivot$"#)]
fn given_drag_start(world: &mut BddWorld, start_mm: f64) {
    add_cube(world, start_mm, [0.0; 3]);
    let pivot = pivot_of_cube(world);
    add_points(world, &[pivot]);
    begin(world, ROTATIONAL);
    let [low, high] = box_before(world);
    let middle = std::array::from_fn(|axis| (low[axis] + high[axis]) / 2.0);
    pick_at(world, "Objects", middle);
    pick_at(world, "Pivot", pivot);
}

/// The corner that the camera above the cube sees.
fn pivot_of_cube(world: &BddWorld) -> Point3 {
    let [low, high] = box_before(world);
    [low[0], low[1], high[2]]
}

#[when(regex = r#"^I release (\d+(?:\.\d+)?) mm from the pivot$"#)]
fn when_release_from_pivot(world: &mut BddWorld, end_mm: f64) {
    let [low, high] = box_before(world);
    let pivot = pivot_of_cube(world);
    let along_x = |length: f64| [pivot[0] + length, pivot[1], pivot[2]];
    let start = along_x(high[0] - low[0]);
    drag_places(world, start, along_x(end_mm / MM_IN_CM));
}

/// The scale of the release, and then an object with exactly this scale.
#[then(regex = r#"^the object scales by (\d+(?:\.\d+)?) about the pivot$"#)]
fn then_object_scales(world: &mut BddWorld, factor: f64) {
    let dragged = expect::number_in_field(world, "Scale Factor");
    assert!(
        (dragged - factor).abs() <= DRAG_STEP,
        "expected the scale {factor} after the release, got {dragged}"
    );
    // The pointer stayed on the line from the pivot, thus the object does not turn.
    expect::field_value(world, "Angle", "0 deg");
    accept(world);
    let pivot = pivot_of_cube(world);
    let expected = box_before(world).map(|corner| about(pivot, corner, dragged));
    assert_box(changed_box(world), expected, SAME_PLACE_CM);
}
