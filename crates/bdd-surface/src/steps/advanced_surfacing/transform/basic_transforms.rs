// SPDX-License-Identifier: GPL-2.0-only
//! Move and rotate steps (#4304). Each result is read from the CVs of the surface (#4405).

use super::known_patch::{
    KNOWN_PATCH, assert_each_cv, cvs, flat_patch, middle, motions, move_surface, patch_around,
    turn_surface, turned,
};
use crate::{
    steps::advanced_surfacing::{
        assertions::live_bodies,
        geometry_probe::{Point3, distance},
        nav_pick::view_pick::pick_all,
        shared::{add_named_feature, start_named_tool, submit_line},
    },
    world::BddWorld,
};
use cucumber::{given, then, when};
use serde_json::json;

/// Position in the list of CVs of the three CVs that "Move CVs" picks: inside, and not in a row.
const PICKED: [usize; 3] = [5, 6, 9];

/// The patch is not symmetric about the origin, thus each turn changes it.
#[given("a surface is picked")]
#[given("three CVs of a surface are picked")]
#[given("a surface with its pivot at the origin is picked")]
fn given_surface_is_picked(world: &mut BddWorld) {
    flat_patch(world, 4, 2.0, [0.0; 3]);
}

#[when(
    regex = r"^I move it by the relative values (-?\d+(?:\.\d+)?) (-?\d+(?:\.\d+)?) (-?\d+(?:\.\d+)?)$"
)]
fn when_move_surface(world: &mut BddWorld, x: f64, y: f64, z: f64) {
    move_surface(world, [x, y, z]);
}

/// The panel of the application moves one CV, thus this step uses the API request for three.
#[when(regex = r"^I move them by (-?\d+(?:\.\d+)?) (-?\d+(?:\.\d+)?) (-?\d+(?:\.\d+)?)$")]
fn when_move_cvs(world: &mut BddWorld, x: f64, y: f64, z: f64) {
    let face = live_bodies(world)[0].face_keys.clone().unwrap_or_default();
    let width = cvs(world).1;
    let moved = PICKED.map(
        |at| json!({ "u": at / width, "v": at % width, "delta": [x / 10.0, y / 10.0, z / 10.0] }),
    );
    let args = json!({ "targetFaceKey": face[0], "frame": "world", "deltas": moved });
    add_named_feature(world, "cvSculpt", args, "MovedCvs1");
}

#[then(regex = r"^the surface is translated (\d+(?:\.\d+)?) mm along X$")]
fn then_surface_translated(world: &mut BddWorld, along_x: f64) {
    assert_each_cv(world, |[x, y, z]| [x + along_x / 10.0, y, z]);
}

#[then(regex = r"^only those CVs move (\d+(?:\.\d+)?) mm along Z and the surface reshapes$")]
fn then_only_those_cvs_move(world: &mut BddWorld, along_z: f64) {
    for (index, motion) in motions(world).into_iter().enumerate() {
        let height = if PICKED.contains(&index) {
            along_z / 10.0
        } else {
            0.0
        };
        let error = distance(motion.by, [0.0, 0.0, height]);
        assert!(
            error < 1e-6,
            "CV {index}: expected {height} cm along Z, got {motion:?}"
        );
    }
}

#[then(regex = r"^the surface is rotated (\d+(?:\.\d+)?) degrees about Z around the origin$")]
fn then_surface_rotated(world: &mut BddWorld, degrees: f64) {
    assert_each_cv(world, |start| turned(start, degrees));
}

#[given(regex = r"^a picked object at (-?\d+(?:\.\d+)?) (-?\d+(?:\.\d+)?) (-?\d+(?:\.\d+)?)$")]
fn given_picked_object_at(world: &mut BddWorld, x: f64, y: f64, z: f64) {
    given_object_at(world, x, y, z);
    pick_all(world, &[KNOWN_PATCH]);
}

#[given(
    regex = r"^an object at (-?\d+(?:\.\d+)?) (-?\d+(?:\.\d+)?) (-?\d+(?:\.\d+)?) with Type Universe$"
)]
fn given_object_at(world: &mut BddWorld, x: f64, y: f64, z: f64) {
    patch_around(world, [x, y, z].map(|mm| mm / 10.0));
}

#[when(regex = r#"^I type "((?:r )?-?\d+ -?\d+ -?\d+)"$"#)]
fn when_type_move_entry(world: &mut BddWorld, entry: String) {
    start_named_tool(world, "Move");
    submit_line(world, &entry);
}

#[then(regex = r"^it is at (-?\d+(?:\.\d+)?) (-?\d+(?:\.\d+)?) (-?\d+(?:\.\d+)?)$")]
fn then_object_is_at(world: &mut BddWorld, x: f64, y: f64, z: f64) {
    let expected: Point3 = [x, y, z].map(|mm| mm / 10.0);
    let at = middle(world);
    assert!(
        distance(at, expected) < 1e-6,
        "expected the middle at {expected:?} cm, got {at:?}"
    );
}

#[when(regex = r"^I rotate it by 0 0 (-?\d+(?:\.\d+)?)$")]
#[when(regex = r"^I rotate (\d+(?:\.\d+)?) degrees about Z$")]
fn when_rotate_about_z(world: &mut BddWorld, degrees: f64) {
    turn_surface(world, degrees);
}
