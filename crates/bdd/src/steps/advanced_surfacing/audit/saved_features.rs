// SPDX-License-Identifier: GPL-2.0-only
//! Class-A features whose shape or settings must stay correct after a change of an input, or a
//! save and a reopen of the document (#4405).

use super::super::{
    assertions::live_bodies,
    geometry_probe::{
        Point3, SAME_POINT_CM, edge_key, edge_samples, edit_arguments, face_key, feature_body,
        feature_id, gaps, largest, nearest_on_surface,
    },
    shared::{add_named_feature, create_cv_curve},
};
use super::{
    collections::{add_flat_patch, body_box},
    curve_checks::assert_edge_box,
    notes::{recall, remember},
};
use crate::{steps::expect, world::BddWorld};
use cucumber::{given, then, when};
use serde_json::json;

const OFFSET_SOURCE: &str = "SideCurve";
const FLIPPED_OFFSET: &str = "FlippedOffset";
const LOOP_CURVE: &str = "OuterLoop";
const PLANAR_SURFACE: &str = "PlanarSurface";
/// Largest distance in cm between the loop and the outline that the application makes of it (0.01 mm).
const OUTLINE_CM: f64 = 1e-3;

const SHELL: &str = "ShellStitch21";

/// CVs in cm of a closed loop in the XY plane. `corner` is the CV that a step moves.
fn loop_points(corner: Point3) -> [Point3; 5] {
    let start = [0.0, 0.0, 0.0];
    [start, [8.0, -1.0, 0.0], corner, [-1.0, 8.0, 0.0], start]
}

const LOOP_CORNER: Point3 = [9.0, 9.0, 0.0];
const MOVED_LOOP_CORNER: Point3 = [15.0, 12.0, 0.0];

#[given(
    "a committed profile blend with Side 1 Continuity G2 Curvature and Side 2 Continuity G0 Position"
)]
fn given_blend_with_two_continuities(world: &mut BddWorld) {
    add_flat_patch(world, "BlendSide1", [0.0, 10.0], [0.0, 10.0]);
    add_flat_patch(world, "BlendSide2", [15.0, 25.0], [0.0, 10.0]);
    let args = json!({
        "surfaceKeys": [face_key(world, "BlendSide1"), face_key(world, "BlendSide2")],
        "continuityA": "g2",
        "continuityB": "g0"
    });
    add_named_feature(world, "bridgeSurface", args, "ProfileBlend");
}

#[then("Side 1 Continuity shows G2 Curvature and Side 2 Continuity shows G0 Position")]
fn then_each_side_keeps_its_continuity(world: &mut BddWorld) {
    expect::field_value(world, "Continuity A", "G2");
    expect::field_value(world, "Continuity B", "G0");
}

#[given("an open curve offset by 1 mm with the side flipped by the viewport arrow")]
fn given_flipped_curve_offset(world: &mut BddWorld) {
    let cvs = [[0.0; 3], [3.0, 0.0, 0.0], [6.0, 0.0, 0.0], [9.0, 0.0, 0.0]];
    create_cv_curve(world, OFFSET_SOURCE, &cvs);
    let args = json!({
        "curve": { "featureId": feature_id(world, OFFSET_SOURCE) },
        "operation": "offset",
        "plane": "XY Plane",
        "distance": "1 mm"
    });
    add_named_feature(world, "editCurve", args.clone(), "PlainOffset");
    let mut flipped = args;
    flipped["distance"] = json!("-1 mm");
    add_named_feature(world, "editCurve", flipped, FLIPPED_OFFSET);
    let sides = offset_sides(world);
    assert!(
        (sides[0].abs() - 0.1).abs() <= SAME_POINT_CM
            && (sides[0] + sides[1]).abs() <= SAME_POINT_CM,
        "expected offsets of 1 mm on opposite sides, got {sides:?} cm"
    );
    remember(world, "offset-sides", &sides);
}

/// Distances in cm along Y from the straight source to the plain and to the flipped offset.
fn offset_sides(world: &BddWorld) -> [f64; 2] {
    ["PlainOffset", FLIPPED_OFFSET].map(|name| edge_samples(world, name, 0, 3)[1][1])
}

#[then("the offset curve lies on the same side of the original as before")]
fn then_offset_stays_on_its_side(world: &mut BddWorld) {
    let before = recall(world, "offset-sides");
    let after = offset_sides(world);
    let moved = before.iter().zip(after).map(|(a, b)| (a - b).abs());
    assert!(
        moved.fold(0.0, f64::max) <= SAME_POINT_CM,
        "expected the offsets at {before:?} cm, got {after:?} cm"
    );
}

#[given("a committed planar surface built from a closed outer loop")]
fn given_planar_surface(world: &mut BddWorld) {
    create_cv_curve(world, LOOP_CURVE, &loop_points(LOOP_CORNER));
    let args = json!({
        "sketchIndex": 0,
        "profileIndex": 0,
        "edgeLoopRefs": [edge_key(world, LOOP_CURVE, 0)]
    });
    add_named_feature(world, "boundaryPatch", args, PLANAR_SURFACE);
    assert_outline_is_loop(world);
    let reach = surface_reach(world);
    remember(world, "planar-reach", &[reach]);
}

/// Largest X in cm of the planar surface.
fn surface_reach(world: &BddWorld) -> f64 {
    body_box(world, PLANAR_SURFACE)[1][0]
}

/// The planar surface has the extent of the loop, and the loop lies on the surface.
fn assert_outline_is_loop(world: &BddWorld) {
    let places = edge_samples(world, LOOP_CURVE, 0, 321);
    let (off_surface, _) = nearest_on_surface(world, PLANAR_SURFACE, &places);
    let wanted = [f64::min as fn(f64, f64) -> f64, f64::max]
        .map(|pick| std::array::from_fn(|axis| places.iter().map(|p| p[axis]).reduce(pick)))
        .map(|corner: [Option<f64>; 3]| corner.map(|value| value.expect("a sample")));
    let read = body_box(world, PLANAR_SURFACE);
    let gap = largest(&gaps(&read, &wanted));
    assert!(
        gap <= OUTLINE_CM && off_surface <= OUTLINE_CM,
        "expected the extent {wanted:?} of the loop, got {read:?}; loop off by {off_surface} cm"
    );
}

#[when("I move a control point of the outer loop within the plane of the loop")]
fn when_move_loop_point(world: &mut BddWorld) {
    let args = json!({ "points": loop_points(MOVED_LOOP_CORNER), "degree": 3 });
    edit_arguments(world, LOOP_CURVE, &args);
}

#[then("the planar surface rebuilds with the changed outline")]
fn then_planar_surface_follows(world: &mut BddWorld) {
    let before = recall(world, "planar-reach")[0];
    let after = surface_reach(world);
    assert!(
        after > before + 0.5,
        "expected a larger outline: X {before} cm, then {after} cm"
    );
    assert_outline_is_loop(world);
}

#[given("an open shell of two faces with one stitched edge and six free edges")]
fn given_stitched_shell(world: &mut BddWorld) {
    super::actions::create_adjacent_stitch_patches(world);
    super::super::surfaces_ext::offsets_shells::stitch_adjacent_patches(world);
    assert_one_shared_edge(world);
}

/// Two faces of four edges have seven edges only when they share one.
fn assert_one_shared_edge(world: &BddWorld) {
    let shell = feature_body(world, SHELL);
    assert_eq!(
        (shell.faces, shell.edges),
        (2, 7),
        "expected one shared edge: {shell:?}"
    );
    let at_seam = |index: &usize| {
        let places = edge_samples(world, SHELL, *index, 3);
        places.iter().all(|p| (p[0] - 10.0).abs() <= SAME_POINT_CM)
    };
    let seams = (0..7).filter(at_seam).count();
    assert_eq!(seams, 1, "expected one edge at the seam x = 10 cm");
    assert_edge_box(world, SHELL, [0.0; 3], [20.0, 10.0, 0.0]);
}

#[then("the shared edge of each face names the other face as its neighbour")]
#[then("the six remaining edges are free")]
#[then("the shell has the same two faces, one stitched edge and six free edges")]
fn then_shell_has_one_shared_edge(world: &mut BddWorld) {
    assert_one_shared_edge(world);
    let open = live_bodies(world).iter().all(|body| !body.solid);
    assert!(open, "expected an open shell");
}
